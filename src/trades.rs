//! Secondary trades. Each shop pays one local adult for a successful extra shift.
//! Last shift uses a permanent number, even when a worker moves or retires.
use super::*;
const COUNT: usize = 24;
const MAX_SHOPS: usize = 6;
const INPUT: [usize; COUNT] = [
    1, 2, 0, 0, 0, 0, 3, 1, 1, 1, 1, 1, 0, 2, 2, 2, 2, 2, 1, 3, 3, 3, 3, 3,
];
// Extra wood, ore and number of dawns to fit out a shop.
fn plan(n: usize) -> (u32, u32, u32) {
    let group = (n / 6) as u32;
    (
        2 + u32::from(group == 1) + u32::from(n % 6 >= 3),
        1 + u32::from(group == 3),
        2 + u32::from(n % 6 >= 3),
    )
}
fn floor(pop: u32, n: usize) -> u32 {
    [(2 * (1 + pop / 8)).max(12), 5, 5, 4][n]
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Shop {
    k: usize,
    craft: usize,
    start: u32,
    revision: u32,
    open: bool,
    // Status at last dawn. 0 building, 1 no worker, 2 funds, 3 supply,
    // 4 no demand, 5 completed, 6 suspended, 7 reopened.
    status: u8,
    shifts: u32,
    wages: u32,
    #[serde(default, skip_serializing_if = "no_backing")]
    backed: [u32; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sponsor: Option<usize>,
    last: u32,
    worker: Option<u32>,
    streak: u32,
    // Receiver of most recent actual output and its magnitude.
    target: usize,
    amount: u32,
}
fn no_backing(x: &[u32; 3]) -> bool {
    *x == [0; 3]
}
impl Shop {
    fn new(k: usize, craft: usize, start: u32) -> Self {
        Self {
            k,
            craft,
            start,
            revision: 1,
            open: true,
            status: 0,
            shifts: 0,
            wages: 0,
            backed: [0; 3],
            sponsor: None,
            last: 0,
            worker: None,
            streak: 0,
            target: 0,
            amount: 0,
        }
    }
    fn ready(&self) -> u32 {
        self.start + plan(self.craft).2
    }
}
impl Society {
    pub(in crate::living::village) fn blueprints(&self) -> Vec<[u32; 5]> {
        (0..COUNT)
            .map(|n| {
                let (w, m, d) = plan(n);
                [w, m, d, INPUT[n] as u32, (n / 6) as u32]
            })
            .collect()
    }
    pub(super) fn guild_order(
        &mut self,
        k: usize,
        n: usize,
        revision: u32,
        open: bool,
        p: &mut Port,
    ) -> bool {
        if k >= 5 || n >= COUNT {
            return false;
        }
        let day = self.era.day;
        if let Some(b) = self.guild.iter_mut().find(|b| b.k == k && b.craft == n) {
            if b.open == open || b.ready() > day || b.revision != revision || revision >= 10_000_000
            {
                return false;
            }
            b.revision += 1;
            b.open = open;
            b.status = if open { 7 } else { 6 };
            return true;
        }
        let (w, m, _) = plan(n);
        if !open
            || revision != 0
            || p.stock[1] < w
            || p.stock[3] < m
            || self.guild.iter().filter(|b| b.k == k).count() >= MAX_SHOPS
            || self.guild.iter().any(|b| b.k == k && b.ready() > day)
        {
            return false;
        }
        for (i, qty) in [(1, w), (3, m)] {
            p.stock[i] -= qty;
            p.spent[i] += u64::from(qty);
        }
        self.guild.push(Shop::new(k, n, day));
        true
    }
    pub(super) fn valid_shops(&self, c: &Villages, schema: u32) -> bool {
        if self.guild.is_empty() {
            return self.mutual.accounts.iter().all(|a| a.payroll == 0);
        }
        let d = self.era.day;
        if schema < 28 || self.guild.len() > 5 * MAX_SHOPS || d > 10_000_000 {
            return false;
        }
        let mut seen = [[false; COUNT]; 5];
        let mut counts = [0; 5];
        let mut free = [0; 5];
        let mut workers = std::collections::HashSet::new();
        let end = self.memorial.count + c.residents.len() as u32;
        let mut paid = 0u64;
        let mut firms = [0u64; 3];
        for b in &self.guild {
            let k = b.k;
            if k >= 5
                || b.craft >= COUNT
                || seen[k][b.craft]
                || b.start < free[k]
                || b.start > d
                || !(1..=10_000_000).contains(&b.revision)
                || b.open != (b.revision % 2 == 1)
                || b.status > 7
                || b.status == 7 && (b.revision < 3 || b.ready() > d)
                || (b.status == 6) == b.open
                || (b.status == 0) != (b.ready() > d)
                || (b.ready() > d && b.revision != 1)
                || b.shifts > (d + 1).saturating_sub(b.ready())
                || b.wages < b.shifts
                || b.wages > 2 * b.shifts
                || b.wages > b.shifts + b.shifts.saturating_sub(5)
                || b.streak > b.shifts
                || b.last > d
                || b.target
                    >= match b.craft {
                        4 | 14 => self.heroes.len().max(1),
                        _ => 5,
                    }
                || b.amount > 20
                || b.status == 5 && b.last != d
            {
                return false;
            }
            if b.shifts == 0 {
                if b.last != 0
                    || b.worker.is_some()
                    || b.streak != 0
                    || b.amount != 0
                    || b.target != 0
                    || b.status == 5
                {
                    return false;
                }
            } else if b.last < b.ready() + b.shifts - 1
                || b.streak == 0
                || b.amount == 0
                || b.amount
                    > [
                        5, 2, 1, 12, 20, 5, 4, 1, 1, 5, 1, 3, 3, 1, 20, 3, 2, 1, 3, 1, 1, 1, 2, 2,
                    ][b.craft]
                || match b.craft {
                    4 | 14 => self.heroes.get(b.target).map_or(true, |h| h.home != k),
                    2 | 7 | 13 | 19 => b.target == k,
                    _ => b.target != k,
                }
                || !b
                    .worker
                    .is_some_and(|id| id < end && workers.insert((b.last, id)))
            {
                return false;
            }
            if b.backed.iter().map(|&n| u64::from(n)).sum::<u64>() > u64::from(b.wages)
                || schema < 29 && !no_backing(&b.backed)
                || b.sponsor
                    .is_some_and(|i| i >= 3 || b.backed[i] < 1 + u32::from(b.streak > 5))
            {
                return false;
            }
            for (i, amount) in b.backed.iter().enumerate() {
                firms[i] += u64::from(*amount);
            }
            paid += u64::from(b.wages);
            counts[k] += 1;
            if counts[k] > MAX_SHOPS {
                return false;
            }
            seen[k][b.craft] = true;
            free[k] = b.ready();
        }
        paid <= u64::from(self.era.deposited)
            && firms
                .iter()
                .enumerate()
                .all(|(i, n)| *n == u64::from(self.mutual.accounts[i].payroll))
    }
    pub(super) fn shifts(&mut self, c: &Villages, towns: &mut [Town; 5], ports: &mut [Port; 5]) {
        let d = self.era.day;
        if self.guild.is_empty() {
            return;
        }
        let mut hired: std::collections::HashSet<usize> = self
            .guild
            .iter()
            .filter(|b| b.last == d)
            .filter_map(|b| self.memorial.index(b.worker?))
            .collect();
        let mut shops = std::mem::take(&mut self.guild);
        let len = shops.len();
        for j in 0..len {
            let b = &mut shops[(j + d as usize) % len];
            if !b.open || d < b.ready() || b.last == d {
                continue;
            }
            let k = b.k;
            let n = b.craft;
            let job = n / 6;
            let Some((i, _)) = c
                .residents
                .iter()
                .enumerate()
                .filter(|(i, r)| {
                    r.home == k
                        && !r.dead
                        && r.child.is_none()
                        && r.age < 64
                        && r.job == job
                        && r.experience >= 3
                        && !hired.contains(i)
                })
                .max_by_key(|(i, r)| (Some(self.memorial.number(*i)) == b.worker, r.experience))
            else {
                b.status = 1;
                continue;
            };
            let id = self.memorial.number(i);
            let same = b.worker == Some(id);
            let wage = 1 + u32::from(same && b.streak >= 5);
            let p = &ports[k];
            let sponsor = if p.cash >= 18 + wage {
                None
            } else {
                let Some(firm) = self.mutual.sponsor(&self.companies, wage) else {
                    b.status = 2;
                    continue;
                };
                Some(firm)
            };
            let raw = INPUT[n];
            if p.stock[raw] <= floor(towns[k].residents, raw) {
                b.status = 3;
                continue;
            }
            let Some((target, amount)) = self.apply_shift(k, n, towns, ports) else {
                b.status = 4;
                continue;
            };
            hired.insert(i);
            let p = &mut ports[k];
            b.sponsor = sponsor;
            if let Some(firm) = sponsor {
                self.companies[firm].funds -= wage;
                self.mutual.accounts[firm].payroll += wage;
                b.backed[firm] += wage;
            } else {
                p.cash -= wage;
            }
            p.stock[raw] -= 1;
            p.spent[raw] += 1;
            self.citizens[i].purse += wage;
            self.era.deposited += wage;
            b.status = 5;
            b.streak = if same { b.streak + 1 } else { 1 };
            b.worker = Some(id);
            b.wages += wage;
            b.shifts += 1;
            b.last = d;
            b.target = target;
            b.amount = amount;
        }
        self.guild = shops;
    }
    fn apply_shift(
        &mut self,
        k: usize,
        n: usize,
        towns: &mut [Town; 5],
        ports: &mut [Port; 5],
    ) -> Option<(usize, u32)> {
        let day = self.era.day;
        let t = &mut towns[k];
        let p = &mut ports[k];
        let reserve = (2 * (1 + t.residents / 8)).max(18);
        match n {
            // Shortage response and regular production have separate demand limits.
            0 | 1 | 6 | 12 | 18 => {
                let (out, threshold, gain) = match n {
                    0 => (0, reserve, 5),
                    1 => (0, reserve + 12, 2),
                    6 => (1, 16, 4),
                    12 => (2, 14 + t.residents / 4, 3),
                    _ => (3, 12, 3),
                };
                if p.stock[out] >= threshold {
                    return None;
                }
                p.stock[out] += gain;
                Some((k, gain))
            }
            // Donate one unit from local reserves to the port with the greatest deficit.
            2 | 7 | 13 | 19 => {
                if !p.route || self.era.blockaded(k) {
                    return None;
                }
                let raw = n / 6;
                let deficit =
                    |j: usize| floor(towns[j].residents, raw).saturating_sub(ports[j].stock[raw]);
                let h = (0..5)
                    .filter(|&h| {
                        h != k && ports[h].route && !self.era.blockaded(h) && deficit(h) > 0
                    })
                    .max_by_key(|&h| deficit(h))?;
                ports[h].stock[raw] += 1;
                Some((h, 1))
            }
            3 | 9 | 15 => {
                let limit = match n {
                    3 => 65,
                    9 => 85,
                    _ => 95,
                };
                if t.health >= limit {
                    return None;
                }
                let gain = (100 - t.health).min(match n {
                    3 => 12,
                    9 => 5,
                    _ => 3,
                });
                t.health += gain;
                Some((k, gain as u32))
            }
            4 | 14 => {
                let (i, h) = self
                    .heroes
                    .iter_mut()
                    .enumerate()
                    .filter(|(i, h)| h.home == k && !self.era.quest.on_team(*i))
                    .min_by_key(|(_, h)| if n == 4 { h.agent.energy } else { h.agent.hp })?;
                let stat = if n == 4 {
                    &mut h.agent.energy
                } else {
                    &mut h.agent.hp
                };
                if *stat >= 80 {
                    return None;
                }
                *stat += 20;
                Some((i, 20))
            }
            5 | 11 | 17 => {
                if p.trust
                    >= match n {
                        5 => 0,
                        11 => 30,
                        _ => 60,
                    }
                    || day % [2, 3, 5][n / 6] != 0
                {
                    return None;
                }
                let gain = match n {
                    5 => 5,
                    11 => 3,
                    _ => 1,
                };
                p.goodwill(gain);
                Some((k, gain as u32))
            }
            8 if !p.route && !self.era.blockaded(k) => {
                p.route = true;
                Some((k, 1))
            }
            10 if p.patients >= 3 => Some((k, p.treat(1))),
            16 if p.patients > 0 => Some((k, p.treat(2))),
            20 if self.era.quest.scouting[k] < 2 && self.era.quest.party.is_none() => {
                self.era.quest.scouting[k] += 1;
                Some((k, 1))
            }
            21 if self.offices[k].intermediate < 2 => {
                let o = &mut self.offices[k];
                o.made += 1;
                o.intermediate += 1;
                Some((k, 1))
            }
            22 if p.stock[1] < 8 => {
                p.stock[1] += 2;
                Some((k, 2))
            }
            23 if p.stock[2] < 6 => {
                p.stock[2] += 2;
                Some((k, 2))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::world;
    use super::*;
    #[test]
    fn each_trade_has_demand_a_named_payee_one_input_and_a_real_output() {
        for n in 0..COUNT {
            let mut g = world(741);
            let v = g.voyage.as_mut().unwrap();
            let l = v.living.as_mut().unwrap();
            let c = l.villages.as_mut().unwrap();
            let mut s = c.society.take().unwrap();
            let h = &mut s.heroes[0];
            h.home = 0;
            h.agent.energy = 20;
            h.agent.hp = 20;
            let p = &mut v.ports[0];
            let (w, m, _) = plan(n);
            p.stock = [40, 40, 40, 40, 0];
            p.cash = 100;
            assert!(s.guild_order(0, n, 0, true, p));
            assert_eq!(p.stock, [40, 40 - w, 40, 40 - m, 0]);
            assert!(!s.guild_order(0, n, 0, true, p));
            assert!(!s.guild_order(0, (n + 1) % COUNT, 0, true, p));
            assert!(!s.guild_order(0, n, 1, false, p));
            p.route = n != 8;
            p.trust = -10;
            p.patients = 4;
            let output = match n {
                0 | 1 => Some(0),
                6 | 22 => Some(1),
                12 | 23 => Some(2),
                18 => Some(3),
                _ => None,
            };
            if let Some(out) = output {
                p.stock[out] = 1;
            }
            let raw = INPUT[n];
            let before = p.stock[raw];
            let spent = p.spent[raw];
            v.ports[1].route = true;
            v.ports[1].stock = [0; 5];
            l.towns[0].health = 50;
            let r = &mut c.residents[0];
            r.job = n / 6;
            r.experience = 32;
            r.age = 32;
            s.era.day = 30;
            s.shifts(c, &mut l.towns, &mut v.ports);
            let b = &s.guild[0];
            assert_eq!(
                (b.status, b.worker, b.wages, b.shifts),
                (5, Some(0), 1, 1),
                "trade {n}"
            );
            assert_eq!(s.citizens[0].purse, 1);
            let p = &v.ports[0];
            assert_eq!(p.cash, 99);
            assert_eq!(p.stock[raw], before - 1);
            assert_eq!(p.spent[raw], spent + 1);
            match n {
                0 | 1 | 6 | 12 | 18 | 22 | 23 => assert_eq!(p.stock[output.unwrap()], 1 + b.amount),
                2 | 7 | 13 | 19 => assert_eq!(v.ports[1].stock[raw], 1),
                3 | 9 | 15 => assert_eq!(l.towns[0].health, 50 + b.amount as i32),
                4 => assert_eq!(s.heroes[0].agent.energy, 40),
                14 => assert_eq!(s.heroes[0].agent.hp, 40),
                5 | 11 | 17 => assert_eq!(p.trust, -10 + b.amount as i32),
                8 => assert!(p.route),
                10 | 16 => assert_eq!(p.patients, 4 - b.amount),
                20 => assert_eq!(s.era.quest.scouting[0], 1),
                21 => assert_eq!((s.offices[0].made, s.offices[0].intermediate), (1, 1)),
                _ => unreachable!(),
            }
            assert!(s.valid_shops(c, 28));
            assert!(!s.valid_shops(c, 27));
            assert!(s.guild_order(0, n, 1, false, &mut v.ports[0]));
            assert!(!s.guild_order(0, n, 1, true, &mut v.ports[0]));
            s.era.day += 1;
            s.shifts(c, &mut l.towns, &mut v.ports);
            assert_eq!(v.ports[0].cash, 99);
            assert!(s.valid_shops(c, 28));
            assert!(s.guild_order(0, n, 2, true, &mut v.ports[0]));
            assert!(s.valid_shops(c, 28));
            s.guild[0].wages = 2;
            assert!(!s.valid_shops(c, 28));
        }
    }
    #[test]
    fn master_pay_replacement_and_shutdowns() {
        let mut g = world(19);
        let v = g.voyage.as_mut().unwrap();
        let l = v.living.as_mut().unwrap();
        let c = l.villages.as_mut().unwrap();
        let mut s = c.society.take().unwrap();
        assert!(s.guild_order(0, 0, 0, true, &mut v.ports[0]));
        for r in &mut c.residents {
            r.experience = 0;
        }
        for d in 2..=13 {
            s.era.day = d;
            if d == 3 {
                let r = &mut c.residents[0];
                r.experience = 5;
                r.job = 0;
            }
            if d == 12 {
                c.residents[0].age = 64;
                let r = &mut c.residents[1];
                r.experience = 6;
                r.job = 0;
            }
            let p = &mut v.ports[0];
            p.cash = if d == 3 { 18 } else { 40 };
            p.stock[1] = if d == 4 { 5 } else { 16 };
            p.stock[0] = if d == 5 { 50 } else { 1 };
            s.shifts(c, &mut l.towns, &mut v.ports);
            if d <= 5 {
                assert_eq!(s.guild[0].status, d as u8 - 1);
                assert_eq!(s.guild[0].shifts, 0);
            }
            if d == 11 {
                assert_eq!(s.citizens[0].purse, 7);
                assert_eq!(s.guild[0].streak, 6);
            }
            assert!(s.valid_shops(c, 28));
        }
        assert_eq!(s.guild[0].worker, Some(1));
        assert_eq!(s.guild[0].streak, 2);
        assert_eq!(s.citizens[1].purse, 2);
        assert_eq!(s.era.deposited, 9);
        s.guild.push(s.guild[0].clone());
        assert!(!s.valid_shops(c, 28));
    }
}

#[cfg(test)]
#[test]
fn rotating_shifts_never_double_book_and_one_crew_per_port() {
    let mut g = super::tests::world(741);
    let v = g.voyage.as_mut().unwrap();
    let l = v.living.as_mut().unwrap();
    let c = l.villages.as_mut().unwrap();
    let mut s = c.society.take().unwrap();
    let p = &mut v.ports[0];
    p.stock = [0, 60, 60, 60, 0];
    let r = &mut c.residents[0];
    r.job = 0;
    r.experience = 5;
    for n in 0..6 {
        s.era.day = n as u32 * 3;
        assert!(s.guild_order(0, n, 0, true, p));
        assert!(!s.guild_order(0, n + 1, 0, true, p));
    }
    s.era.day = 18;
    assert!(!s.guild_order(0, 6, 0, true, p));
    for d in 18..=19 {
        s.era.day = d;
        s.shifts(c, &mut l.towns, &mut v.ports);
        s.shifts(c, &mut l.towns, &mut v.ports);
        assert_eq!(s.guild.iter().filter(|b| b.last == d).count(), 1);
        assert_eq!(s.guild[(d - 18) as usize].last, d);
        assert_eq!(s.citizens[0].purse, d - 17);
        assert!(s.valid_shops(c, 28));
    }
    s.guild[1].worker = Some(1_000_000);
    assert!(!s.valid_shops(c, 28));
}

#[cfg(test)]
#[test]
fn freight_profit_pays_only_for_completed_shifts() {
    let mut g = super::tests::world(741);
    let v = g.voyage.as_mut().unwrap();
    let l = v.living.as_mut().unwrap();
    let c = l.villages.as_mut().unwrap();
    let mut s = c.society.take().unwrap();
    let r = &mut c.residents[0];
    r.job = 0;
    r.experience = 8;
    v.ports[0].cash = 12;
    assert!(s.guild_order(0, 0, 0, true, &mut v.ports[0]));
    s.era.day = 3;
    s.companies[1].sales = 1;
    s.companies[1].funds = 61;
    s.shifts(c, &mut l.towns, &mut v.ports);
    assert_eq!(s.guild[0].status, 4);
    assert_eq!(s.companies[1].funds, 61);
    v.ports[0].stock[0] = 1;
    s.era.day += 1;
    s.shifts(c, &mut l.towns, &mut v.ports);
    assert_eq!(s.guild[0].sponsor, Some(1));
    assert_eq!(s.guild[0].backed, [0, 1, 0]);
    assert_eq!(s.companies[1].funds, 60);
    assert_eq!(s.citizens[0].purse, 1);
    assert_eq!(v.ports[0].cash, 12);
    assert!(s.valid_shops(c, 29));
    assert!(!s.valid_shops(c, 28));
    assert!(s.mutual.valid(&s.companies, 4));
    s.era.day += 1;
    s.shifts(c, &mut l.towns, &mut v.ports);
    assert_eq!(s.guild[0].status, 2);
    assert_eq!(s.citizens[0].purse, 1);
    s.mutual.accounts[1].payroll = 0;
    assert!(!s.valid_shops(c, 29));
    assert!(!s.mutual.valid(&s.companies, 5));
}

#[cfg(test)]
#[test]
fn one_occupational_visit_for_both_care_systems() {
    let mut g = super::tests::world(741);
    let v = g.voyage.as_mut().unwrap();
    let l = v.living.as_mut().unwrap();
    let c = l.villages.as_mut().unwrap();
    let mut s = c.society.take().unwrap();
    let r = &mut c.residents[0];
    r.job = 2;
    r.experience = 10;
    let p = &mut v.ports[0];
    p.patients = 0;
    p.stock[2] = 8;
    assert!(s.guild_order(0, 16, 0, true, p));
    l.towns[0].residents = 12;
    l.towns[0].output = [2; 4];
    s.era.day = 5;
    s.checkups(&l.towns, &mut v.ports);
    assert_eq!(v.ports[0].patients, 1);
    s.shifts(c, &mut l.towns, &mut v.ports);
    s.volunteer(c, &mut l.towns, &mut v.ports, 5 * DAY, 741);
    assert_eq!(v.ports[0].patients, 0);
    assert_eq!(v.ports[0].served, 1);
    assert_eq!(s.guild[0].shifts, 1);
    assert_eq!(v.ports[0].stock[2], 7);
}
