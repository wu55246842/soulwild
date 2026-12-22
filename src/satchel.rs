//! One prepared consumable may trigger in each battle. The same shards
//! also pay for permanent trophies. An unused charge stays in the satchel.
use super::*;
const N: usize = 30;
const HISTORY: usize = 12;
const PRICE: [u32; 6] = [1, 1, 2, 2, 3, 3];

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub(super) struct Satchel {
    made: [u32; N],
    used: [u32; N],
    armed: Option<usize>,
    revision: u32,
    log: Vec<Dose>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Dose {
    day: u32,
    k: usize,
    boss: bool,
    round: u32,
    item: usize,
    // Actual extra damage, HP healed, energy restored, damage blocked across the party.
    result: [u32; 4],
}
impl Dose {
    fn possible(&self) -> bool {
        // Maxima per recipe in the same order as the combat report.
        const MAX: [[u32; 4]; N] = [
            [10, 0, 0, 0],
            [14, 0, 0, 0],
            [6, 0, 0, 18],
            [0, 14, 0, 12],
            [16, 0, 0, 15],
            [24, 0, 0, 0],
            [0, 0, 30, 24],
            [0, 0, 66, 0],
            [9, 0, 0, 21],
            [7, 0, 51, 0],
            [14, 0, 0, 36],
            [10, 30, 75, 0],
            [0, 0, 24, 12],
            [0, 8, 0, 24],
            [0, 18, 0, 24],
            [8, 0, 0, 15],
            [20, 0, 36, 0],
            [18, 27, 0, 0],
            [0, 22, 0, 0],
            [0, 30, 0, 0],
            [0, 0, 45, 18],
            [0, 36, 0, 12],
            [12, 54, 0, 0],
            [0, 60, 0, 9],
            [8, 0, 12, 0],
            [0, 21, 0, 15],
            [10, 0, 24, 9],
            [13, 0, 0, 15],
            [11, 0, 0, 30],
            [12, 24, 0, 12],
        ];
        if self
            .result
            .iter()
            .zip(MAX[self.item])
            .any(|(&amount, cap)| amount > cap)
        {
            return false;
        }
        let r = self.round;
        match self.item {
            0 | 2 => r == 1,
            1 | 14 => self.boss && (self.k == 2 || self.k == 0 && r % 3 == 1),
            3 | 9 | 25 => r == 2,
            4 => self.boss && self.k == 0 && r % 3 == 1,
            5 | 17 => self.boss,
            8 => r == 3,
            10 => self.boss && self.k == 1 && r % 3 == 0,
            11 | 27 => self.boss && r >= 4,
            12 => !self.boss && r == 1,
            15 | 26 => self.boss && r == 1,
            16 => self.boss && self.k == 2 && r == 2,
            20 => r >= 2,
            22 => self.boss && self.k == 3 && r == 2,
            28 => self.boss && self.k == 4,
            29 => r >= 3,
            _ => true,
        }
    }
}
impl Satchel {
    pub(super) fn empty(&self) -> bool {
        self.revision == 0
    }
    pub(super) fn spent(&self, k: usize) -> u64 {
        (0..6)
            .map(|n| u64::from(PRICE[n]) * u64::from(self.made[k * 6 + n]))
            .sum()
    }
    pub(super) fn valid(&self, q: &Quest, day: u32, schema: u32) -> bool {
        if self.revision > 100_000_000
            || schema < 35 && !self.empty()
            || self.made.iter().map(|&x| u64::from(x)).sum::<u64>() > u64::from(self.revision)
            || (self.revision != 0 && self.made == [0; N])
            || self
                .made
                .iter()
                .zip(self.used)
                .any(|(&m, u)| m < u || m - u > 3)
            || self
                .armed
                .is_some_and(|n| n >= N || self.made[n] == self.used[n])
        {
            return false;
        }
        let total = self.used.iter().sum::<u32>();
        let mut used = self.used;
        let mut prev = 0;
        for r in &self.log {
            if r.day <= prev
                || r.day > day
                || r.k >= 5
                || !(1..=12).contains(&r.round)
                || r.item >= N
                || used[r.item] == 0
                || r.result == [0; 4]
                || !r.possible()
            {
                return false;
            }
            prev = r.day;
            used[r.item] -= 1;
        }
        if self.log.len() != (total as usize).min(HISTORY) {
            return false;
        }
        if let Some(team) = &q.party {
            if let Some(n) = team.spent {
                let Some(r) = self.log.last() else {
                    return false;
                };
                if r.item != n
                    || r.k != team.k
                    || r.boss != team.boss
                    || r.round > team.round
                    || r.day + 3 < day
                    || self.armed.is_some()
                {
                    return false;
                }
            }
        }
        true
    }
}
impl Quest {
    pub(in crate::living::village::society) fn prepare_item(
        &mut self,
        n: usize,
        revision: u32,
        craft: bool,
    ) -> bool {
        if self.party.is_some()
            || n >= N
            || self.satchel.revision != revision
            || revision >= 100_000_000
        {
            return false;
        }
        if craft && self.shard_count(n / 6) < PRICE[n % 6] {
            return false;
        }
        let bag = &mut self.satchel;
        let left = bag.made[n] - bag.used[n];
        if craft {
            if left >= 3 {
                return false;
            }
            bag.made[n] += 1;
        } else if left == 0 {
            return false;
        }
        bag.armed = if !craft && bag.armed == Some(n) {
            None
        } else {
            Some(n)
        };
        bag.revision += 1;
        true
    }
    pub(super) fn pack_prices(&self) -> [u32; 6] {
        PRICE
    }
}

// Damage, all-party pre-hit guard, lowest HP, all-party HP, all-party energy.
// Utility support is applied at the start of the round. The attack preview
// already includes the existing academy and equipment. Do not spend on a
// target that will fall without this dose.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Aid(pub u32, pub i32, pub i32, pub i32, pub i32);
fn trigger(
    n: usize,
    t: &Team,
    heroes: &[Adventurer],
    stance: usize,
    intel: u32,
    storm: bool,
    shield: u32,
    left: u32,
) -> Aid {
    if left == 0 {
        return Aid::default();
    }
    let turn = t.round;
    let hp = t.members.map(|i| heroes[i].agent.hp);
    let energy = t.members.map(|i| heroes[i].agent.energy);
    let weak = *hp.iter().min().unwrap();
    let injured = hp.iter().filter(|&&n| n < 70).count();
    let tired = *energy.iter().min().unwrap();
    let half = t.hp * 2 <= t.max_hp;
    match n {
        0 if turn == 1 => Aid(10, 0, 0, 0, 0),
        1 if shield > 0 => Aid(shield.min(10) + 4, 0, 0, 0, 0),
        2 if stance == 1 && turn == 1 => Aid(6, 6, 0, 0, 0),
        3 if turn == 2 && injured > 0 => Aid(0, 4, 14, 0, 0),
        4 if t.boss && t.k == 0 && turn % 3 == 1 => Aid(16, 5, 0, 0, 0),
        5 if t.boss && left <= 24 => Aid(24, 0, 0, 0, 0),
        6 if storm => Aid(0, 8, 0, 0, 10),
        7 if tired <= 24 => Aid(0, 0, 0, 0, 22),
        8 if turn == 3 => Aid(9, 7, 0, 0, 0),
        9 if stance == 2 && turn == 2 => Aid(7, 0, 0, 0, 17),
        10 if t.boss && t.k == 1 && turn % 3 == 0 => Aid(14, 12, 0, 0, 0),
        11 if t.boss && turn >= 4 && tired <= 30 => Aid(10, 0, 0, 10, 25),
        12 if !t.boss && turn == 1 => Aid(0, 4, 0, 0, 8),
        13 if stance == 2 && weak <= 60 => Aid(0, 8, 8, 0, 0),
        14 if shield > 0 && stance != 2 => Aid(0, 8, 0, 6, 0),
        15 if t.boss && turn == 1 && intel == 0 => Aid(8, 5, 0, 0, 0),
        16 if t.boss && t.k == 2 && turn == 2 => Aid(20, 0, 0, 0, 12),
        17 if t.boss && intel >= 2 => Aid(6 * intel, 0, 0, 9, 0),
        18 if weak <= 60 => Aid(0, 0, 22, 0, 0),
        19 if injured >= 2 => Aid(0, 0, 0, 10, 0),
        20 if t.rescued => Aid(0, 6, 0, 0, 15),
        21 if weak <= 35 => Aid(0, 4, 36, 0, 0),
        22 if t.boss && t.k == 3 && turn == 2 => Aid(12, 0, 0, 18, 0),
        23 if injured == 3 => Aid(0, 3, 0, 20, 0),
        24 if half => Aid(8, 0, 0, 0, 4),
        25 if stance == 0 && turn == 2 => Aid(0, 5, 0, 7, 0),
        26 if t.boss && turn == 1 && intel > 0 => Aid(4 + 2 * intel, 3, 0, 0, 8),
        27 if t.boss && turn >= 4 => Aid(13, 5, 0, 0, 0),
        28 if t.boss && t.k == 4 && half => Aid(11, 10, 0, 0, 0),
        29 if turn >= 3 && weak <= 45 => Aid(12, 4, 24, 0, 0),
        _ => Aid::default(),
    }
}
impl Satchel {
    pub(super) fn resolve(
        &mut self,
        t: &mut Team,
        heroes: &mut [Adventurer],
        day: u32,
        stance: usize,
        intel: u32,
        storm: bool,
        shield: u32,
        damage: u32,
    ) -> (u32, i32, Option<Dose>) {
        let Some(n) = self.armed else {
            return (0, 0, None);
        };
        // A legacy map change could put two teams on the same calendar day.
        // Leave the next dose armed instead of writing a duplicate-day receipt.
        if t.spent.is_some() || self.log.last().is_some_and(|r| r.day >= day) {
            return (0, 0, None);
        }
        let remaining = t.hp.saturating_sub(damage);
        let Aid(hit, guard, heal, all, energy) =
            trigger(n, t, heroes, stance, intel, storm, shield, remaining);
        if hit + ((guard + heal + all + energy) as u32) == 0 {
            return (0, 0, None);
        }
        let patient = *t
            .members
            .iter()
            .min_by_key(|&&i| heroes[i].agent.hp)
            .unwrap();
        let mut result = [hit.min(remaining), 0, 0, 0];
        for i in t.members {
            let a = &mut heroes[i].agent;
            let life = (100 - a.hp)
                .min(all + if patient == i { heal } else { 0 })
                .max(0);
            let rest = (100 - a.energy).min(energy).max(0);
            a.hp += life;
            a.energy += rest;
            result[1] += life as u32;
            result[2] += rest as u32;
        }
        // Guard only counts actual damage prevented above the combat floor.
        if result == [0; 4] && guard == 0 {
            return (0, 0, None);
        }
        (
            result[0],
            guard,
            Some(Dose {
                day,
                k: t.k,
                boss: t.boss,
                round: t.round,
                item: n,
                result,
            }),
        )
    }
    pub(super) fn finish(&mut self, t: &mut Team, dose: Option<Dose>, prevented: u32) {
        let Some(mut r) = dose else { return };
        r.result[3] = prevented;
        if r.result == [0; 4] {
            return;
        }
        self.used[r.item] += 1;
        self.armed = None;
        t.spent = Some(r.item);
        if self.log.len() == HISTORY {
            self.log.remove(0);
        }
        self.log.push(r);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::world;
    use super::*;
    fn party() -> Team {
        Team {
            members: [0, 1, 2],
            k: 0,
            boss: true,
            started: 1,
            next: 1,
            hp: 120,
            max_hp: 180,
            round: 1,
            last_hit: 0,
            rescued: false,
            spent: None,
        }
    }
    #[test]
    fn every_item_has_a_different_trigger_and_real_result() {
        let mut g = world(741);
        let mut v = g.voyage.take().unwrap();
        let s = v
            .living
            .as_mut()
            .unwrap()
            .villages
            .as_mut()
            .unwrap()
            .society
            .as_mut()
            .unwrap();
        s.recruit(&g);
        let mut q = Quest::default();
        let mut signatures = std::collections::HashSet::new();
        q.cleared = [12; 5];
        for n in 0..N {
            let stock = q.shard_count(n / 6);
            let rev = q.satchel.revision;
            assert!(q.prepare_item(n, rev, true));
            assert_eq!(q.shard_count(n / 6) + PRICE[n % 6], stock);
            assert!(!q.prepare_item(n, rev, false));
            assert!(q.prepare_item(n, rev + 1, false));
            assert_eq!(q.satchel.armed, None);
            assert!(q.prepare_item(n, rev + 2, false));
            let mut sig = Vec::new();
            let mut applied = false;
            for seed in 0..768u32 {
                let x = hash(seed);
                let mut t = party();
                t.k = (x as usize / 8) % 5;
                t.boss = x & 1 != 0;
                t.round = x / 64 % 6 + 1;
                t.rescued = t.round >= 2 && x & 2 != 0;
                if t.round > 1 && x & 4 != 0 {
                    t.hp = 65;
                }
                let shield = if t.boss && t.k == 0 && t.round % 3 == 1 {
                    10
                } else if t.boss && t.k == 2 {
                    5
                } else {
                    0
                };
                let intel = if t.boss { x / 4096 % 4 } else { 0 };
                let stance = (x as usize / 512) % 3;
                let storm = x & 1024 != 0;
                for i in 0..3 {
                    let h = &mut s.heroes[i].agent;
                    h.hp = if (x >> (i + 17)) & 1 != 0 {
                        if t.round > 1 {
                            32
                        } else {
                            57
                        }
                    } else {
                        87
                    };
                    h.energy = if x & 8192 != 0 { 16 } else { 74 };
                }
                let damage = if t.hp == 65 && x & 16384 != 0 { 50 } else { 32 };
                let aid = trigger(
                    n,
                    &t,
                    &s.heroes,
                    stance,
                    intel,
                    storm,
                    shield,
                    t.hp - damage,
                );
                sig.push(aid);
                if applied || aid == Aid::default() {
                    continue;
                }
                let b = &mut q.satchel;
                let mut another = t.clone();
                let mut unhurt = s.heroes.clone();
                let (extra, guard, result) = b.resolve(
                    &mut t,
                    &mut s.heroes,
                    1 + n as u32,
                    stance,
                    intel,
                    storm,
                    shield,
                    damage,
                );
                assert!(extra <= 24);
                b.finish(&mut t, result, guard as u32 * 3);
                if t.spent == Some(n) {
                    assert!(b.armed.is_none() && b.used[n] == 1);
                    let mut queued = b.clone();
                    queued.made[n] += 1;
                    queued.armed = Some(n);
                    queued.revision += 1;
                    let before = json!(queued);
                    let same = queued.resolve(
                        &mut another, &mut unhurt, 1 + n as u32, stance, intel, storm, shield, damage
                    );
                    assert!(same.2.is_none() && same.0 == 0 && same.1 == 0);
                    assert_eq!(before, json!(queued));
                    assert!(queued.resolve(
                        &mut another, &mut unhurt, 2 + n as u32, stance, intel, storm, shield, damage
                    ).2.is_some());
                    assert!(b
                        .resolve(
                            &mut t,
                            &mut s.heroes,
                            1 + n as u32,
                            stance,
                            intel,
                            storm,
                            shield,
                            damage
                        )
                        .2
                        .is_none());
                    q.party = Some(t);
                    assert!(q.satchel.valid(&q, n as u32 + 1, 35));
                    assert!(!q.satchel.valid(&q, n as u32 + 1, 34));
                    assert!(!q.prepare_item(n, q.satchel.revision, true));
                    q.party = None;
                    applied = true;
                }
            }
            assert!(applied && sig.contains(&Aid::default()), "unreachable {n}");
            assert!(signatures.insert(sig), "duplicate {n}");
        }
        assert_eq!(q.armory_info()["stock"], json!([0, 0, 0, 0, 0]));
        assert!(!q.prepare_item(0, q.satchel.revision, true));
        assert!(!q.equip(0, 0, 0, true));
        q.cleared[3] -= 1;
        assert!(!q.armory.valid(&q, 3, 35));
    }
    #[test]
    fn capacity_and_unused_guard() {
        let mut q = Quest::default();
        q.cleared[0] = 6;
        for r in 0..3 {
            assert!(q.prepare_item(0, r, true))
        }
        assert!(!q.prepare_item(0, 3, true));
        assert!(!q.prepare_item(1, 3, false));
        assert!(q.prepare_item(0, 3, false));
        assert!(q.prepare_item(0, 4, false));
        assert!(q
            .satchel
            .resolve(&mut party(), &mut [], 8, 0, 0, false, 0, 120)
            .2
            .is_none());
        let mut t = party();
        q.satchel.finish(
            &mut t,
            Some(Dose {
                day: 9,
                k: 0,
                item: 0,
                round: 1,
                boss: true,
                result: [0; 4],
            }),
            0,
        );
        assert_eq!(q.satchel.armed, Some(0));
        assert_eq!(q.satchel.used, [0; N]);
        assert_eq!(t.spent, None);
    }
}
