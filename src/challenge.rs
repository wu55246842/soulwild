//! Telegraphs and responses are deterministic, including after a save and reload.
use crate::{sim::Game, voyage::Voyage};
use serde::{Deserialize, Serialize};
#[path = "tactics.rs"]
mod tactics;

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Encounter {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tactics: Option<Vec<u8>>,
    pub event: u8,
    pub pattern: [u8; 4],
    pub plays: Vec<u8>,
    pub progress: u8,
    pub required: u8,
    pub damage: i32,
    pub retreat: bool,
    pub cleared: bool,
}

impl Voyage {
    pub fn begin_encounter(&mut self, g: &Game) {
        if !matches!(self.event, 17 | 23) {
            return;
        }
        let wolf = self.event == 17;
        let offset = crate::world::hash(g.map.seed ^ u32::from(self.event)) % 3;
        let pattern = std::array::from_fn(|n| ((offset + [0, 2, 1, 2][n]) % 3) as u8);
        let advantage = if wolf {
            self.safe_woods
        } else {
            self.charts >= 3 || self.dock
        };
        self.encounters.push(Encounter {
            tactics: None,
            event: self.event,
            pattern,
            plays: vec![],
            progress: u8::from(advantage),
            required: self.difficulty + 2,
            damage: 0,
            retreat: false,
            cleared: false,
        });
    }
    pub fn challenging(&self) -> bool {
        self.encounters
            .last()
            .is_some_and(|c| c.event == self.event && !c.cleared && !c.retreat)
    }
    pub fn respond(&mut self, g: &mut Game, round: usize, play: u8) -> bool {
        if !self.waiting || !self.challenging() || self.tactical_active() || play > 3 {
            return false;
        }
        let c = self.encounters.last_mut().unwrap();
        if round != c.plays.len() || round >= 4 {
            return false;
        }
        let i = if c.event == 17 { 0 } else { 2 };
        let a = &mut g.agents[i];
        let gear = &mut self.people[i];
        c.plays.push(play);
        if play == 3 {
            c.retreat = true;
        } else if play == c.pattern[round] {
            c.progress += 1;
        } else {
            let mut dmg = 8 + 4 * i32::from(self.difficulty);
            if gear.armor > 0 {
                gear.armor -= 1;
                dmg -= 6;
            }
            if a.hp - dmg <= 25 && gear.rope > 0 {
                gear.rope -= 1;
                gear.rescues += 1;
                dmg = 0;
            }
            let taken = dmg.min(a.hp - 1);
            c.damage += taken;
            a.hp -= taken;
            if a.hp <= 25 {
                c.retreat = true;
            }
        }
        c.cleared = c.progress >= c.required;
        if !c.cleared && c.plays.len() == 4 {
            c.retreat = true;
        }
        if c.cleared {
            gear.xp += 2;
            a.bag.renown += 4;
            if c.event == 17 {
                self.safe_woods = true;
            } else {
                self.charts += 1;
            }
        } else if c.retreat {
            a.cancel();
            a.dest = g
                .map
                .sites
                .iter()
                .position(|s| s.kind == "village" && s.island == 1);
            a.path = g.map.path(a.pos, g.map.landmark(1, "village").pos);
            a.reason = "撤回苇风镇疗伤".into();
            a.note(g.tick, a.reason.clone());
        }
        true
    }
    pub fn autopilot_challenge(&mut self, g: &mut Game) {
        if self.tactical_active() {
            return;
        }
        while self.challenging() {
            let challenge = self.encounters.last().unwrap();
            let round = challenge.plays.len();
            if !self.respond(g, round, challenge.pattern[round]) {
                break;
            }
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Legacy {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fair: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clinic: Option<usize>,
    #[serde(default)]
    pub patron: Option<usize>,
    pub season: u32,
    pub ending: u8,
    pub witness: usize,
    pub memory: u8,
    pub repairs: [u8; 2],
}
impl Voyage {
    pub fn carry_over(&self, id: String) -> Option<Self> {
        if self.frontier.trip.is_some(){return None}
        let ending = self.ending?;
        let witness = self.heir?;
        let memory = self.people[witness]
            .facts
            .iter()
            .copied()
            .rev()
            .find(|e| *e < 24)?;
        let mut ports = [0, 1, 2, 3, 4];
        ports.sort_by_key(|i| {
            let p = &self.ports[*i];
            (p.route, p.clinic, std::cmp::Reverse(p.patients))
        });
        let legacy = Legacy {
            fair: self.fair.as_ref().and_then(crate::fair::Fair::hometown),
            clinic: self.community_clinic(),
            patron: self.guild.as_ref().and_then(|h| h.first),
            season: self.legacy.as_ref().map_or(2, |l| l.season + 1),
            ending,
            witness,
            memory,
            repairs: [ports[0] as u8, ports[1] as u8],
        };
        let mut fresh = Self::new(id, self.auto, self.difficulty);
        fresh.frontier=self.frontier.next_season();
        fresh.harbors = self.harbors.as_ref().map(|_| Default::default());
        fresh.alerts = self.alerts.as_ref().map(|_| vec![]);
        fresh.guild = self.guild.as_ref().map(|_| Default::default());
        fresh.pledges = self.pledges.as_ref().map(|p| crate::pledges::Pledges {
            delegate: p.delegate,
            ..Default::default()
        });
        fresh.journal = self.journal.as_ref().map(|book| crate::field::Journal {
            strategy: book.strategy.as_ref().map(|s| crate::field::Strategy {
                revision: 0,
                ..s.clone()
            }),
            ..Default::default()
        });
        fresh.rescues = self.rescues.as_ref().map(|_| vec![]);
        if let Some(list) = &self.callings {
            let mut next = std::array::from_fn(|i| crate::calling::Calling::new(list[i].role));
            if let Some(choice) = list[witness].final_choice() {
                next[witness].heirloom = Some(choice);
                if choice == 0 {
                    fresh.people[witness].xp += 2;
                } else {
                    fresh.ports[list[witness].home()].trust += 8;
                }
            }
            fresh.callings = Some(next);
        }
        match ending {
            0 => {
                fresh.repairs = 1;
                fresh.ledger.wood += 2;
            }
            1 => {
                for p in &mut fresh.ports {
                    p.trust += 5;
                }
                fresh.ledger.food += 3;
            }
            _ => {
                for i in legacy.repairs {
                    fresh.ports[usize::from(i)].patients += 2;
                }
                fresh.ledger.herb += 2;
            }
        }
        if let Some(k) = legacy.patron {
            fresh.ports[k].trust += 5;
            match k {
                0 => fresh.ledger.food += 4,
                1 => fresh.ledger.herb += 2,
                2 => fresh.ledger.ore += 2,
                3 => fresh.ledger.wood += 3,
                _ => fresh.charts += 1,
            }
        }
        if let Some(k) = legacy.clinic {
            fresh.ports[k].clinic = true;
            fresh.ports[k].trust += 4;
        }
        if let Some(k) = legacy.fair {
            fresh.ports[k].trust += 6;
            fresh.ports[k].stock[0] += 8;
            fresh.ledger.food += 2;
        }
        fresh.legacy = Some(legacy);
        Some(fresh)
    }
    pub fn helped_ports(&self) -> usize {
        let mut places = [false; 5];
        for r in self.rounds.iter().flat_map(|row| &row.visits) {
            if r.repeat {
                places[r.port] = true;
            }
        }
        if let Some(f) = &self.fleet {
            if let Some([med, light]) = f.on_time {
                places[0] |= light;
                places[1] |= med;
            }
        }
        for m in self.mail.iter().filter(|m| m.on_time()) {
            places[m.target()] = true;
        }
        for receipt in &self.history {
            match (receipt.event, receipt.choice) {
                (8, 0) | (16, 0) | (17, 0) => places[3] = true,
                (8, 1) => places[0] = true,
                (10, 0) => places[1] = true,
                (12, 0) => places[2] = true,
                (19, 0) => places.fill(true),
                (23, 1) => places[4] = true,
                (23, 0) if self.charts >= 3 || self.dock => places[4] = true,
                _ => {}
            }
        }
        places.into_iter().filter(|x| *x).count()
    }
}
