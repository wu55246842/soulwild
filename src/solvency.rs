//! The mutual fund is owned by the three carriers. Contributions, recoveries,
//! credit and public injections all have matching balance-sheet entries.
use super::*;
const DRAW: u32 = 12;
const MINIMUM: u32 = 4;
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub(super) struct Account {
    dues: u32,
    borrowed: u32,
    returned: u32,
    written_off: u32,
    arrears: u32,
    pub(super) defaults: u32,
    suspended: u8,
    restarts: u32,
    grants: u32,
    pub(super) last_fee: u32,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub(super) payroll: u32,
}
fn is_zero(n: &u32) -> bool {
    *n == 0
}
impl Account {
    fn due(&self) -> u32 {
        self.borrowed - self.returned - self.written_off
    }
    fn valid(&self) -> bool {
        [
            self.dues,
            self.borrowed,
            self.returned,
            self.written_off,
            self.arrears,
            self.defaults,
            self.restarts,
            self.grants,
            self.payroll,
        ]
        .iter()
        .all(|&n| n <= 500_000_000)
            && self.suspended <= 3
            && self.last_fee <= 9
            && self.last_fee <= self.dues
            && self.grants / DRAW <= self.restarts
            && u64::from(self.written_off) <= u64::from(self.defaults) * u64::from(DRAW)
            && self.grants % DRAW == 0
            && self.borrowed % DRAW == 0
            && self.borrowed >= self.returned + self.written_off
            && self.due() <= DRAW
            && self.restarts <= self.defaults
            && self.defaults - self.restarts <= 1
            && (self.defaults > self.restarts) == (self.suspended > 0)
            && (self.suspended == 0 || self.due() == 0)
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub(super) struct Mutual {
    reserve: u32,
    support: u32,
    pub(super) accounts: [Account; 3],
    aid_day: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) dock: Option<drydock::Season>,
}
impl Mutual {
    pub(super) fn valid(&self, companies: &[Company; 3], day: u32) -> bool {
        if self.reserve > 500_000_000
            || self.support > 500_000_000
            || self.support % DRAW != 0
            || self.aid_day.is_some_and(|d| d > day)
            || !self.accounts.iter().all(Account::valid)
        {
            return false;
        }
        let mut inflow = 0u64;
        let mut outflow = u64::from(self.reserve);
        let mut grants = 0;
        for (i, (a, b)) in self.accounts.iter().zip(companies).enumerate() {
            inflow += u64::from(a.dues) + u64::from(a.returned);
            outflow += u64::from(a.borrowed);
            grants += u64::from(a.grants);
            if u64::from(b.funds)
                + u64::from(self.dock.as_ref().map_or(0, |d| d.held[i]))
                + u64::from(b.purchases)
                + u64::from(b.taxes)
                + u64::from(a.dues)
                + u64::from(a.returned)
                + u64::from(a.payroll)
                != 60 + u64::from(b.sales) + u64::from(a.borrowed) + u64::from(a.grants)
            {
                return false;
            }
        }
        inflow == outflow && grants == u64::from(self.support)
    }
    pub(super) fn sponsor(&self, companies: &[Company; 3], wage: u32) -> Option<usize> {
        (0..3)
            .filter(|&i| {
                let a = &self.accounts[i];
                let b = &companies[i];
                a.suspended == 0
                    && a.due() == 0
                    && b.funds >= 60 + wage
                    && u64::from(b.sales)
                        >= u64::from(b.taxes)
                            + u64::from(b.purchases)
                            + u64::from(a.dues)
                            + u64::from(a.payroll)
                            + u64::from(wage)
            })
            .max_by_key(|&i| companies[i].funds)
    }
    pub(super) fn bidding(&self, i: usize) -> bool {
        self.accounts[i].suspended == 0 && !self.docked(i)
    }
    fn docked(&self, i: usize) -> bool {
        self.dock.as_ref().is_some_and(|d| d.blocked == Some(i))
    }
    pub(super) fn aid(
        &mut self,
        companies: &mut [Company; 3],
        ledger: &mut crate::voyage::Cargo,
        i: usize,
        day: u32,
    ) -> bool {
        if i >= 3
            || self.aid_day == Some(day)
            || ledger.gold < DRAW
            || companies[i].funds >= MINIMUM
            || self.accounts[i].suspended == 0
        {
            return false;
        }
        ledger.gold -= DRAW;
        companies[i].funds += DRAW;
        self.support += DRAW;
        self.accounts[i].grants += DRAW;
        self.accounts[i].suspended = 0;
        self.accounts[i].restarts += 1;
        self.aid_day = Some(day);
        true
    }
    pub(super) fn settle(&mut self, companies: &mut [Company; 3], fleet: &[Freight], day: u32) {
        // Pay dues before allocating loans so tenders cannot use the same coin twice.
        for (i, b) in companies.iter_mut().enumerate() {
            let slip = if self.docked(i) { 2 } else { 0 };
            let a = &mut self.accounts[i];
            a.last_fee = 0;
            if a.suspended > 0 {
                continue;
            }
            let due = 2 + slip + fleet.iter().filter(|f| f.firm == i).count() as u32;
            let paid = b.funds.min(due);
            b.funds -= paid;
            a.last_fee = paid;
            a.dues += paid;
            a.arrears += due - paid;
            self.reserve += paid;
            let pay = a.due().min(b.funds.saturating_sub(10)).min(4);
            b.funds -= pay;
            self.reserve += pay;
            a.returned += pay;
        }
        // A vessel at sea has an escrowed receivable. Never liquidate until it lands.
        for n in 0..3 {
            let i = (day as usize + n) % 3;
            let b = &mut companies[i];
            let a = &mut self.accounts[i];
            if a.suspended > 1 {
                a.suspended -= 1;
                continue;
            }
            if a.suspended == 1 && b.funds >= MINIMUM {
                a.suspended = 0;
                a.restarts += 1;
                continue;
            }
            if b.funds >= MINIMUM || fleet.iter().any(|c| c.firm == i) {
                continue;
            }
            if a.due() == 0 && self.reserve >= DRAW {
                self.reserve -= DRAW;
                b.funds += DRAW;
                a.borrowed += DRAW;
                if a.suspended > 0 {
                    a.restarts += 1;
                    a.suspended = 0;
                }
            } else if a.suspended == 0 {
                a.defaults += 1;
                a.suspended = 3;
                a.written_off += a.due();
                b.reputation.iter_mut().for_each(|n| *n /= 2);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn firms() -> [Company; 3] {
        std::array::from_fn(|_| Company {
            funds: 60,
            wins: 0,
            losses: 0,
            purchases: 0,
            sales: 0,
            taxes: 0,
            reputation: [6; 5],
        })
    }
    #[test]
    fn prolonged_shutdown_default_and_recapitalization() {
        let mut m = Mutual::default();
        let mut f = firms();
        for d in 1..=35 {
            m.settle(&mut f, &[], d);
            assert!(m.valid(&f, d));
        }
        assert!(m.accounts.iter().all(|a| a.defaults == 1
            && a.returned == 2
            && a.written_off == DRAW - a.returned
            && a.suspended > 0));
        assert!(f.iter().all(|b| b.reputation == [3; 5]));
        let mut cash = crate::voyage::Cargo {
            gold: 24,
            ..Default::default()
        };
        assert!(!m.aid(&mut f, &mut cash, 3, 35));
        assert!(m.aid(&mut f, &mut cash, 0, 35));
        assert!(!m.aid(&mut f, &mut cash, 1, 35));
        assert_eq!(cash.gold, 12);
        assert!(m.valid(&f, 35));
        for d in 36..=38 {
            m.settle(&mut f, &[], d);
        }
        assert!(m
            .accounts
            .iter()
            .all(|a| a.restarts == 1 && a.suspended == 0));
        assert_eq!(
            cash.gold + m.reserve + f.iter().map(|b| b.funds).sum::<u32>(),
            204
        );
        assert!(m.valid(&f, 38));
        m.reserve += 1;
        assert!(!m.valid(&f, 38));
    }
    #[test]
    fn debt_repayment_and_pending_receivables() {
        let mut m = Mutual::default();
        let mut f = firms();
        let cargo = Freight {
            firm: 0,
            from: 0,
            ask: 3,
            bid: 8,
            start: 0,
            eta: 400,
        };
        for d in 1..=30 {
            m.settle(&mut f, std::slice::from_ref(&cargo), d);
        }
        assert_eq!(m.accounts[0].borrowed, 0);
        assert_eq!(m.accounts[0].defaults, 0);
        assert!(m.accounts[0].arrears > 0);
        m.settle(&mut f, &[], 31);
        assert_eq!(m.accounts[0].due(), DRAW);
        f[0].funds += 22;
        f[0].sales += 22;
        for d in 32..=34 {
            m.settle(&mut f, &[], d);
        }
        assert_eq!(m.accounts[0].due(), 0);
        assert_eq!(m.accounts[0].returned, DRAW);
        assert!(m.valid(&f, 34));
    }
}
