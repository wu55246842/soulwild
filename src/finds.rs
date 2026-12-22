//! A familiar landmark can yield a special cargo on a later survey.
//! One space on the skiff. Cargo becomes spendable only after landing.
use super::*;
use crate::voyage::{Cargo, Port};
const TYPES: usize = 21;
// Required approach (0 light, 1 deep, 2 either), price index (5 stamina),
// price, ship good and yield, port good and yield, goodwill.
const RULES: [[u8; 8]; 21] = [
    [0, 2, 1, 2, 2, 2, 5, 2],
    [0, 5, 3, 3, 1, 3, 3, 3],
    [2, 4, 3, 1, 2, 1, 2, 4],
    [1, 1, 1, 2, 2, 2, 4, 1],
    [0, 5, 2, 0, 2, 0, 5, 2],
    [2, 0, 1, 0, 3, 0, 6, 1],
    [2, 3, 1, 2, 2, 2, 4, 2],
    [1, 5, 2, 1, 3, 1, 6, 1],
    [0, 2, 1, 0, 3, 0, 5, 3],
    [0, 1, 1, 0, 3, 0, 6, 2],
    [0, 5, 3, 1, 2, 1, 4, 3],
    [1, 3, 1, 1, 2, 1, 5, 1],
    [1, 5, 2, 3, 1, 3, 3, 2],
    [2, 1, 1, 1, 3, 1, 6, 2],
    [1, 4, 2, 3, 2, 3, 4, 3],
    [2, 2, 1, 2, 3, 2, 6, 1],
    [0, 5, 2, 2, 1, 2, 3, 2],
    [1, 0, 1, 2, 2, 2, 4, 3],
    [2, 0, 1, 1, 2, 1, 4, 4],
    [0, 3, 1, 1, 3, 1, 6, 3],
    [1, 5, 3, 3, 2, 3, 4, 2],
];
pub(super) fn terms(k: usize) -> [[u8; 8]; 3] {
    std::array::from_fn(|i| RULES[3 * k + i])
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub(super) struct Locker {
    pub(super) landed: [u32; TYPES],
    crew: [u32; TYPES],
    gifts: [u32; TYPES],
}
impl Locker {
    pub(super) fn empty(&self) -> bool {
        self.landed == [0; TYPES] && self.crew == [0; TYPES] && self.gifts == [0; TYPES]
    }
    fn stock(&self, i: usize) -> u32 {
        self.landed[i] - self.crew[i] - self.gifts[i]
    }
    pub(super) fn valid(&self, c: &Chart, schema: u32) -> bool {
        if schema < 39 && (!self.empty() || c.trip.as_ref().is_some_and(|r| r.find.is_some())) {
            return false;
        }
        for k in 0..COUNT {
            let mut total = 0u64;
            for n in 0..3 {
                let i = k * 3 + n;
                let used = u64::from(self.crew[i]) + u64::from(self.gifts[i]);
                let count = u64::from(self.landed[i]);
                if used > count || count - used > 3 || (count > 0 && c.known[k] & (1 << n) == 0) {
                    return false;
                }
                total += count;
            }
            if total > u64::from(c.visits[k].saturating_sub(1))
                || total + u64::from(c.known[k].count_ones()) > u64::from(c.gathered[k])
            {
                return false;
            }
        }
        true
    }
    pub(super) fn distribute(
        &mut self,
        i: usize,
        gift: bool,
        w: &mut Cargo,
        ports: &mut [Port; 5],
    ) -> bool {
        if i >= TYPES || self.stock(i) == 0 {
            return false;
        }
        let [_, _, _, ship, a, port, b, rep] = RULES[i];
        if gift {
            let p = &mut ports[usize::from(HOME[i / 3] - 1)];
            let v = &mut p.stock[port as usize];
            if *v + u32::from(b) > 60 {
                return false;
            }
            *v += u32::from(b);
            p.goodwill(i32::from(rep));
            p.reprice();
            self.gifts[i] += 1;
        } else {
            let v = good(w, ship);
            if *v + u32::from(a) >= 100_000_000 {
                return false;
            }
            *v += u32::from(a);
            self.crew[i] += 1;
        }
        true
    }
}
fn good(w: &mut Cargo, id: u8) -> &mut u32 {
    match id {
        0 => &mut w.food,
        1 => &mut w.wood,
        2 => &mut w.herb,
        3 => &mut w.ore,
        4 => &mut w.gold,
        _ => unreachable!(),
    }
}
impl Trip {
    pub(super) fn spent_energy(&self) -> u32 {
        self.find
            .and_then(|i| RULES.get(i))
            .filter(|r| r[1] == 5)
            .map_or(0, |r| u32::from(r[2]))
    }
    fn qualifies(&self, i: usize, known: u8, locker: &Locker) -> bool {
        let n = i % 3;
        i < TYPES
            && self.island == i / 3
            && known & (1 << n) != 0
            && locker.stock(i) < 3
            && self.events[n].is_some_and(|v| RULES[i][0] == 2 || RULES[i][0] == u8::from(v != 0))
    }
    pub(super) fn valid_find(&self, known: u8, locker: &Locker) -> bool {
        self.find.map_or(true, |i| {
            self.phase != Phase::Outbound && self.qualifies(i, known, locker)
        })
    }
    pub(super) fn recover(
        &mut self,
        i: usize,
        known: u8,
        locker: &Locker,
        cargo: &mut Cargo,
    ) -> bool {
        if self.phase != Phase::Ashore
            || self.find.is_some()
            || !self.qualifies(i, known, locker)
            || self.trail.last() != Some(&SITES[i % 3])
        {
            return false;
        }
        let cost = RULES[i];
        let v = if cost[1] == 5 {
            &mut self.energy
        } else {
            good(cargo, cost[1])
        };
        if *v < u32::from(cost[2]) {
            return false;
        }
        *v -= u32::from(cost[2]);
        self.find = Some(i);
        true
    }
}
