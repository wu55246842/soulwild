//! A guide can give one courier their word at E06. The fleet and rescue
//! receipts are the only sources of outcomes. No client-supplied rewards.
use crate::{sim::Game, voyage::Voyage};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Word {
    pub courier: usize,
    tick: u64,
    names: [String; 2],
    // Exact cutoff, recorded at dispatch since Voyage.opened moves on.
    deadline: Option<u64>,
}

impl Word {
    pub fn valid(&self, v: &Voyage, g: &Game) -> bool {
        if !(1..=2).contains(&self.courier)
            || self.tick > g.tick
            || v.event < 6
            || v.journal.is_none()
            || v.rescues.is_none()
            || self
                .names
                .iter()
                .any(|s| s.trim().is_empty() || s.chars().count() > 12)
        {
            return false;
        }
        if v.event == 6 {
            return v.waiting && self.tick >= v.opened && self.deadline.is_none();
        }
        if !v.history.get(5).is_some_and(|r| r.tick >= self.tick) {
            return false;
        }
        if v.event == 7 {
            return self.deadline.is_none();
        }
        let (Some(f), Some(deadline), Some(receipt)) = (&v.fleet, self.deadline, v.history.get(6))
        else {
            return false;
        };
        if receipt.tick != f.depart
            || deadline < f.depart
            || deadline > f.depart.saturating_add(90)
            || deadline < self.tick
            || (v.event == 8 && !v.waiting && deadline != v.opened.saturating_add(90))
            || f.winner > 1
            || receipt.choice > 3
        {
            return false;
        }
        let expected = f.eta.map(|t| t <= deadline);
        f.on_time
            == if g.tick >= deadline {
                Some(expected)
            } else {
                None
            }
            && (v.event == 8 && !v.waiting || f.on_time.is_some())
    }
}

impl Voyage {
    pub fn give_word(&mut self, g: &Game, revision: u32, courier: usize) -> bool {
        if self.event != 6
            || !self.waiting
            || self.auto
            || self.mail_run().is_some()
            || self.revision != revision
            || self.word.is_some()
            || self.journal.is_none()
            || self.rescues.is_none()
            || !(1..=2).contains(&courier)
        {
            return false;
        }
        self.word = Some(Word {
            courier,
            tick: g.tick,
            deadline: None,
            names: [0, courier].map(|i| g.agents[i].persona.name.clone()),
        });
        true
    }
    pub fn seal_word(&mut self) {
        if let Some(w) = &mut self.word {
            w.deadline = Some(self.opened + 90);
        }
    }
    pub fn kept_word(&self) -> Option<bool> {
        let i = self.word.as_ref()?.courier;
        Some(self.fleet.as_ref()?.on_time?[i - 1])
    }
    pub fn mended(&self) -> Option<u64> {
        let w = self.word.as_ref()?;
        let r = self.rescues.as_ref()?.first()?;
        if self.kept_word() == Some(false)
            && r.event == 8
            && r.scout == w.courier
            && r.helper == Some(0)
            && !r.late
        {
            r.finished
        } else {
            None
        }
    }
    pub fn word_recall(&self, i: usize) -> String {
        let Some(w) = &self.word else {
            return String::new();
        };
        if i != 0 && i != w.courier {
            return String::new();
        }
        let task = if w.courier == 1 { "药箱" } else { "灯芯" };
        let state = match self.kept_word() {
            None => "尚未结算",
            Some(true) => "如期送达，信任增加",
            Some(false) if self.mended().is_some() => "曾误期，领队后来及时接应了我方伤员",
            Some(false) => "未能兑现，信任下降",
        };
        format!(
            " E06 领队答应旅人{}让{}准时抵达，{}。",
            w.courier + 1,
            task,
            state
        )
    }
    // Only the two signatories carry this experience into the final council.
    pub fn word_memory(&self, i: usize) -> Option<(&'static str, u64, u8)> {
        let w = self.word.as_ref()?;
        if i != 0 && i != w.courier {
            return None;
        }
        if let Some(t) = self.mended() {
            return Some(("reconciled", t, 1));
        }
        Some(if self.kept_word()? {
            ("honored", w.deadline?, 1)
        } else {
            ("broken", w.deadline?, 0)
        })
    }
    pub fn crossing_info(&self, g: &Game) -> Option<Value> {
        if self.journal.is_none() || self.rescues.is_none() || self.event < 6 {
            return None;
        }
        let deciding = matches!(self.event, 6 | 7) && self.waiting && self.mail_run().is_none();
        if !deciding && self.word.is_none() {
            return None;
        }
        let mut voices = vec![];
        let storm = self.storm_preview(g);
        if deciding {
            for i in 1..=2 {
                let a = &g.agents[i];
                let bid = if i == 1 {
                    self.choice(2) == Some(0)
                } else {
                    self.choice(6) == Some(1)
                };
                let anxious = self.people[i].trust[0] < 0 || a.mind.nature == "谨慎" || bid;
                let spare = self.boats > 0
                    && self.ship_ready <= g.tick
                    && (self.event == 6 || g.tick + 65 <= self.opened + 90);
                let shares = a.mind.nature == "仁慈"
                    || a.mind.nature == "谨慎"
                    || self.people[i].trust[3 - i] >= 6;
                let alt = if spare && shares {
                    3
                } else if self.event == 7 && !anxious && self.boat_plan(2, g.tick).winner == i - 1 {
                    2
                } else {
                    (i - 1) as u8
                };
                let alt = storm.as_ref().map_or(alt, |s| s.voices[i].plan);
                voices.push(
                    json!({"agent":i,"bid":bid,"anxious":anxious,"trust":self.people[i].trust[0],
                    "plan":alt,"nature":a.mind.nature,"shares":shares}),
                );
            }
        }
        Some(
            json!({"voices":voices,"storm":storm,"kept":self.kept_word(),"mended":self.mended(),
            "canSign":deciding && self.event==6 && !self.auto && self.word.is_none()}),
        )
    }
    pub fn crossing_pick(&self, g: &Game) -> u8 {
        let Some(w) = &self.word else { return 2 };
        if self.allowed(3, g) && g.tick + 65 <= self.opened + 90 {
            return 3;
        }
        if self.boat_plan(2, g.tick).winner == w.courier - 1 {
            2
        } else {
            (w.courier - 1) as u8
        }
    }
}
#[cfg(test)]
#[path = "../tests/internal/crossing.rs"]
mod tests;
