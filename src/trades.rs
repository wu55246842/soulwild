//! Secondary trades. Each shop pays one local adult for a successful extra shift.
//! Last shift uses a permanent number, even when a worker moves or retires.
use super::*;
const COUNT: usize = 24;
const MAX_SHOPS: usize = 6;
// A fitted tool wears only when it makes a measurable difference.
const LIFE: u32 = 6;
const BASE: [u32; COUNT] = [
    5, 2, 1, 12, 20, 5, 4, 1, 1, 5, 1, 3, 3, 1, 20, 3, 2, 1, 3, 1, 1, 1, 2, 2,
];
const EXTRA: [u32; COUNT] = [
    2, 1, 1, 5, 10, 2, 2, 1, 1, 3, 1, 2, 2, 1, 10, 2, 1, 1, 2, 1, 1, 1, 1, 1,
];
fn clinic_target(t: &Town, p: &Port) -> u32 {
    // Cover one trading cycle plus a surge of waiting patients.
    14 + t.residents / 4 + 3 * p.patients.min(5)
}
fn price(n: usize) -> [u32; 2] {
    [
        1 + u32::from(n / 6 == 1 || n % 6 == 2),
        1 + u32::from(n / 6 == 3 || n % 6 == 0),
    ]
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Tool {
    batches: u32,
    used: u32,
    gain: u32,
    last: u32,
    extra: u32,
}
impl Tool {
    fn left(&self) -> u32 {
        (self.batches * LIFE).saturating_sub(self.used)
    }
    fn valid(&self, b: &Shop, schema: u32) -> bool {
        if schema < 38
            || b.status == 0
            || self.batches == 0
            || self.batches > 1 + b.shifts / LIFE
            || self.used > b.shifts
            || self.used > self.batches * LIFE
            || self.used < (self.batches - 1) * LIFE
            || self.last > b.last
            || self.gain < self.used
            || self.gain > self.used * EXTRA[b.craft]
            || self.extra > EXTRA[b.craft]
            || self.gain < self.extra + self.used.saturating_sub(1)
            || self.gain > self.extra + self.used.saturating_sub(1) * EXTRA[b.craft]
            || (self.used == 0) != (self.last == 0)
            || (self.last == 0) != (self.extra == 0)
        {
            return false;
        }
        if self.used > 0
            && (self.last < b.ready() + self.used - 1
                || self.used == b.shifts && self.last != b.last)
        {
            return false;
        }
        let actual = if b.craft == 8 {
            1
        } else {
            b.amount.saturating_sub(BASE[b.craft])
        };
        self.last != b.last || self.last == 0 || self.extra == actual
    }
}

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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tool: Option<Tool>,
    // Stable resident numbers for the last neighborhood performance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    audience: Option<[u32; 2]>,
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
            tool: None,
            audience: None,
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
    pub(in crate::living::village) fn tool_plans(&self) -> Vec<[u32; 4]> {
        (0..COUNT)
            .map(|n| {
                let [w, m] = price(n);
                [w, m, EXTRA[n], LIFE]
            })
            .collect()
    }
    pub(super) fn fit_order(
        &mut self,
        k: usize,
        n: usize,
        revision: u32,
        batches: u32,
        p: &mut Port,
    ) -> bool {
        let Some(b) = self.guild.iter_mut().find(|b| b.k == k && b.craft == n) else {
            return false;
        };
        if b.ready() > self.era.day
            || !b.open
            || b.revision != revision
            || b.tool.as_ref().map_or(0, |a| a.batches) != batches
            || b.tool.as_ref().is_some_and(|a| a.left() != 0)
        {
            return false;
        }
        let [w, m] = price(n);
        if p.stock[1] < floor(0, 1) + w || p.stock[3] < floor(0, 3) + m {
            return false;
        }
        for (i, qty) in [(1, w), (3, m)] {
            p.stock[i] -= qty;
            p.spent[i] += u64::from(qty);
        }
        b.tool.get_or_insert_with(Tool::default).batches += 1;
        true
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
                || b.tool.as_ref().is_some_and(|a| !a.valid(b, schema))
                || b.audience.is_some_and(|[x, y]| {
                    x == y
                        || x >= end
                        || y >= end
                        || !matches!(b.craft, 5 | 11 | 17)
                        || !b
                            .tool
                            .as_ref()
                            .is_some_and(|a| a.used > 0 && a.last == b.last)
                })
                || b.amount
                    > BASE[b.craft]
                        + b.tool
                            .as_ref()
                            .filter(|a| a.last == b.last && b.craft != 8)
                            .map_or(0, |a| a.extra)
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
                .max_by_key(|(i, r)| (Some(self.memorial.number(*i)) == b.worker, self.preference(*i,n), r.experience))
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
            let boost = b.tool.as_ref().is_some_and(|a| a.left() > 0);
            let mut audience = None;
            let Some((target, amount)) =
                self.apply_shift(k, n, towns, ports, boost, c, &mut audience)
            else {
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
            // Ferries carry a second unit only if both ports need it. A
            // drydock with a jig reuses its timber instead of consuming it.
            let cargo = matches!(n, 2 | 7 | 13 | 19);
            let input = if cargo {
                amount
            } else {
                u32::from(n != 8 || !boost)
            };
            p.stock[raw] -= input;
            p.spent[raw] += u64::from(input);
            let extra = if n == 8 && boost {
                1
            } else {
                amount.saturating_sub(BASE[n])
            };
            if extra > 0 {
                let a = b
                    .tool
                    .as_mut()
                    .expect("extra output requires a fitted tool");
                a.gain += extra;
                a.used += 1;
                a.last = d;
                a.extra = extra;
            }
            self.citizens[i].purse += wage;
            self.hired(i,n,k,wage);
            self.era.deposited += wage;
            b.status = 5;
            b.streak = if same { b.streak + 1 } else { 1 };
            b.worker = Some(id);
            b.wages += wage;
            b.shifts += 1;
            b.last = d;
            b.target = target;
            b.audience = audience;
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
        boost: bool,
        c: &Villages,
        audience: &mut Option<[u32; 2]>,
    ) -> Option<(usize, u32)> {
        let bonus = if boost { EXTRA[n] } else { 0 };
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
                let gain = gain + bonus;
                p.stock[out] += gain;
                Some((k, gain))
            }
            // Deliver one or two units to the port with the greatest deficit.
            2 | 7 | 13 | 19 => {
                if !p.route || self.era.blockaded(k) {
                    return None;
                }
                let raw = n / 6;
                // Fitted medicine baskets anticipate clinic demand without
                // drawing the sender below its own treatment target.
                let goal = |j: usize| {
                    if n == 13 && boost {
                        clinic_target(&towns[j], &ports[j])
                    } else {
                        floor(towns[j].residents, raw)
                    }
                };
                let deficit = |j: usize| goal(j).saturating_sub(ports[j].stock[raw]);
                let spare = ports[k].stock[raw].saturating_sub(goal(k));
                if spare == 0 {
                    return None;
                }
                let h = (0..5)
                    .filter(|&h| {
                        h != k && ports[h].route && !self.era.blockaded(h) && deficit(h) > 0
                    })
                    .max_by_key(|&h| deficit(h))?;
                let load = (1 + bonus).min(deficit(h)).min(spare);
                ports[h].stock[raw] += load;
                Some((h, load))
            }
            3 | 9 | 15 => {
                let limit = match n {
                    3 if boost && (p.patients > 0 || t.residents >= 48) => 84,
                    3 => 65,
                    9 => 85,
                    _ => 95,
                };
                if t.health >= limit {
                    return None;
                }
                let gain = (100 - t.health).min((BASE[n] + bonus) as i32);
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
                let gain = (20 + bonus).min((100 - *stat) as u32);
                *stat += gain as i32;
                Some((i, gain))
            }
            5 | 11 | 17 => {
                if day % [2, 3, 5][n / 6] != 0 {
                    return None;
                }
                let limit = match n {
                    5 => 0,
                    11 => 30,
                    _ => 60,
                };
                let gain = BASE[n] + bonus;
                if p.trust < limit {
                    p.goodwill(gain as i32);
                } else if boost {
                    // A reconciliatory meal, a children's show or a ritual for
                    // estranged neighbors improves one side of a real tie.
                    let pair = self
                        .ties
                        .iter_mut()
                        .filter(|e| {
                            let a = &c.residents[e.a];
                            let b = &c.residents[e.b];
                            !a.dead
                                && !b.dead
                                && a.home == k
                                && b.home == k
                                && match n {
                                    5 => e.trust[0].min(e.trust[1]) < 0,
                                    11 => e.trust[0].min(e.trust[1]) < 5,
                                    _ => e.trust[0].min(e.trust[1]) < 8,
                                }
                        })
                        .min_by_key(|e| e.trust[0].min(e.trust[1]))?;
                    let idx = usize::from(pair.trust[0] > pair.trust[1]);
                    pair.trust[idx] += gain as i16;
                    let ids = [self.memorial.number(pair.a), self.memorial.number(pair.b)];
                    *audience = Some([ids[idx], ids[1 - idx]]);
                } else {
                    return None;
                }
                Some((k, gain))
            }
            8 if !p.route && !self.era.blockaded(k) => {
                p.route = true;
                Some((k, 1))
            }
            10 if p.patients >= 3 => Some((k, p.treat(1 + bonus))),
            16 if p.patients > 0 => Some((k, p.treat(2 + bonus))),
            20 if self.era.quest.scouting[k] < 2 && self.era.quest.party.is_none() => {
                self.era.quest.scouting[k] += 1 + bonus;
                Some((k, 1 + bonus))
            }
            21 if self.offices[k].intermediate < 2 => {
                let o = &mut self.offices[k];
                o.made += 1 + bonus;
                o.intermediate += 1 + bonus;
                Some((k, 1 + bonus))
            }
            22 if p.stock[1] < 8 => {
                p.stock[1] += 2 + bonus;
                Some((k, 2 + bonus))
            }
            23 if p.stock[2] < if boost { clinic_target(t, p) } else { 6 } => {
                p.stock[2] += 2 + bonus;
                Some((k, 2 + bonus))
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
        for fitted in [false, true] {
            let version = if fitted { 38 } else { 28 };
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
                assert!(!s.fit_order(0, n, 1, 0, p));
                s.era.day = 30;
                if fitted {
                    let before = p.stock;
                    assert!(!s.fit_order(0, n, 2, 0, p));
                    assert!(s.fit_order(0, n, 1, 0, p));
                    assert!(!s.fit_order(0, n, 1, 0, p));
                    assert!(!s.fit_order(0, n, 1, 1, p));
                    let [w, m] = price(n);
                    assert_eq!(p.stock, [40, before[1] - w, 40, before[3] - m, 0]);
                }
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
                let mut debit = 1u32;
                if fitted {
                    let a = b.tool.as_ref().unwrap();
                    assert_eq!(
                        (a.used, a.last, a.gain, a.left()),
                        (1, 30, EXTRA[n], LIFE - 1),
                        "tool {n}"
                    );
                    if matches!(n, 2 | 7 | 13 | 19) {
                        debit = 2
                    }
                    if n == 8 {
                        debit = 0
                    }
                    assert_eq!(b.amount, BASE[n] + if n == 8 { 0 } else { EXTRA[n] });
                } else {
                    assert_eq!(b.amount, BASE[n]);
                }
                assert_eq!(p.stock[raw], before - debit);
                assert_eq!(p.spent[raw], spent + u64::from(debit));
                match n {
                    0 | 1 | 6 | 12 | 18 | 22 | 23 => {
                        assert_eq!(p.stock[output.unwrap()], 1 + b.amount)
                    }
                    2 | 7 | 13 | 19 => assert_eq!(v.ports[1].stock[raw], b.amount),
                    3 | 9 | 15 => assert_eq!(l.towns[0].health, 50 + b.amount as i32),
                    4 => assert_eq!(s.heroes[0].agent.energy, 20 + b.amount as i32),
                    14 => assert_eq!(s.heroes[0].agent.hp, 20 + b.amount as i32),
                    5 | 11 | 17 => assert_eq!(p.trust, -10 + b.amount as i32),
                    8 => assert!(p.route),
                    10 | 16 => assert_eq!(p.patients, 4 - b.amount),
                    20 => assert_eq!(s.era.quest.scouting[0], b.amount),
                    21 => assert_eq!(
                        (s.offices[0].made, s.offices[0].intermediate),
                        (b.amount, b.amount)
                    ),
                    _ => unreachable!(),
                }
                assert!(s.valid_shops(c, version));
                assert!(!s.valid_shops(c, version - 1));
                assert!(s.guild_order(0, n, 1, false, &mut v.ports[0]));
                assert!(!s.guild_order(0, n, 1, true, &mut v.ports[0]));
                s.era.day += 1;
                s.shifts(c, &mut l.towns, &mut v.ports);
                assert_eq!(v.ports[0].cash, 99);
                assert!(s.valid_shops(c, version));
                assert!(s.guild_order(0, n, 2, true, &mut v.ports[0]));
                assert!(s.valid_shops(c, version));
                s.guild[0].wages = 2;
                assert!(!s.valid_shops(c, version));
            }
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

#[cfg(test)]
#[test]
fn fit_saves_charges_at_low_demand_and_refitting_cannot_replay() {
    let mut g = super::tests::world(741);
    let v = g.voyage.as_mut().unwrap();
    let l = v.living.as_mut().unwrap();
    let c = l.villages.as_mut().unwrap();
    let mut s = c.society.take().unwrap();
    let p = &mut v.ports[0];
    p.stock = [30; 5];
    assert!(s.guild_order(0, 16, 0, true, p));
    let r = &mut c.residents[0];
    r.job = 2;
    r.experience = 10;
    r.age = 32;
    s.era.day = 3;
    p.stock[3] = 4;
    let prior = p.spent;
    assert!(!s.fit_order(0, 16, 1, 0, p));
    assert_eq!(prior, p.spent);
    p.stock[3] = 12;
    assert!(s.fit_order(0, 16, 1, 0, p));
    for d in 3..=11 {
        s.era.day = d;
        let cases = match d {
            3 => 0,
            4 => 2,
            _ => 3,
        };
        v.ports[0].patients = cases;
        s.shifts(c, &mut l.towns, &mut v.ports);
        let a = s.guild[0].tool.as_ref().unwrap();
        let used = d.saturating_sub(4).min(LIFE);
        assert_eq!(a.used, used);
        assert_eq!(a.gain, used);
        assert_eq!(v.ports[0].patients, u32::from(d == 11));
        assert!(s.valid_shops(c, 38));
    }
    assert!(!s.fit_order(0, 16, 1, 0, &mut v.ports[0]));
    assert!(s.fit_order(0, 16, 1, 1, &mut v.ports[0]));
    assert!(!s.fit_order(0, 16, 1, 1, &mut v.ports[0]));
    assert!(s.valid_shops(c, 38));
    for (used, gain, batches, last) in [
        (0, 0, 2, 0),
        (6, 7, 2, 10),
        (7, 7, 2, 100),
        (6, 6, u32::MAX, 10),
    ] {
        let a = s.guild[0].tool.as_mut().unwrap();
        (a.used, a.gain, a.batches, a.last) = (used, gain, batches, last);
        assert!(!s.valid_shops(c, 38));
    }
}

#[cfg(test)]
#[test]
fn fitted_cultural_shops_mend_one_direction_and_name_the_pair() {
    for n in [5, 11, 17] {
        let mut g = super::tests::world(741);
        let v = g.voyage.as_mut().unwrap();
        let l = v.living.as_mut().unwrap();
        let c = l.villages.as_mut().unwrap();
        let mut s = c.society.take().unwrap();
        let p = &mut v.ports[0];
        p.trust = 95;
        p.stock = [40; 5];
        assert!(s.guild_order(0, n, 0, true, p));
        s.era.day = 30;
        assert!(s.fit_order(0, n, 1, 0, p));
        for r in &mut c.residents[..3] {
            r.home = 0;
            r.age = 23;
            r.job = n / 6;
            r.experience = 4
        }
        let pair = |b, trust| Tie {
            a: 0,
            b,
            trust,
            meetings: 2,
            last: 2,
            peace: 0,
        };
        s.ties = vec![pair(1, [0, 1]), pair(2, [2, -5])];
        s.shifts(c, &mut l.towns, &mut v.ports);
        assert_eq!(s.guild[0].audience, Some([2, 0]));
        assert_eq!(s.ties[0].trust, [0, 1]);
        assert_eq!(s.ties[1].trust, [2, -5 + (BASE[n] + EXTRA[n]) as i16]);
        assert_eq!(v.ports[0].trust, 95);
        assert!(s.valid_shops(c, 38));
        s.guild[0].audience = Some([0, 0]);
        assert!(!s.valid_shops(c, 38));
    }
}
