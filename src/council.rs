//! E24. Keep only the inputs that can change during free play. Completed
//! missions, rescues and pledge deadlines remain in the voyage ledger.
use crate::{
    bonds::THREADS,
    sim::{Game, Mind, TRAITS},
    voyage::Voyage,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snapshot {
    names: [String; 3],
    willing: [[bool; 3]; 3],
    traits: [u8; 3],
    routes: u8,
    clinics: u8,
    helped: u8,
    treaty: bool,
    queue: u32,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Council {
    pub voices: [Voice; 3],
    pub pick: u8,
    pub available: [bool; 3],
    pub routes: u8,
    pub clinics: u8,
    pub helped: u8,
    pub treaty: bool,
    pub split: bool,
    pub queue: u32,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Voice {
    pub name: String,
    pub willing: [bool; 3],
    pub nature: u8,
    pub choice: Option<u8>,
    pub scores: [u8; 3],
    pub reasons: Vec<Reason>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Reason {
    pub kind: &'static str,
    pub id: usize,
    pub tick: u64,
    pub path: u8,
    pub weight: u8,
}

impl Snapshot {
    pub fn valid(&self, v: &Voyage) -> bool {
        v.event == 25
            && v.journal.is_some()
            && self.queue < 1000
            && self
                .names
                .iter()
                .all(|n| !n.trim().is_empty() && n.chars().count() <= 12)
            && self.traits.iter().all(|&n| n < 5)
            && self.routes <= 5
            && self.clinics <= 5
            && self.helped <= 5
            && self.treaty == v.treaty
            && v.ending
                .is_some_and(|e| self.available().get(e as usize) == Some(&true))
    }

    fn available(&self) -> [bool; 3] {
        [
            self.routes >= 3 && self.clinics > 0,
            self.treaty && self.helped >= 3,
            true,
        ]
    }

    fn voice(&self, v: &Voyage, i: usize) -> Voice {
        let nature = self.traits[i];
        let preferred = match nature {
            1 | 2 => 2,
            3 | 4 => 1,
            _ => 0,
        };
        let mut scores = [0; 3];
        let mut reasons = vec![];
        let mut add = |kind, id, tick, path: u8, weight| {
            scores[path as usize] += weight;
            reasons.push(Reason {
                kind,
                id,
                tick,
                path,
                weight,
            });
        };
        add("nature", nature as usize, 0, preferred, 3);
        // Only the latest settled incident in each category counts. Frequent
        // assignments must not let a single kind of work dominate a voice.
        if let Some((m, t)) = v
            .journal
            .iter()
            .flat_map(|b| &b.missions)
            .filter(|m| m.agent == Some(i) && m.closed.is_some())
            .filter_map(|m| Some((m, m.arrived?)))
            .max_by_key(|(_, t)| *t)
        {
            if t <= m.deadline {
                add("survey", m.id + 1, t, 2, 4)
            } else {
                add("delayed", m.id + 1, t, 0, 4)
            }
        }
        if let Some((r, t)) = v
            .rescues
            .iter()
            .flat_map(|b| b.iter())
            .filter(|r| r.involved(i))
            .filter_map(|r| Some((r, r.finished?)))
            .max_by_key(|(_, t)| *t)
        {
            let e = r.event as usize;
            if let Some((kind, path, weight)) = r.clinical_vote(v, i) {
                add(kind, e, t, path, weight)
            } else if r.late {
                add("late", e, t, 0, 3)
            } else if r.helper.is_none() {
                add("village", e, t, 0, 2)
            } else if r.scout == i {
                add("rescued", e, t, 1, 2)
            } else {
                add("helped", e, t, 1, 2)
            }
        }
        if let Some((j, t, kept)) = v
            .pledges
            .iter()
            .flat_map(|b| b.entries.iter().enumerate())
            .filter(|(j, p)| THREADS[*j].3 == i && p.signed == Some(0))
            .filter_map(|(j, p)| Some((j, p.benefit.or(p.missed)?, p.benefit.is_some())))
            .max_by_key(|(_, t, _)| *t)
        {
            if kept {
                add("kept", j + 1, t, 1, 1)
            } else {
                add("missed", j + 1, t, 0, 2)
            }
        }
        if let Some((kind, tick, path)) = v.word_memory(i) {
            add(
                kind,
                if kind == "reconciled" { 8 } else { 7 },
                tick,
                path,
                2,
            );
        }
        if self.queue >= 4 {
            add("queue", 0, 0, 0, 2)
        }
        let available = self.available();
        let choice = (0..3u8)
            .filter(|&c| available[c as usize] && self.willing[i][c as usize])
            .max_by_key(|&c| (scores[c as usize], c == preferred, 2 - c));
        Voice {
            name: self.names[i].clone(),
            willing: self.willing[i],
            nature,
            choice,
            scores,
            reasons,
        }
    }
    fn review(&self, v: &Voyage) -> Council {
        let voices = std::array::from_fn(|i| self.voice(v, i));
        let mut votes = [0u8; 3];
        for c in voices.iter().filter_map(|v| v.choice) {
            votes[c as usize] += 1;
        }
        let first = voices.iter().find_map(|v| v.choice);
        let majority = votes.iter().position(|&n| n >= 2);
        Council {
            voices,
            // New Horizons is always open and assigns nobody a job.
            pick: majority.map(|n| n as u8).or(first).unwrap_or(2),
            split: majority.is_none() && votes.iter().sum::<u8>() > 1,
            available: self.available(),
            routes: self.routes,
            clinics: self.clinics,
            helped: self.helped,
            treaty: self.treaty,
            queue: self.queue,
        }
    }
}

impl Voyage {
    pub fn council_snapshot(&self, g: &Game) -> Option<Snapshot> {
        if self.event != 24 || !self.waiting || self.journal.is_none() || !self.allowed(2, g) {
            return None;
        }
        Some(Snapshot {
            names: std::array::from_fn(|i| g.agents[i].persona.name.clone()),
            willing: std::array::from_fn(|i| {
                let goals = Mind::allowed_goals(&g.agents[i].persona);
                ["修灯塔", "助人", "探险"].map(|goal| goals.contains(&goal))
            }),
            traits: std::array::from_fn(|i| {
                TRAITS
                    .iter()
                    .position(|&s| s == g.agents[i].mind.nature)
                    .unwrap_or(0) as u8
            }),
            routes: self.ports.iter().filter(|p| p.route).count() as u8,
            clinics: self.ports.iter().filter(|p| p.clinic).count() as u8,
            helped: self.helped_ports() as u8,
            treaty: self.treaty,
            queue: self
                .ports
                .iter()
                .map(|p| p.patients)
                .max()
                .unwrap_or_default(),
        })
    }

    pub fn council(&self, g: &Game) -> Option<Council> {
        if self.event == 25 {
            self.minutes.as_ref().map(|m| m.review(self))
        } else {
            self.council_snapshot(g).map(|m| m.review(self))
        }
    }
}

#[cfg(test)]
#[path = "../tests/internal/council.rs"]
mod tests;
