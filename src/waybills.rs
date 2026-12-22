//! One optional parcel per lane travels with the next actual tender.
//! The original bid and tax escrow are independent of the packing deposit.
use super::*;
use crate::voyage::Cargo;
const N: usize = 25;
// Signal, material and quantity, local packing fee, effect, yield, timely goodwill.
const PLANS: [[u32; 7]; N] = [
    [0, 0, 2, 4, 0, 5, 2],
    [1, 1, 1, 3, 1, 3, 1],
    [2, 2, 1, 4, 4, 3, 2],
    [3, 3, 1, 5, 3, 3, 1],
    [4, 0, 1, 3, 5, 4, 1],
    [0, 2, 1, 3, 0, 4, 2],
    [1, 1, 2, 4, 1, 5, 1],
    [2, 0, 1, 3, 4, 2, 3],
    [3, 3, 1, 4, 3, 2, 2],
    [4, 2, 2, 5, 2, 5, 2],
    [0, 3, 1, 4, 0, 6, 1],
    [1, 0, 1, 3, 1, 4, 2],
    [2, 1, 1, 4, 4, 2, 2],
    [3, 2, 1, 4, 3, 3, 3],
    [4, 3, 1, 5, 5, 5, 1],
    [0, 1, 1, 4, 0, 5, 1],
    [1, 3, 1, 5, 1, 6, 2],
    [2, 2, 1, 3, 4, 3, 1],
    [3, 1, 2, 4, 3, 4, 2],
    [4, 0, 2, 4, 2, 4, 3],
    [0, 0, 1, 3, 0, 4, 1],
    [1, 2, 1, 4, 1, 4, 3],
    [2, 1, 1, 3, 4, 1, 4],
    [3, 0, 2, 4, 3, 3, 2],
    [4, 3, 1, 5, 2, 5, 2],
];
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Bill {
    item: usize,
    posted: u32,
    payment: Option<u8>, // material or gold
    sailed: Option<u32>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Receipt {
    bill: Bill,
    day: u32,
    gain: u32,
    treated: u32,
    fittings: u32,
    trust: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub(super) struct Board {
    revision: u32,
    offered: [u32; N],
    expired: [u32; N],
    booked: [[u32; 2]; N],
    refunded: [[u32; 2]; N],
    landed: [[u32; 2]; N],
    active: [Option<Bill>; 5],
    recent: Vec<Receipt>,
}
fn amount(w: &mut Cargo, n: u32) -> &mut u32 {
    match n {
        0 => &mut w.food,
        1 => &mut w.wood,
        2 => &mut w.herb,
        3 => &mut w.ore,
        _ => &mut w.gold,
    }
}
impl Board {
    pub(super) fn empty(&self) -> bool {
        self.revision == 0
    }
    fn pay(&mut self, i: usize, revision: u32, choice: u8, cash: &mut Cargo) -> bool {
        if i >= N || revision != self.revision || choice > 2 || self.revision >= 200_000_000 {
            return false;
        }
        let Some(b) = self.active[i / 5].as_mut() else {
            return false;
        };
        if b.item != i || b.sailed.is_some() {
            return false;
        }
        let cancel = choice == 2;
        let method = match (b.payment, cancel) {
            (Some(m), true) => m,
            (None, false) => choice,
            _ => return false,
        };
        let [_, good, qty, fee, ..] = PLANS[i];
        let (kind, cost) = if method == 0 { (good, qty) } else { (4, fee) };
        let funds = amount(cash, kind);
        if cancel {
            if *funds + cost >= 100_000_000 {
                return false;
            }
            *funds += cost;
            self.refunded[i][method as usize] += 1;
            b.payment = None;
        } else {
            if *funds < cost {
                return false;
            }
            *funds -= cost;
            self.booked[i][method as usize] += 1;
            b.payment = Some(method);
        }
        self.revision += 1;
        true
    }
    pub(super) fn load(&mut self, k: usize, day: u32, port: &mut Port) {
        let Some(b) = &mut self.active[k] else { return };
        let Some(method) = b.payment else { return };
        if b.sailed.is_some() {
            return;
        }
        if method == 1 {
            let fee = PLANS[b.item][3];
            if port.cash >= 1_000_000 - fee {
                return;
            }
            port.cash += fee;
        }
        b.sailed = Some(day);
        self.revision += 1;
    }
    pub(super) fn unload(&mut self, k: usize, day: u32, p: &mut Port) {
        if !self.active[k].as_ref().is_some_and(|b| b.sailed.is_some()) {
            return;
        }
        let b = self.active[k].take().unwrap();
        let [_, _, _, _, effect, qty, rep] = PLANS[b.item];
        let treated = if effect == 4 { p.treat(qty) } else { 0 };
        let output = match effect {
            4 => 2,
            5 => 1,
            n => n as usize,
        };
        let fittings = if effect == 5 {
            (qty / 2).min(999999u32.saturating_sub(p.stock[3]))
        } else {
            0
        };
        p.stock[3] += fittings;
        let gain = (qty - treated - fittings).min(999999u32.saturating_sub(p.stock[output]));
        p.stock[output] += gain;
        p.reprice();
        let before = p.trust;
        if day <= b.posted + 4 && gain + treated + fittings > 0 {
            p.goodwill(rep as i32)
        }
        self.landed[b.item][b.payment.unwrap() as usize] += 1;
        if self.recent.len() == 15 {
            self.recent.remove(0);
        }
        self.recent.push(Receipt {
            bill: b,
            day,
            gain,
            treated,
            fittings,
            trust: p.trust.abs_diff(before),
        });
        self.revision += 1;
    }
}
impl Society {
    pub(in crate::living::village) fn bill_plans(&self) -> [[u32; 7]; N] {
        PLANS
    }
    pub(super) fn book_bill(
        &mut self,
        i: usize,
        revision: u32,
        choice: u8,
        cash: &mut Cargo,
    ) -> bool {
        if !self.bills.pay(i, revision, choice, cash) {
            return false;
        }
        let lane = &mut self.bills.active[i / 5];
        if choice == 2 && lane.as_ref().is_some_and(|b| self.era.day >= b.posted + 4) {
            *lane = None;
            self.bills.expired[i] += 1;
            self.bills.revision += 1;
        }
        true
    }
    pub(super) fn post_bills(&mut self, seed: u32, ports: &[Port; 5], towns: &[Town; 5]) {
        let d = self.era.day;
        let b = &mut self.bills;
        for k in 0..5 {
            if let Some(x) = &b.active[k] {
                if x.payment.is_some() || d < x.posted + 4 {
                    continue;
                }
                b.expired[x.item] += 1;
                b.active[k] = None;
                b.revision += 1;
            }
            if d % 5 != (1 + k as u32) % 5 {
                continue;
            }
            let h = (k + 1) % 5;
            let p = &ports[h];
            let people = towns[h].residents;
            let need = [
                p.stock[0] < 22 + people / 2,
                p.stock[1] < 18
                    || self.offices[h].stalled > self.offices[h].processed
                    || (people >= 48 && d % 3 == 0),
                p.patients > 0 || p.stock[2] < 12 + people / 4,
                p.stock[3] < 12
                    || self.offices[h].imported > 0
                    || (self.offices[h].town && d % 4 == 0),
                people >= 12 && p.route,
            ];
            let Some(item) = (k * 5..k * 5 + 5)
                .filter(|&i| need[PLANS[i][0] as usize])
                .min_by_key(|&i| (b.offered[i], hash(seed ^ d.wrapping_mul(73) ^ i as u32)))
            else {
                continue;
            };
            b.offered[item] += 1;
            b.revision += 1;
            b.active[k] = Some(Bill {
                item,
                posted: d,
                payment: None,
                sailed: None,
            });
        }
    }

    pub(super) fn valid_bills(&self, schema: u32) -> bool {
        let b = &self.bills;
        let day = self.era.day;
        if day > 10_000_000 || b.recent.len() > 15 || (schema < 40 && !b.empty()) {
            return false;
        }
        let mut revision = 0u64;
        let mut count = 0u64;
        let mut seen = [[0u32; 2]; N];
        let dated = |x: &Bill| {
            x.item < N
                && x.posted > 0
                && x.posted <= day
                && x.posted % 5 == (1 + x.item as u32 / 5) % 5
                && x.payment.map_or(true, |a| a < 2)
                && x.sailed
                    .map_or(true, |d| x.payment.is_some() && d > x.posted && d <= day)
        };
        let mut last_posted = [0u32; 5];
        for r in &b.recent {
            let x = &r.bill;
            if !dated(x) || !x.sailed.is_some_and(|d| d <= r.day) || r.day > day {
                return false;
            }
            let prior = &mut last_posted[x.item / 5];
            if *prior >= x.posted {
                return false;
            }
            *prior = x.posted;
            let [_, _, _, _, effect, qty, rep] = PLANS[x.item];
            if r.gain > qty
                || r.treated > qty
                || r.fittings > qty / 2
                || r.gain + r.treated + r.fittings > qty
                || (effect != 4 && r.treated != 0)
                || (effect != 5 && r.fittings != 0)
                || r.trust > rep
                || (r.trust > 0 && (r.day > x.posted + 4 || r.gain + r.treated + r.fittings == 0))
            {
                return false;
            }
            seen[x.item][x.payment.unwrap() as usize] += 1;
        }
        if b.recent.windows(2).any(|w| w[0].day > w[1].day) {
            return false;
        }
        for k in 0..5 {
            let lane = b.active[k].as_ref();
            if let Some(x) = lane {
                if !dated(x)
                    || x.item / 5 != k
                    || x.posted <= last_posted[k]
                    || (x.payment.is_none() && day >= x.posted + 4)
                {
                    return false;
                }
                if x.sailed.is_some() {
                    if !self.fleet.iter().any(|f| f.from == k) {
                        return false;
                    }
                    revision += 1;
                }
            }
            let mut posted = 0u64;
            let mut received = 0u64;
            for i in k * 5..k * 5 + 5 {
                let here = lane.filter(|x| x.item == i);
                let mut total = u64::from(b.expired[i]) + u64::from(here.is_some());
                revision += u64::from(b.offered[i]) + u64::from(b.expired[i]);
                posted += u64::from(b.offered[i]);
                for m in 0..2 {
                    let landed = u64::from(b.landed[i][m]);
                    let pay = u64::from(b.booked[i][m]);
                    let refund = u64::from(b.refunded[i][m]);
                    if pay
                        != refund
                            + landed
                            + u64::from(here.is_some_and(|x| x.payment == Some(m as u8)))
                        || seen[i][m] > b.landed[i][m]
                    {
                        return false;
                    }
                    total += landed;
                    received += landed;
                    revision += pay + refund + 2 * landed;
                }
                if total != u64::from(b.offered[i]) {
                    return false;
                }
            }
            if posted > u64::from((day + 4 - k as u32) / 5)
                || received > u64::from(self.offices[(k + 1) % 5].received)
            {
                return false;
            }
            count += received;
        }
        revision <= 250_000_000
            && revision == u64::from(b.revision)
            && b.recent.len() as u64 == count.min(15)
    }
}
