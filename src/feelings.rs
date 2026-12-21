//! Persistent personal stress and safety. Only simulation ticks update them.
use crate::sim::{Agent, Game};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const BREAK: u8 = 18;
const COOLDOWN: u64 = 180;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cause {
    Injury,
    Storm,
    Exhaustion,
    Meal,
    Camp,
    Port,
    Help,
    Promise,
    Breach,
    Break,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct Change {
    pub tick: u64,
    pub cause: Cause,
    pub pressure: i16,
    pub safety: i16,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct Feelings {
    pub pressure: u8,
    pub safety: u8,
    pub recent: Vec<Change>,
    pub remaining: u8,
    pub rested: Option<u64>,
    last_storm: Option<u64>,
    pub detour: Option<u64>,
}
impl Default for Feelings {
    fn default() -> Self {
        Self {
            pressure: 0,
            safety: 55,
            recent: vec![],
            remaining: 0,
            rested: None,
            last_storm: None,
            detour: None,
        }
    }
}
impl Feelings {
    pub fn valid(&self, t: u64) -> bool {
        self.pressure <= 100
            && self.safety <= 100
            && self.remaining <= BREAK
            && self.recent.len() <= 5
            && self.recent.windows(2).all(|w| w[0].tick >= w[1].tick)
            && self.recent.iter().all(|x| {
                x.tick <= t
                    && (-100..=100).contains(&x.pressure)
                    && (-100..=100).contains(&x.safety)
            })
            && [self.rested, self.last_storm, self.detour]
                .into_iter()
                .flatten()
                .all(|x| x <= t)
            && (self.remaining == 0 || self.cooldown(t) == 0)
    }
    pub fn cooldown(&self, t: u64) -> u64 {
        self.rested
            .map_or(0, |r| r.saturating_add(COOLDOWN).saturating_sub(t))
    }
    pub fn update(&mut self, cause: Cause, t: u64) {
        let (p, s) = match cause {
            Cause::Injury => (28, -15),
            Cause::Storm => {
                if self.last_storm.is_some_and(|x| t.saturating_sub(x) < 90) {
                    return;
                }
                self.last_storm = Some(t);
                (14, -8)
            }
            Cause::Exhaustion => (16, -4),
            Cause::Meal => (-6, 3),
            Cause::Camp => (-12, 5),
            Cause::Port => (-42, 18),
            Cause::Help => (-20, 20),
            Cause::Promise => (-10, 12),
            Cause::Breach => (20, -18),
            Cause::Break => (-38, 16),
        };
        let change = |v: u8, d: i16| (v as i16 + d).clamp(0, 100) - v as i16;
        let pressure = change(self.pressure, p);
        let safety = change(self.safety, s);
        if pressure == 0 && safety == 0 {
            return;
        }
        self.pressure = (self.pressure as i16 + pressure) as u8;
        self.safety = (self.safety as i16 + safety) as u8;
        self.recent.insert(
            0,
            Change {
                tick: t,
                cause,
                pressure,
                safety,
            },
        );
        self.recent.truncate(5);
    }
    pub fn settle(&mut self, t: u64) {
        if t % 30 == 0 {
            self.pressure = self.pressure.saturating_sub(1);
            self.safety = match self.safety {
                0..=54 => self.safety + 1,
                55 => 55,
                _ => self.safety - 1,
            };
        }
    }
}
impl Agent {
    pub fn strain(&self) -> i16 {
        let f = &self.feelings;
        (f.pressure as i16 + (55 - f.safety as i16) / 2 + (40 - self.energy).max(0) as i16 / 2)
            .clamp(0, 100)
    }
    pub fn threshold(&self) -> i16 {
        match self.mind.nature.as_str() {
            "谨慎" => 55,
            "勇敢" => 80,
            _ => 65,
        }
    }
    pub fn wary(&self) -> bool {
        self.strain() >= self.threshold()
    }
    pub fn take_break(&mut self, t: u64) {
        self.feelings.remaining = BREAK;
        self.revision += 1;
        self.note(t, "开始短休，暂缓日常行程");
    }
    pub fn progress_break(&mut self, t: u64) -> bool {
        if self.feelings.remaining == 0 {
            return false;
        }
        self.feelings.remaining -= 1;
        if self.feelings.remaining == 0 {
            self.feelings.update(Cause::Break, t);
            self.feelings.rested = Some(t);
            self.energy = (self.energy + 32).min(100);
            self.note(t, "短休结束，继续原行程");
        }
        true
    }
}
impl Game {
    fn break_block(&self, i: usize) -> Option<&'static str> {
        let a = &self.agents[i];
        if self.voyage.as_ref().is_some_and(|v| v.busy(i)) {
            return Some("duty");
        }
        if self.map.tiles[a.pos] < 2 {
            return Some("sea");
        }
        if a.feelings.remaining > 0 {
            return Some("resting");
        }
        if a.feelings.cooldown(self.tick) > 0 {
            return Some("cooldown");
        }
        if a.energy > 80 && a.feelings.pressure < 10 && a.feelings.safety >= 55 {
            return Some("fresh");
        }
        None
    }
    pub fn request_break(&mut self, i: usize, revision: u64) -> bool {
        if i >= self.agents.len()
            || revision >= u64::MAX - 10000
            || self.agents[i].revision != revision
            || self.break_block(i).is_some()
        {
            return false;
        }
        self.agents[i].take_break(self.tick);
        true
    }
    pub fn feelings_info(&self) -> Vec<Value> {
        self.agents
            .iter()
            .enumerate()
            .map(|(i, a)| {
                json!({
                    "block":self.break_block(i),"cooldown":a.feelings.cooldown(self.tick),
                    "duration":BREAK,"strain":a.strain(),"threshold":a.threshold(),
                    "wary":a.wary()
                })
            })
            .collect()
    }
}
#[cfg(test)]
#[path = "../tests/internal/feelings.rs"]
mod tests;
