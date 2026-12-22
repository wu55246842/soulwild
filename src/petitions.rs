//! Local petitions are paid out of the outpost's own inventory. Results
//! measure the actual change after caps, weather and trade restrictions.
use super::*;
const TERMS: [[u8; 7]; 28] = [
    [0, 2, 1, 7, 1, 2, 1],
    [1, 0, 4, 1, 2, 2, 2],
    [2, 2, 3, 6, 1, 1, 8],
    [3, 0, 3, 5, 1, 1, 3],
    [4, 0, 3, 5, 0, 1, 2],
    [5, 1, 2, 1, 0, 2, 4],
    [6, 2, 1, 3, 0, 3, 2],
    [7, 1, 2, 8, 1, 1, 6],
    [2, 2, 1, 7, 2, 2, 3],
    [1, 0, 2, 2, 1, 3, 1],
    [6, 2, 2, 3, 1, 3, 4],
    [3, 0, 4, 5, 0, 2, 8],
    [4, 0, 4, 4, 1, 1, 6],
    [5, 1, 2, 1, 0, 3, 3],
    [0, 1, 3, 7, 2, 1, 1],
    [7, 2, 1, 6, 2, 2, 8],
    [0, 1, 3, 4, 2, 1, 7],
    [1, 0, 3, 2, 2, 1, 3],
    [2, 2, 1, 7, 1, 2, 6],
    [4, 0, 5, 5, 0, 2, 4],
    [5, 0, 2, 2, 1, 1, 6],
    [3, 1, 2, 1, 0, 4, 5],
    [7, 2, 1, 8, 2, 1, 6],
    [6, 2, 1, 7, 0, 3, 4],
    [0, 0, 3, 2, 2, 1, 7],
    [6, 2, 1, 3, 1, 3, 1],
    [1, 0, 2, 4, 0, 2, 5],
    [4, 1, 3, 8, 1, 2, 6],
];
pub(in crate::frontier) fn details(k: usize) -> [[u8; 7]; 4] {
    std::array::from_fn(|i| TERMS[k * 4 + i])
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Case {
    topic: usize,
    posted: u32,
    choice: Option<u8>,
    started: u32,
    result: u32,
}
impl Case {
    fn effect(&self) -> u8 {
        TERMS[self.topic][3 + self.choice.unwrap_or_default() as usize * 3]
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub(super) struct Petitions {
    offered: [u32; 4],
    paid: [[u32; 2]; 4],
    missed: u32,
    // Additional food, raw, extra processing, resident arrivals and delivered batches.
    gains: [u32; 5],
    next: u32,
    recent: Vec<Case>,
    current: Option<Case>,
}
impl Petitions {
    pub(super) fn empty(&self) -> bool {
        self.offered == [0; 4]
    }
    pub(super) fn accounts(&self, k: usize, days: u32) -> Option<([u32; 3], [u32; 5])> {
        let mut debit = [0u32; 3];
        let mut opportunities = 0u64;
        let mut paid = 0u64;
        let mut ceilings = [0u64; 5];
        for j in 0..4 {
            let fees = TERMS[k * 4 + j];
            let count = self.offered[j];
            if count > days / 4
                || u64::from(self.paid[j][0]) + u64::from(self.paid[j][1]) > u64::from(count)
            {
                return None;
            }
            opportunities += u64::from(count);
            for a in 0..2 {
                let n = self.paid[j][a];
                paid += u64::from(n);
                debit[fees[1 + a * 3] as usize] += n * u32::from(fees[2 + a * 3]);
                let (slot, amount) = match fees[3 + a * 3] {
                    1 => (0, 8),
                    2 => (1, 8),
                    3 => (4, 4),
                    4 => (2, 4),
                    5 => (3, 1),
                    6 => (0, 6),
                    7 => (0, 4),
                    8 => (4, 4),
                    _ => unreachable!(),
                };
                ceilings[slot] += u64::from(n) * amount;
            }
        }
        if opportunities == 0 {
            return (self.next == 0
                && self.missed == 0
                && self.current.is_none()
                && self.recent.is_empty()
                && self.gains == [0; 5])
                .then_some((debit, self.gains));
        }
        if opportunities > u64::from(days / 4)
            || self.next > days + 12
            || self
                .gains
                .iter()
                .zip(ceilings)
                .any(|(&n, m)| u64::from(n) > m)
        {
            return None;
        }
        let waiting = self.current.as_ref().is_some_and(|r| r.choice.is_none());
        if paid + u64::from(self.missed) + u64::from(waiting) != opportunities
            || self.recent.len() as u64
                != (opportunities - u64::from(self.current.is_some())).min(6)
        {
            return None;
        }
        let mut previous = 0;
        let mut recorded = self.gains;
        let mut settled = self.paid;
        let mut expired = self.missed;
        for (r, live) in self
            .recent
            .iter()
            .map(|r| (r, false))
            .chain(self.current.iter().map(|r| (r, true)))
        {
            if r.topic / 4 != k
                || r.posted < previous + 4
                || r.posted > days
                || self.offered[r.topic % 4] == 0
            {
                return None;
            }
            previous = r.posted;
            if let Some(a) = r.choice {
                if a > 1
                    || r.started < r.posted
                    || r.started >= r.posted + 3
                    || r.started > days
                    || (days < r.started + 4) != live
                {
                    return None;
                }
                let slot = &mut settled[r.topic % 4][a as usize];
                *slot = slot.checked_sub(1)?;
                let max = [0, 8, 8, 4, 4, 1, 6, 4, 4][r.effect() as usize];
                let slot = [0, 0, 1, 4, 2, 3, 0, 0, 4][r.effect() as usize];
                recorded[slot] = recorded[slot].checked_sub(r.result)?;
                if r.result > max || (days == r.started && r.result != 0) {
                    return None;
                }
            } else {
                if r.started != 0 || r.result != 0 || (days < r.posted + 3) != live {
                    return None;
                }
                if !live {
                    expired = expired.checked_sub(1)?;
                }
            }
        }
        Some((debit, self.gains))
    }
    fn close(&mut self, days: u32) {
        if self.recent.len() == 6 {
            self.recent.remove(0);
        }
        self.recent.push(self.current.take().unwrap());
        self.next = days + 3;
    }
}
impl Post {
    // Use the more efficient recipe before routine packing can consume
    // the same material. Its output is recorded only in the project ledger.
    pub(super) fn special_batch(&mut self) {
        let Some(r) = self.petitions.current.as_mut() else {
            return;
        };
        if r.choice.is_some() && r.effect() == 4 && self.raw >= 2 && self.crates < 8 {
            self.raw -= 2;
            self.crates += 1;
            self.petitions.gains[2] += 1;
            r.result += 1;
        }
    }
    pub(in crate::frontier) fn decide(&mut self, topic: usize, posted: u32, choice: u8) -> bool {
        let Some(r) = self.petitions.current.as_mut() else {
            return false;
        };
        if r.topic != topic
            || r.posted != posted
            || r.choice.is_some()
            || choice > 1
            || self.days >= posted + 3
        {
            return false;
        }
        let plan = TERMS[topic];
        let i = 1 + choice as usize * 3;
        if (self.mode == 3 && matches!(plan[i + 2], 3 | 8))
            || (plan[i + 2] == 5 && self.people >= 12)
        {
            return false;
        }
        let stock = match plan[i] {
            0 => &mut self.food,
            1 => &mut self.raw,
            _ => &mut self.crates,
        };
        let price = u32::from(plan[i + 1]);
        if *stock < price {
            return false;
        }
        *stock -= price;
        self.petitions.paid[topic % 4][choice as usize] += 1;
        r.choice = Some(choice);
        r.started = self.days;
        true
    }
    pub(super) fn local_news(&mut self, port: &mut Port, rich: bool, storm: bool, closed: bool) {
        let day = self.days;
        if let Some(r) = self.petitions.current.as_mut() {
            if r.choice.is_none() {
                if day >= r.posted + 3 {
                    self.petitions.missed += 1;
                    self.petitions.close(day);
                }
                return;
            }
            let a = r.effect();
            let (slot, gain) = match a {
                1 if !storm => (0, 2.min(24 - self.food)),
                2 if self.lean == 0 && self.status != 8 && self.food > 0 => {
                    (1, 2.min(CAP - self.raw))
                }

                5 if r.result == 0
                    && self.people < 12
                    && self.food >= 2 * ((self.people + 3) / 4) =>
                {
                    (3, 1)
                }
                6 if day == r.started + 1 => (0, 6.min(24 - self.food)),
                7 => (0, 1.min(24 - self.food)),
                3 | 8
                    if self.mode != 3 && !closed && !storm && self.crates > 0 && self.lean == 0 =>
                {
                    let k = self.island;
                    let out = EXPORT[k];
                    let input = IMPORT[k];
                    if port.stock[out] + YIELD[k] <= 60
                        && (a == 8 || port.stock[input] > FLOOR[input])
                    {
                        if a == 3 {
                            port.stock[input] -= 1;
                            port.spent[input] += 1;
                        } else {
                            port.goodwill(1)
                        }
                        port.stock[out] += YIELD[k];
                        (4, 1)
                    } else {
                        (4, 0)
                    }
                }
                _ => (0, 0),
            };
            match slot {
                0 => self.food += gain,
                1 => self.raw += gain,
                2 => self.crates += gain,
                3 => self.people += gain,
                4 => self.crates -= gain,
                _ => unreachable!(),
            }
            self.petitions.gains[slot] += gain;
            r.result += gain;
            if day == r.started + 4 {
                self.petitions.close(day)
            }
            return;
        }
        if day < 4 || day < self.petitions.next {
            return;
        }
        let k = self.island;
        let shift = hash(day ^ ((k as u32 + 1) * 1301) ^ self.mined) % 4;
        let eligible =
            (0..4)
                .map(|i| (i + shift as usize) % 4)
                .filter(|&j| match TERMS[k * 4 + j][0] {
                    0 => storm || self.status == 3,
                    1 => rich,
                    2 => self.crates >= 2,
                    3 => self.people < 12 && self.food >= 3,
                    4 => self.sold > 0 && self.food >= 3,
                    5 => self.raw > 0 && !storm,
                    6 => closed || self.crates >= 4,
                    7 => self.packed > 0 && self.crates > 0,
                    _ => false,
                });
        let stock = [self.food, self.raw, self.crates];
        let chosen = eligible
            .filter(|&j| {
                let fee = TERMS[k * 4 + j];
                [1, 4].iter().any(|&i| {
                    stock[fee[i] as usize] >= u32::from(fee[i + 1])
                        && !(self.mode == 3 && matches!(fee[i + 2], 3 | 8))
                        && !(self.people >= 12 && fee[i + 2] == 5)
                })
            })
            .min_by_key(|&j| self.petitions.offered[j]);
        if let Some(j) = chosen {
            self.petitions.offered[j] += 1;
            self.petitions.current = Some(Case {
                topic: k * 4 + j,
                posted: day,
                choice: None,
                started: 0,
                result: 0,
            });
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_paths_pay_once_and_apply_real_effects() {
        let mut ids = std::collections::BTreeSet::new();
        for topic in 0..28 {
            assert!(ids.insert(TERMS[topic]));
            for choice in [0, 1] {
                let k = topic / 4;
                let mut p = Post::new(k);
                p.days = 24;
                p.meals = 24;
                p.harvest = 32;
                p.food = 12;
                p.mined = 26;
                p.raw = 14;
                p.packed = 4;
                p.crates = 4;
                p.status = 5;
                p.petitions.offered[topic % 4] = 1;
                p.petitions.current = Some(Case {
                    topic,
                    posted: 24,
                    choice: None,
                    started: 0,
                    result: 0,
                });
                assert!(p.valid());
                let mut v = Voyage::new("petition".into(), true, 1);
                let port = &mut v.ports[0];
                port.stock[IMPORT[k]] = 48;
                port.stock[EXPORT[k]] = 0;
                assert!(!p.decide(topic, 23, choice));
                assert!(!p.decide(topic, 24, 2));
                let mut broke = p.clone();
                broke.food = 0;
                broke.raw = 0;
                broke.crates = 0;
                assert!(!broke.decide(topic, 24, choice));
                assert!(p.decide(topic, 24, choice));
                assert!(!p.decide(topic, 24, 1 - choice));
                assert!(p.valid());
                for _ in 0..4 {
                    p.dawn(port, false, false, false);
                    p.local_news(port, false, false, false);
                    p = serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
                    assert!(p.valid(), "{topic} {choice} {p:?}");
                }
                let receipt = p.petitions.recent.last().unwrap();
                assert!(receipt.result > 0, "{topic} {choice} {p:?}");
                assert_eq!(receipt.choice, Some(choice));
                assert!(p.petitions.current.is_none());
                p.petitions.paid[topic % 4][choice as usize] += 1;
                assert!(!p.valid());
            }
        }
    }
    #[test]
    fn reachability_at_real_dawns() {
        let mut covered = [0u32; 28];
        let mut done = [[0u32; 2]; 28];
        for seed in [19, 741, 49283] {
            let mut v = Voyage::new("petitions".into(), true, 1);
            for k in 0..7 {
                let mut p = Post::new(k);
                let port = &mut v.ports[0];
                for day in 1..=360u64 {
                    // Simulate an open buyer with varied needs; no edited post stocks.
                    port.stock[IMPORT[k]] = 40;
                    port.stock[EXPORT[k]] = if day % 13 < 6 { 0 } else { 58 };
                    let tick = day * crate::climate::DAY;
                    let rich = crate::climate::at(tick).index == RICH[k];
                    let storm = crate::climate::storm(seed, tick);
                    let closed = day % 9 < 2;
                    p.dawn(port, rich, storm, closed);
                    p.local_news(port, rich, storm, closed);
                    if let Some(r) = &p.petitions.current {
                        if r.choice.is_none() {
                            let (topic, posted) = (r.topic, r.posted);
                            if p.days == posted {
                                covered[topic] += 1
                            }
                            let a = usize::from(done[topic][0] > done[topic][1]);
                            if p.decide(topic, posted, a as u8) {
                                done[topic][a] += 1;
                            }
                        }
                    }
                    assert!(p.valid(), "day {day} {k} {p:?}");
                }
            }
        }
        println!(
            "PETITIONS {}",
            serde_json::json!({"offered":covered,"paid":done})
        );
        assert!(covered.iter().all(|&n| n > 0));
        assert!(done.iter().all(|x| x[0] > 0 && x[1] > 0));
    }
}
