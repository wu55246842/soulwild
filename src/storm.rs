//! E07 records the three positions at departure. Shore crews settle at the cutoff.
use crate::{
    sim::{Game, Mind},
    voyage::Voyage,
};
use serde::{Deserialize, Serialize};

pub const MARKER: u64 = 180;
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Voice {
    pub plan: u8,
    pub trust: i16,
    pub peer: usize,
    pub cautious: bool,
    pub kind: bool,
    pub bid: bool,
    pub willing: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Storm {
    pub tick: u64,
    pub deadline: u64,
    pub spare: bool,
    pub negotiated: usize,
    pub queue: u32,
    pub voices: [Voice; 3],
    pub result: Option<Shore>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shore {
    pub stock: [u32; 2],
    pub used: [bool; 2],
    pub waiting: u32,
}
impl Voice {
    fn choose(&self, i: usize, spare: bool, winner: usize, queue: u32, word: Option<usize>) -> u8 {
        if i == 0 {
            if let Some(courier) = word {
                if spare {
                    return 3;
                }
                return if winner + 1 == courier {
                    2
                } else {
                    (courier - 1) as u8
                };
            }
            if spare && (self.kind || self.cautious || queue >= 2) {
                return 3;
            }
            if queue >= 2 && (self.kind || self.trust >= 6) {
                return 0;
            }
            if self.cautious && queue == 0 {
                return 1;
            }
            return 2;
        }
        if spare && (self.kind || self.cautious || self.trust >= 6) {
            return 3;
        }
        if !self.bid && !self.cautious && (winner == i - 1 || self.trust >= 6) {
            return 2;
        }
        (i - 1) as u8
    }
}
impl Shore {
    fn usage(voices: &[Voice; 3], on_time: [bool; 2], stock: [u32; 2]) -> [bool; 2] {
        std::array::from_fn(|j| !on_time[j] && voices[j + 1].willing && stock[j] > 0)
    }
}
impl Storm {
    pub fn valid(&self, v: &Voyage, g: &Game) -> bool {
        let (Some(r), Some(f)) = (v.history.get(6), v.fleet.as_ref()) else {
            return false;
        };
        if g.schema < 16
            || v.harbors.is_none()
            || v.journal.is_none()
            || v.rescues.is_none()
            || r.choice > 3
            || self.tick != r.tick
            || self.tick != f.depart
            || self.tick > g.tick
            || self.deadline < self.tick
            || self.deadline - self.tick > 90
            || self.queue >= 1000
            || (v.event == 8 && !v.waiting && self.deadline != v.opened.saturating_add(90))
            || self.spare && self.deadline - self.tick < 65
            || (r.choice == 3 && self.deadline - self.tick >= 65 && !self.spare)
            || f.winner > 1
        {
            return false;
        }
        let winner = self.negotiated;
        if winner > 1
            || (r.choice == 2 && winner != f.winner)
            || (f.scores[0] != f.scores[1] && winner != usize::from(f.scores[1] > f.scores[0]))
        {
            return false;
        }
        let eta = Voyage::arrivals(self.tick, r.choice, f.winner);
        if f.eta != eta || (r.choice != 2 && f.winner != usize::from(r.choice == 1)) {
            return false;
        }
        for (i, s) in self.voices.iter().enumerate() {
            if s.peer != peer(i)
                || !(-1000..=1000).contains(&s.trust)
                || s.kind && s.cautious
                || s.bid != bid(v, i)
                || s.plan
                    != s.choose(
                        i,
                        self.spare,
                        winner,
                        self.queue,
                        v.word.as_ref().map(|w| w.courier),
                    )
            {
                return false;
            }
        }
        let on_time = f.eta.map(|t| t <= self.deadline);
        if g.tick < self.deadline {
            return self.result.is_none() && f.on_time.is_none() && v.event == 8 && !v.waiting;
        }
        f.on_time == Some(on_time)
            && self.result.as_ref().is_some_and(|a| {
                a.stock.iter().all(|&x| x < 1_000_000)
                    && a.waiting < 1000
                    && (if on_time[0] {
                        a.waiting == 0
                    } else {
                        a.waiting >= 3
                    })
                    && a.used == Shore::usage(&self.voices, on_time, a.stock)
            })
    }
}
fn peer(i: usize) -> usize {
    if i == 0 {
        1
    } else {
        3 - i
    }
}
fn bid(v: &Voyage, i: usize) -> bool {
    match i {
        1 => v.choice(2) == Some(0),
        2 => v.choice(6) == Some(1),
        _ => false,
    }
}
impl Voyage {
    /// Hold the tie-break at departure. A later favor must never rewrite the vote.
    /// A short window in an older log cannot prove a spare was ready.
    pub fn storm_review(&self) -> Option<[Option<[u64; 2]>; 4]> {
        let log = self.storm_log.as_ref()?;
        log.result.as_ref()?;
        let picked = self.choice(7)?;
        Some([
            Some(Self::arrivals(log.tick, 0, 0)),
            Some(Self::arrivals(log.tick, 1, 1)),
            Some(Self::arrivals(log.tick, 2, log.negotiated)),
            (log.spare || picked == 3).then(|| Self::arrivals(log.tick, 3, 0)),
        ])
    }
    pub fn storm_preview(&self, g: &Game) -> Option<Storm> {
        if self.event != 7
            || !self.waiting
            || self.harbors.is_none()
            || self.journal.is_none()
            || self.rescues.is_none()
        {
            return None;
        }
        let deadline = self.opened + 90;
        let spare = self.boats > 0 && self.ship_ready <= g.tick && g.tick + 65 <= deadline;
        let queue = self.ports[1].patients;
        let winner = self.boat_plan(2, g.tick).winner;
        let voices = std::array::from_fn(|i| {
            let a = &g.agents[i];
            let mut voice = Voice {
                plan: 0,
                trust: self.people[i].trust[peer(i)],
                peer: peer(i),
                cautious: a.mind.nature == "谨慎",
                kind: a.mind.nature == "仁慈",
                bid: bid(self, i),
                willing: Mind::allowed_goals(&a.persona).contains(&"助人"),
            };
            voice.plan = voice.choose(
                i,
                spare,
                winner,
                queue,
                self.word.as_ref().map(|w| w.courier),
            );
            voice
        });
        Some(Storm {
            tick: g.tick,
            deadline,
            spare,
            queue,
            negotiated: winner,
            voices,
            result: None,
        })
    }
    pub fn settle_shore(&mut self, on_time: [bool; 2]) {
        let Some(log) = &mut self.storm_log else {
            return;
        };
        if log.result.is_some() {
            return;
        }
        let stock = [self.ports[1].stock[2], self.ports[0].stock[1]];
        let used = Shore::usage(&log.voices, on_time, stock);
        let waiting = self.ports[1].patients;
        if used[0] {
            let p = &mut self.ports[1];
            p.stock[2] -= 1;
            p.spent[2] += 1;
            p.treat(1);
        }
        if used[1] {
            let p = &mut self.ports[0];
            p.stock[1] -= 1;
            p.spent[1] += 1;
        }
        log.result = Some(Shore {
            stock,
            used,
            waiting,
        });
    }
    pub fn temporary_marker(&self, t: u64) -> bool {
        self.storm_log.as_ref().is_some_and(|s| {
            s.result.as_ref().is_some_and(|r| r.used[1])
                && t >= s.deadline
                && t - s.deadline < MARKER
        })
    }
    pub fn storm_memory(&self, i: usize) -> String {
        let Some(s) = &self.storm_log else {
            return String::new();
        };
        let plans = ["药箱先行", "灯芯先行", "协商", "双船"];
        let Some(c) = self.choice(7) else {
            return String::new();
        };
        let mut text = format!(
            "风暴前我建议{}，实际采用{}。",
            plans[s.voices[i].plan as usize], plans[c as usize]
        );
        if let Some(r) = &s.result {
            if i != 2 && r.used[0] {
                text.push_str("岸上用一株药草先救治了一人。");
            }
            if i != 1 && r.used[1] {
                text.push_str("岸上用一份木材布设了临时浮标。");
            }
        }
        text
    }
}
