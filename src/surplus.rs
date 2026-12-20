//! Income from recurring work in the epilogue. Never draw down an existing balance.
//! Positions in amounts: shared gold, food, herbs, three individual gold incomes.
use crate::{
    sim::{Agent, Game},
    voyage::Voyage,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[cfg(test)]
#[path = "../tests/internal/surplus.rs"]
mod tests;

const TARGET: [u32; 6] = [480, 120, 60, 480, 480, 480];
const FEE: u64 = 24;
type Amounts = [u64; 6];

#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Service {
    pub tick: u64,
    pub port: usize,
    pub amount: Amounts,
    pub treated: u32,
    pub stocked: u32,
    pub pilot: bool,
    pub trust: u32,
}
#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Surplus {
    pub focus: Option<usize>,
    pub revision: u32,
    pub pending: Amounts,
    pub settled: Amounts,
    pub days: u64,
    pub visits: [u64; 5],
    pub recent: Vec<Service>,
}

fn gold(a: &Amounts) -> u64 {
    a[0] + a[3] + a[4] + a[5]
}
fn empty(a: &Amounts) -> bool {
    *a == [0; 6]
}
impl Surplus {
    pub fn valid(&self, v: &Voyage, g: &Game) -> bool {
        let Some(last) = v.history.last() else {
            return false;
        };
        if g.schema < 15
            || !v.has_services()
            || self.focus.is_some_and(|k| k >= 5)
            || self.revision > 10_000_000
            || (self.revision == 0 && self.focus.is_some())
            || self.days > (g.tick / 360).saturating_sub(last.tick / 360)
            || self.visits.iter().any(|&n| n > self.days)
            || self.visits.iter().map(|&n| u128::from(n)).sum::<u128>() != u128::from(self.days)
            || self.recent.len() != self.days.min(7) as usize
            || self.pending.iter().any(|&n| n > 2_000_000)
            || self.pending[1] != 0
            || self.pending[2] != 0
            || (g.tick % 360 == 0 && !empty(&self.pending))
            || self.settled.iter().any(|&n| n > 1_000_000_000_000_000)
        {
            return false;
        }
        let mut sum = [0u64; 6];
        let mut visits = [0u64; 5];
        let mut tick = last.tick;
        for r in &self.recent {
            if r.tick <= tick
                || r.tick > g.tick
                || r.tick % 360 != 0
                || r.port >= 5
                || empty(&r.amount)
                || r.amount.iter().any(|&n| n > 2_000_000)
                || r.amount[1] > 12
                || r.amount[2] > 7
                || r.stocked as u64 > r.amount[1]
                || r.treated as u64 > r.amount[2]
                || r.pilot != (gold(&r.amount) >= FEE)
                || r.trust > 1
            {
                return false;
            }
            tick = r.tick;
            visits[r.port] += 1;
            for (total, x) in sum.iter_mut().zip(r.amount) {
                *total += x
            }
        }
        if self.days <= 7 {
            return visits == self.visits && sum == self.settled;
        }
        visits.iter().zip(self.visits).all(|(&x, y)| x <= y)
            && sum.iter().zip(self.settled).all(|(&x, y)| x <= y)
    }
}

