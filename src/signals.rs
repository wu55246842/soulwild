//! Boss tells are broadcast at departure. No extra time stops, no free resources.
//! Every response settles once on the marked round. Legacy fights keep their original rules.
use super::*;
// round, armor, extra incoming damage, exhaustion, enemy healing,
// break damage, break exposure, cover, remaining fatigue on cover.
const MOVES: [[u32; 9]; 25] = [
    [2, 14, 1, 0, 0, 7, 4, 6, 0],
    [2, 7, 6, 3, 0, 10, 5, 8, 1],
    [3, 11, 2, 0, 12, 15, 6, 5, 0],
    [2, 9, 0, 9, 0, 9, 3, 4, 2],
    [3, 18, 4, 4, 0, 13, 6, 8, 0],
    [2, 0, 7, 4, 0, 9, 3, 6, 1],
    [3, 0, 9, 0, 0, 16, 7, 10, 0],
    [2, 3, 1, 12, 0, 12, 4, 4, 3],
    [2, 0, 4, 6, 9, 8, 4, 8, 1],
    [3, 4, 6, 9, 0, 14, 5, 7, 0],
    [2, 16, 0, 0, 0, 9, 3, 5, 0],
    [2, 9, 4, 0, 5, 12, 5, 6, 0],
    [3, 7, 8, 3, 0, 16, 6, 7, 1],
    [2, 12, 0, 7, 0, 8, 3, 7, 0],
    [3, 10, 4, 0, 15, 18, 7, 6, 0],
    [2, 0, 0, 6, 18, 8, 3, 5, 0],
    [3, 4, 5, 0, 14, 17, 6, 7, 0],
    [2, 5, 2, 10, 6, 13, 4, 4, 1],
    [2, 0, 6, 3, 8, 9, 3, 8, 0],
    [3, 0, 3, 0, 24, 15, 6, 9, 0],
    [2, 0, 5, 7, 0, 12, 5, 6, 0],
    [2, 8, 3, 0, 10, 10, 4, 4, 0],
    [3, 0, 7, 7, 5, 18, 7, 9, 2],
    [2, 5, 0, 12, 5, 11, 3, 6, 1],
    [3, 6, 6, 6, 9, 16, 6, 8, 0],
];
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Signals {
    // 0 follow the current stance automatically, 1 break, 2 cover.
    policy: usize,
    serial: u32,
    seen: [u32; 25],
    resolved: [[u32; 3]; 25],
    active: Option<Warning>,
    recent: Vec<Outcome>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Warning {
    id: u32,
    topic: usize,
    choice: usize,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Outcome {
    id: u32,
    topic: usize,
    day: u32,
    choice: usize,
    damage: u32,
    harm: u32,
    drain: u32,
    healed: u32,
}
#[derive(Default)]
pub(super) struct Exchange {
    pub(super) armor: u32,
    pub(super) strike: u32,
    pub(super) impact: i32,
    pub(super) fatigue: i32,
    pub(super) recover: u32,
}
impl Signals {
    pub(super) fn empty(&self) -> bool {
        self.policy == 0 && self.serial == 0
    }
    pub(super) fn ready_on(&self, day: u32) -> bool {
        self.recent.last().map_or(true, |o| day >= o.day + 2)
    }
    pub(super) fn pending_too_soon(&self, day: u32) -> bool {
        self.active.is_some() && !self.ready_on(day)
    }
    pub(super) fn clear(&mut self) {
        self.active = None;
    }
    pub(super) fn announce(&mut self, k: usize, rank: u32, seed: u32) {
        let topic = k * 5 + ((rank + hash(seed ^ k as u32) % 5) % 5) as usize;
        self.serial += 1;
        self.seen[topic] += 1;
        self.active = Some(Warning {
            id: self.serial,
            topic,
            choice: self.policy,
        });
    }
    pub(super) fn valid(&self, q: &Quest, day: u32, g: &Game) -> bool {
        if self.policy > 2
            || g.schema < 45 && !self.empty()
            || self.serial > day / 2
            || self.recent.len() > 12
            || self.seen.iter().map(|&x| u64::from(x)).sum::<u64>() != u64::from(self.serial)
        {
            return false;
        }
        let mut left = self.resolved;
        let mut prev = 0;
        let mut prev_day = 0;
        for o in &self.recent {
            if o.id <= prev
                || o.id > self.serial
                || o.topic >= 25
                || o.day > day
                || o.day < 4
                || o.day < prev_day + 2
                || o.choice > 2
                || left[o.topic][o.choice] == 0
                || o.damage > 260
                || o.harm > 297
                || o.drain > 36
                || o.healed > MOVES[o.topic][4]
                || o.choice == 1 && (o.healed != 0 || o.drain != 0)
                || o.choice == 2 && o.drain > 3 * MOVES[o.topic][8]
                || o.choice == 0 && o.drain > 3 * MOVES[o.topic][3]
            {
                return false;
            }
            left[o.topic][o.choice] -= 1;
            prev = o.id;
            prev_day = o.day;
        }
        if let Some(o) = self.active {
            let Some(p) = q.party.as_ref() else {
                return false;
            };
            if !p.boss
                || p.k >= 5
                || o.topic >= 25
                || o.choice > 2
                || o.id != self.serial
                || o.id <= prev
                || p.round >= MOVES[o.topic][0]
                || o.topic / 5 != p.k
                || o.topic % 5
                    != ((q.bosses[p.k] % 5 + hash(g.map.seed ^ p.k as u32) % 5) % 5) as usize
            {
                return false;
            }
        }
        for (i, a) in self.resolved.iter().enumerate() {
            if u64::from(a[0])
                + u64::from(a[1])
                + u64::from(a[2])
                + u64::from(self.active.is_some_and(|x| x.topic == i))
                > u64::from(self.seen[i])
                || self.recent.len() < 12 && left[i] != [0; 3]
            {
                return false;
            }
        }
        true
    }
    pub(super) fn exchange(&self, t: &Team, stance: usize) -> Exchange {
        let Some(o) = self.active else {
            return Exchange::default();
        };
        let [round, armor, hit, drain, recover, bonus, exposure, guard, fatigue] = MOVES[o.topic];
        if t.round != round {
            return Exchange::default();
        }
        let choice = if o.choice == 0 {
            [0, 2, 1][stance]
        } else {
            o.choice
        };
        if choice == 1 {
            Exchange {
                strike: bonus,
                impact: exposure as i32,
                ..Default::default()
            }
        } else if choice == 0 {
            Exchange {
                armor,
                strike: bonus / 2,
                impact: hit as i32,
                fatigue: drain as i32,
                recover,
            }
        } else {
            Exchange {
                armor,
                impact: -(guard as i32),
                fatigue: fatigue as i32,
                recover,
                ..Default::default()
            }
        }
    }

    pub(super) fn finish(
        &mut self,
        t: &Team,
        stance: usize,
        day: u32,
        damage: u32,
        harm: u32,
        drain: u32,
        healed: u32,
    ) {
        let Some(o) = self.active else { return };
        if t.round != MOVES[o.topic][0] {
            return;
        }
        let choice = if o.choice == 0 {
            [0, 2, 1][stance]
        } else {
            o.choice
        };
        self.active = None;
        self.resolved[o.topic][choice] += 1;
        if self.recent.len() == 12 {
            self.recent.remove(0);
        }
        self.recent.push(Outcome {
            id: o.id,
            topic: o.topic,
            day,
            choice,
            damage,
            harm,
            drain,
            healed,
        });
    }
}
impl Quest {
    // Returning a team at the map change uses the same rest period as a
    // recall. Keep past outcomes, supplies spent and any longer cooldown.
    pub(in crate::living::village::society) fn end_season(&mut self, day: u32) {
        if self.party.take().is_some() {
            self.ready = self.ready.max(day + 2);
        }
        self.signals.clear()
    }
    pub(in crate::living::village::society) fn counter(
        &mut self,
        serial: u32,
        choice: usize,
        expected: usize,
    ) -> bool {
        if choice > 2 || expected == choice {
            return false;
        }
        if serial == 0 {
            if self.party.is_some() || self.signals.policy != expected {
                return false;
            }
            self.signals.policy = choice;
        } else {
            let Some(o) = self.signals.active.as_mut() else {
                return false;
            };
            if o.id != serial || o.choice != expected {
                return false;
            }
            o.choice = choice;
        }
        true
    }
}
impl Society {
    pub(in crate::living::village) fn maneuvers(&self) -> [[u32; 9]; 25] {
        MOVES
    }
}
