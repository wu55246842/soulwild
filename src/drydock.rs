//! A voluntary post-story hull survey. Deposits remain company assets.
//! Rents go into the existing mutual fund. Ships at sea can still deliver.
use super::*;
use crate::voyage::Cargo;

const WINDOW: u32 = 8;
const DAYS: u32 = WINDOW * 3;
const FREE: u32 = 14;
const CLOSED: [u32; 3] = [7, 4, 2];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct Season {
    revision: u32,
    start: u32,
    first: usize,
    plans: [u8; 3],
    before: [u32; 3],
    after: [Option<u32>; 3],
    pub(super) held: [u32; 3],
    pub(super) blocked: Option<usize>,
    surveyed: [bool; 3],
    passed: [bool; 3],
    deposits: [u32; 3],
    rounds: u32,
    clean: u32,
}
impl Season {
    fn offset(&self, i: usize) -> u32 {
        ((i + 3 - self.first) % 3) as u32 * WINDOW
    }
    fn closed(&self, elapsed: u32, i: usize) -> bool {
        let age = elapsed.saturating_sub(self.offset(i));
        age > 0 && age <= CLOSED[self.plans[i] as usize]
    }
}

impl Society {
    pub(super) fn dock_order(
        &mut self,
        revision: u32,
        plan: u8,
        i: usize,
        cash: &mut Cargo,
    ) -> bool {
        if i >= 3 || plan > 2 {
            return false;
        }
        let day = self.era.day;
        let m = &mut self.mutual;
        if revision != m.dock.as_ref().map_or(0, |d| d.revision) {
            return false;
        }
        if plan == 0 {
            if m.dock.as_ref().is_some_and(|d| day < d.start + DAYS + 6)
                || (0..3).any(|j| !m.bidding(j))
            {
                return false;
            }
            let (rounds, clean) = m.dock.as_ref().map_or((1, 0), |d| (d.rounds + 1, d.clean));
            m.dock = Some(Season {
                revision: revision + 1,
                start: day,
                first: i,
                plans: [0; 3],
                after: [None; 3],
                before: std::array::from_fn(|j| m.accounts[j].defaults),
                held: [0; 3],
                blocked: None,
                surveyed: [false; 3],
                passed: [false; 3],
                deposits: [0; 3],
                rounds,
                clean,
            });
            return true;
        }
        let Some(d) = &mut m.dock else { return false };
        if day > d.start + d.offset(i) || d.plans[i] != 0 || (plan == 2 && d.plans.contains(&2)) {
            return false;
        }
        let cost = if plan == 1 {
            Cargo {
                wood: 3,
                ore: 2,
                ..Default::default()
            }
        } else {
            Cargo {
                gold: 24,
                ..Default::default()
            }
        };
        if !cash.enough(&cost) {
            return false;
        }
        cash.pay(&cost);
        d.plans[i] = plan;
        d.revision += 1;
        true
    }

    pub(super) fn dock_dawn(&mut self) {
        let Some(d) = &mut self.mutual.dock else {
            return;
        };
        let elapsed = self.era.day - d.start;
        if elapsed == 0 || elapsed > DAYS {
            return;
        }
        let i = (d.first + ((elapsed - 1) / WINDOW) as usize) % 3;
        let age = elapsed - d.offset(i);
        let b = &mut self.companies[i];
        if age == 1 {
            let hold = b.funds.saturating_sub(FREE);
            d.deposits[i] = hold;
            d.held[i] = hold;
            b.funds -= hold;
        }
        d.blocked = d.closed(elapsed, i).then_some(i);
        if d.blocked.is_none() {
            b.funds += std::mem::take(&mut d.held[i]);
        }
    }
    pub(super) fn survey_report(&mut self, ports: &mut [Port; 5], cash: &mut Cargo) {
        let Some(d) = &mut self.mutual.dock else {
            return;
        };
        let elapsed = self.era.day - d.start;
        if elapsed > 0 && elapsed <= DAYS && elapsed % WINDOW == 0 {
            let i = (d.first + ((elapsed - 1) / WINDOW) as usize) % 3;
            let b = &mut self.companies[i];
            d.surveyed[i] = true;
            d.after[i] = Some(self.mutual.accounts[i].defaults);
            d.passed[i] = self.mutual.accounts[i].defaults == d.before[i];
            if d.passed[i] {
                for (k, p) in ports.iter_mut().enumerate() {
                    b.reputation[k] = (b.reputation[k] + 1).min(9);
                    p.goodwill(1);
                }
            }
            if elapsed == DAYS && d.passed.iter().all(|p| *p) {
                d.clean += 1;
                // Reclaim sound planks and fittings from a lossless overhaul.
                cash.wood = (cash.wood + 3).min(99_999_999);
                cash.ore = (cash.ore + 2).min(99_999_999);
            }
        }
    }
    pub(super) fn valid_dock(&self, g: &Game) -> bool {
        let Some(d) = &self.mutual.dock else {
            return self.mutual.accounts.iter().all(|a| a.last_fee <= 7);
        };
        let day = self.era.day;
        if g.schema < 48
            || g.voyage.as_ref().is_some_and(|v| v.event != 25)
            || d.start > 10_000_000
            || d.first >= 3
            || d.start > day
            || day > 10_000_000
            || d.plans.iter().any(|&p| p > 2)
            || d.rounds == 0
            || d.rounds > 1 + d.start / (DAYS + 6)
            || d.blocked.is_some_and(|j| j >= 3)
        {
            return false;
        }
        let elapsed = day - d.start;
        let paid = d.plans.iter().filter(|&&n| n != 0).count() as u32;
        if d.plans.iter().filter(|&&p| p == 2).count() > 1
            || d.revision < d.rounds + paid
            || d.revision > 4 * d.rounds - 3 + paid
            || d.clean > d.rounds - u32::from(elapsed < DAYS || !d.passed.iter().all(|p| *p))
            || elapsed >= DAYS && d.passed.iter().all(|p| *p) && d.clean == 0
        {
            return false;
        }
        for i in 0..3 {
            let a = &self.mutual.accounts[i];
            let age = elapsed.saturating_sub(d.offset(i));
            let closed = d.closed(elapsed, i);
            if d.before[i] > a.defaults
                || closed != (d.blocked == Some(i))
                || a.last_fee > if closed { 9 } else { 7 }
                || d.held[i] != if closed { d.deposits[i] } else { 0 }
                || d.deposits[i] > 500_000_000
                || age == 0 && d.deposits[i] > 0
                || d.surveyed[i] != (age >= WINDOW)
                || d.after[i].is_some() != d.surveyed[i]
                || d.passed[i] != (d.after[i] == Some(d.before[i]))
                || d.after[i].is_some_and(|n| {
                    n < d.before[i] || n > a.defaults || age == WINDOW && n != a.defaults
                })
                || closed
                    && self
                        .fleet
                        .iter()
                        .any(|f| f.firm == i && f.start >= g.tick / DAY * DAY)
            {
                return false;
            }
        }
        true
    }
}