impl Voyage {
    fn has_services(&self) -> bool {
        self.event == 25 && self.guild.is_some()
    }
    // Count only the gain over this action's starting balance. Overflow has no claim on earlier assets.
    fn route_income(&mut self, k: usize, balance: &mut u32, prior: u32) -> u32 {
        let n = balance.saturating_sub(prior.max(TARGET[k]));
        if n > 0 {
            *balance -= n;
            self.surplus.get_or_insert_with(Default::default).pending[k] += u64::from(n);
        }
        n
    }
    pub fn route_wages(&mut self, i: usize, a: &mut Agent, prior: u32, shared: u32) {
        if !self.has_services() {
            return;
        }
        let mut money = self.ledger.gold;
        let dues = self.route_income(0, &mut money, shared);
        self.ledger.gold = money;
        let own = self.route_income(i + 3, &mut a.bag.gold, prior);
        if own + dues != 0 {
            let personal = a.bag.gold.saturating_sub(prior);
            let public = money.saturating_sub(shared);
            // Keep the original action record, including gross pay. Show both destinations.
            let details = format!(
                " · 实存 {personal} 金 · 公仓实存 {public} 金 · 港务 {}",
                own + dues
            );
            a.reason.push_str(&details);
            if let Some(entry) = a.log.first_mut() {
                entry.text.push_str(&details)
            }
        }
    }
    pub fn fund_services(&mut self, g: &Game, food: u32, herbs: u32) {
        if !self.has_services()
            || g.tick % 360 != 0
            || self.history.last().map_or(true, |r| r.tick >= g.tick)
        {
            return;
        }
        if self
            .surplus
            .as_ref()
            .and_then(|s| s.recent.last())
            .is_some_and(|r| r.tick >= g.tick)
        {
            return;
        }
        let mut f = self.ledger.food;
        let mut h = self.ledger.herb;
        self.route_income(1, &mut f, food);
        self.route_income(2, &mut h, herbs);
        self.ledger.food = f;
        self.ledger.herb = h;
        let Some(s) = self.surplus.as_ref() else {
            return;
        };
        if empty(&s.pending) {
            return;
        }
        let port = self.service_port(s);
        let s = self.surplus.as_mut().unwrap();
        let amount = std::mem::take(&mut s.pending);
        let p = &mut self.ports[port];
        let stocked = (amount[1] as u32).min(40u32.saturating_sub(p.stock[0]));
        p.stock[0] += stocked;
        if stocked > 0 {
            p.reprice()
        }
        let treated = p.treat(amount[2] as u32);
        // Rations left over go to the canteen. Unused herbs supply the first aid station.
        // They never enter trade stock. The receipt is the accounting record.
        let before = p.trust;
        p.goodwill(1);
        let trust = (p.trust - before) as u32;
        let pilot = gold(&amount) >= FEE;
        for (total, x) in s.settled.iter_mut().zip(amount) {
            *total += x
        }
        s.days += 1;
        s.visits[port] += 1;
        if s.recent.len() == 7 {
            s.recent.remove(0);
        }
        s.recent.push(Service {
            tick: g.tick,
            port,
            amount,
            stocked,
            treated,
            pilot,
            trust,
        });
    }
    fn service_port(&self, s: &Surplus) -> usize {
        s.focus.unwrap_or_else(|| {
            let first = s.recent.last().map_or(0, |r| (r.port + 1) % 5);
            (0..5)
                .map(|i| (i + first) % 5)
                .min_by_key(|&i| {
                    let p = &self.ports[i];
                    // Triage by the number of people helped, then the amount of useful food.
                    (
                        std::cmp::Reverse(s.pending[2].min(p.patients.into())),
                        std::cmp::Reverse(
                            s.pending[1].min(40u32.saturating_sub(p.stock[0]).into()),
                        ),
                        s.visits[i],
                    )
                })
                .unwrap()
        })
    }
    pub fn pilot(&self, k: usize, t: u64) -> bool {
        self.surplus
            .as_ref()
            .and_then(|s| s.recent.last())
            .is_some_and(|r| r.port == k && r.pilot && t > r.tick && t - r.tick <= 360)
    }
    pub fn service_info(&self, g: &Game) -> Option<Value> {
        if !self.has_services() {
            return None;
        }
        let blank = Surplus::default();
        let s = self.surplus.as_ref().unwrap_or(&blank);
        Some(json!({"target":TARGET,"fee":FEE,
            "pilot":(0..5).find(|&k|self.pilot(k,g.tick+1)), "revision":s.revision}))
    }
    pub fn prefer_service(&mut self, g: &Game, revision: u32, choice: usize) -> bool {
        if !self.has_services() || g.speed != 0 || choice > 5 || revision >= 10_000_000 {
            return false;
        }
        let focus = (choice < 5).then_some(choice);
        let current = self.surplus.as_ref();
        if revision != current.map_or(0, |s| s.revision) || focus == current.and_then(|s| s.focus) {
            return false;
        }
        let s = self.surplus.get_or_insert_with(Default::default);
        s.focus = focus;
        s.revision += 1;
        true
    }
}
