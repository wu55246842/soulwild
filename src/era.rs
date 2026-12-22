//! Long-running island history is counted in dawns, independent of the seasonal clock.
use super::*;
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Market {
    trips: u32,
    units: u32,
    costs: u64,
    receipts: u64,
    shortages: u32,
    #[serde(default)]
    pub(super) streak: u32,
    #[serde(default)]
    pub(super) relief: u32,
    #[serde(default)]
    previous: u32,
    price: u32,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Resolve {
    // Per-port signed experience and counts remain after the twelve-action diary rolls off.
    memory: [i32; 5],
    visits: [u32; 5],
    pub(super) focus: usize,
    pub(super) stage: usize,
    started: u32,
    completed: u32,
    pub(super) ambition: usize,
    goal: u32,
    progress: u32,
    honors: u32,
    pub(super) last_chat: u32,
    chat: Option<(usize, usize, usize)>,
    talks: u32,
    #[serde(default)]
    insight: Insight,
    changes: u32,
    losses: u32,
    pub(super) gear: u32,
    pub(super) xp: u32,
    pub(super) battles: u32,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Relation {
    pub(super) standing: i32,
    pub(super) truce: u32,
    pub(super) war: u32,
    pub(super) zone: usize,
    wars: u32,
    treaties: u32,
    aid: u32,
    pub(super) allied: bool,
}
impl Relation {
    pub(super) fn peace(&mut self) {
        self.war = 0;
        self.standing = 1;
        self.truce = 8;
        self.treaties += 1;
        self.allied = false;
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Era {
    pub(super) day: u32,
    deaths: u32,
    pub(super) deposited: u32,
    inherited: u32,
    unclaimed: u32,
    pub(super) market: [[Market; 4]; 5],
    #[serde(default)]
    festivals: [u32; 5],
    pub(super) relations: [Relation; 3],
    #[serde(default)]
    pub(super) charters: charters::Charters,
    pub(super) control: [Option<usize>; 5],
    captures: u32,
    pub(super) quest: quest::Quest,
}
impl Era {
    pub(super) fn blockaded(&self, k: usize) -> bool {
        self.relations.iter().any(|r| r.war > 0 && r.zone == k)
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Insight {
    // Only firsthand sales can corroborate a peer's market assessment.
    reports: [Option<(usize, bool, u32)>; 5],
    credit: [i8; 9],
    checked: u32,
    correct: u32,
    decision: u8,
    last_check: Option<(usize, usize, bool, u32)>,
}
impl Insight {
    fn valid(&self, i: usize, len: usize, day: u32) -> bool {
        self.decision <= 4
            && self.correct <= self.checked
            && self.credit.iter().all(|v| v.unsigned_abs() <= 4)
            && self
                .reports
                .iter()
                .flatten()
                .all(|&(j, _, d)| j < len && i != j && d <= day)
            && self
                .last_check
                .map_or(true, |(j, k, _, d)| j < len && i != j && k < 5 && d <= day)
    }
}
impl Resolve {
    pub(super) fn reconsider(&mut self) {
        self.goal = 0;
        self.progress = 0;
        self.started = 0;
        self.stage = 0;
    }
    pub(super) fn preference(&self, k: usize) -> u32 {
        (10 + self.memory[k] / 2) as u32
            + u32::from(self.focus == k) * if self.stage == 1 { 24 } else { 6 }
    }
    pub(super) fn record(&mut self, day: u32, k: usize, kind: usize, value: u32) {
        self.visits[k] = self.visits[k].saturating_add(1);
        let change = if value > 0 {
            3
        } else if kind == 0 {
            -4
        } else {
            0
        };
        self.memory[k] = (self.memory[k] + change).clamp(-20, 20);
        if kind == 0 {
            if let Some((peer, positive, heard)) = self.insight.reports[k].take() {
                if day.saturating_sub(heard) < 5 {
                    let match_sale = (value > 0) == positive;
                    let credit = &mut self.insight.credit[peer];
                    *credit = (*credit + if match_sale { 1 } else { -1 }).clamp(-4, 4);
                    self.insight.checked = self.insight.checked.saturating_add(1);
                    self.insight.correct =
                        self.insight.correct.saturating_add(u32::from(match_sale));
                    self.insight.last_check = Some((peer, k, match_sale, day));
                }
            }
        }
        if change < 0 {
            self.losses += 1;
        }
        if self.stage == 0 && kind != 0 {
            self.stage = 1;
        }
        if self.stage == 1 && kind == 0 && k == self.focus && value > 0 {
            self.stage = 2;
            self.completed += 1;
            self.started = day;
        }
    }
    pub(super) fn talk(&mut self, b: &mut Self, i: usize, j: usize, day: u32) {
        let (x, y) = (self.focus, b.focus);
        let (a1, b1) = (self.memory[x], b.memory[y]);
        for (person, peer, k, signal) in [(self, j, y, b1), (b, i, x, a1)] {
            person.last_chat = day;
            person.talks += 1;
            person.chat = Some((
                peer,
                k,
                if signal < 0 {
                    0
                } else if signal > 0 {
                    2
                } else {
                    1
                },
            ));
            let belief = &mut person.insight;
            if signal == 0 {
                belief.decision = 0;
                continue;
            }
            belief.reports[k] = Some((peer, signal > 0, day));
            let weight = (2 + i32::from(belief.credit[peer])).clamp(0, 4);
            if weight == 0 {
                belief.decision = 1;
            } else if person.memory[k] * signal.signum() <= -10 && weight <= 2 {
                belief.decision = 2;
            } else {
                person.memory[k] = (person.memory[k] + signal.signum() * weight).clamp(-20, 20);
                belief.decision = 3;
                if signal > 0 && person.stage == 0 {
                    person.focus = k;
                    belief.decision = 4;
                }
            }
        }
    }
}
impl Society {
    pub(in crate::living::village) fn receipt(
        &mut self,
        k: usize,
        n: usize,
        qty: u32,
        cost: u32,
        net: u32,
    ) {
        let m = &mut self.era.market[k][n];
        m.trips += 1;
        m.units += qty;
        m.costs += u64::from(cost);
        m.receipts += u64::from(net);
    }
    pub(in crate::living::village) fn initialize_ages(&self, c: &mut Villages, seed: u32) {
        for (i, r) in c.residents.iter_mut().enumerate() {
            r.age = r.child.unwrap_or(18 + hash(seed ^ i as u32) % 21);
        }
    }
    pub(super) fn milestone(&mut self, i: usize, kind: usize, other: usize) {
        let rows = &mut self.citizens[i].milestones;
        if rows.len() >= 12 {
            rows.remove(0);
        }
        rows.push((self.era.day, kind, other));
    }
    pub(super) fn generation(
        &mut self,
        c: &mut Villages,
        towns: &mut [Town; 5],
        ports: &mut [Port; 5],
        seed: u32,
    ) {
        self.era.day += 1;
        let d = self.era.day;
        for i in 0..c.residents.len() {
            let r = &mut c.residents[i];
            if r.dead {
                continue;
            }
            let serial = self.memorial.number(i);
            if r.child.is_none() && (d + serial) % 2 != 0 {
                continue;
            }
            r.age += 1;
            let k = r.home;
            if r.age == 64 {
                self.milestone(i, 5, i);
            }
            // The port pays a named worker from its own receipts, once per rotation.
            if (18..64).contains(&r.age) && (d + serial) % 7 == 0 && ports[k].cash > 18 {
                ports[k].cash -= 1;
                self.citizens[i].purse += 1;
                self.era.deposited += 1;
            }
            if r.age < 82 + hash(seed.wrapping_add(serial)) % 19
                || towns[k].residents <= 6
                || c.residents
                    .iter()
                    .filter(|r| r.home == k && !r.dead && r.child.is_none())
                    .count()
                    <= 2
            {
                continue;
            }
            let estate = self.citizens[i].purse;
            let heir = self.citizens[i].book.nominated.filter(|&j| !c.residents[j].dead).or_else(|| self
                .citizens
                .iter()
                .enumerate()
                .find(|(j, a)| !c.residents[*j].dead && a.parents.is_some_and(|p| p.contains(&i)))
                .map(|(j, _)| j))
                .or_else(|| self.citizens[i].partner.filter(|&j| !c.residents[j].dead));
            if let Some(j) = heir {
                self.citizens[j].purse += estate;
                self.citizens[j].received += estate;
                self.era.inherited += estate;
                self.milestone(j, 6, i);
            } else {
                ports[k].cash += estate;
                self.era.unclaimed += estate;
            }
            self.citizens[i].purse = 0;
            self.citizens[i].legacy = Some((heir, estate, d));
            self.milestone(i, 7, heir.unwrap_or(i));
            if let Some(j) = c.residents[i].friend.take() {
                c.residents[j].friend = None;
                c.residents[j].rapport = 0;
            }
            c.residents[i].rapport = 0;
            c.residents[i].dead = true;
            self.ties.retain(|p| p.a != i && p.b != i);
            self.era.deaths += 1;
            towns[k].residents -= 1;
        }
    }
    pub(super) fn think(&mut self, ports: &[Port; 5], _t: u64) {
        let day = self.era.day;
        for (k, p) in ports.iter().enumerate() {
            for (n, m) in self.era.market[k].iter_mut().enumerate() {
                if p.stock[n] < [9, 5, 5, 4][n] {
                    m.shortages += 1;
                    m.streak += 1;
                } else {
                    m.streak = 0;
                }
                m.previous = m.price;
                m.price = p.quote[n];
            }
        }
        for h in &mut self.heroes {
            let b = &mut h.brain;
            // A lifetime ambition advances on actual income, service or exploration.
            let records = [h.earnings, h.service.iter().sum::<u32>(), b.xp, b.completed];
            let steps = [80, 25, 12, 5];
            if b.goal == 0 || records[b.ambition] >= b.goal {
                if b.goal != 0 {
                    b.honors += 1;
                }
                b.ambition = if b.goal == 0 {
                    match h.purpose {
                        0 | 3 => 2,
                        1 => 0,
                        5 | 8 => 1,
                        _ => 3,
                    }
                } else if h.agent.hp < 50 {
                    1
                } else {
                    (b.ambition + 1) % 4
                };
                b.goal = records[b.ambition] + steps[b.ambition];
            }
            b.progress = records[b.ambition];
            if b.started == 0 || day >= b.started + 5 || b.stage == 2 {
                let n = match h.purpose {
                    5 | 8 => 2,
                    2 | 6 => 1,
                    7 => 3,
                    _ => 0,
                };
                b.focus = (0..5)
                    .filter(|&k| ports[k].route)
                    .max_by_key(|&k| {
                        let p = &ports[k];
                        (match b.ambition {
                            0 => p.cash.min(200) as i32 / 12,
                            1 => p.patients as i32 * 5,
                            2 => 12 - (b.visits[k].min(12) as i32),
                            _ => p.quote[n] as i32,
                        }) + p.quote[n] as i32 * 3
                            + b.memory[k] / 2
                            + if p.cash > 28 { 8 } else { 0 }
                            + if n == 2 { p.patients as i32 * 3 } else { 0 }
                            - (b.visits[k] / 3).min(10) as i32
                    })
                    .unwrap_or(h.home);
                b.started = day;
                b.stage = 0;
            }
            // Experiences shift temperament without replacing a player's long-term wish.
            if day % 7 == 0 {
                let temperament = if h.agent.hp < 48 {
                    0
                } else if h.aid > 0 && h.party == 0 {
                    3
                } else if b.losses > 2 && b.losses > b.completed {
                    0
                } else if b.completed > 0 && h.earnings > 20 {
                    4
                } else if b.battles > 0 {
                    1
                } else {
                    2
                };
                if h.agent.persona.soul != TRAITS[temperament] {
                    h.agent.persona.soul = TRAITS[temperament].into();
                    h.agent.mind.nature = h.agent.persona.soul.clone();
                    b.changes += 1;
                }
            }
        }
    }
    // Rotating port fairs use available surpluses. They never touch survival reserves.
    pub(super) fn fair(&mut self, ports: &mut [Port; 5], towns: &mut [Town; 5]) {
        if self.era.day % 3 != 0 {
            return;
        }
        let k = (self.era.day / 3 % 5) as usize;
        let p = &mut ports[k];
        if !self.offices[k].town || !p.route || p.stock[0] < 24 {
            return;
        }
        let mut spent = 0;
        let grain=(2*(1+towns[k].residents/8)).max(15);
        for (n, keep) in [grain, 9, 8, 6].into_iter().enumerate() {
            let qty = p.stock[n].saturating_sub(keep).min([30, 17, 15, 12][n]);
            p.stock[n] -= qty;
            p.spent[n] += u64::from(qty);
            spent += qty;
        }
        if spent==0{return}
        self.era.festivals[k] += 1;
        p.goodwill((spent / 12) as i32);
        towns[k].health = (towns[k].health + (spent / 8) as i32).min(100);
        p.reprice();
    }
    pub(super) fn council(&mut self, ports: &mut [Port; 5], seed: u32) {
        let d = self.era.day;
        for (k, o) in self.offices.iter().enumerate() {
            if o.town && self.era.control[k].is_none() {
                self.era.control[k] = Some(o.leader);
            }
        }
        let states = &mut self.era.charters;
        states.borders(self.era.control, d);
        for (j, (a, b)) in charters::PAIRS.into_iter().enumerate() {
            let r = &mut self.era.relations[j];
            if r.truce > 0 {
                r.truce -= 1;
                continue;
            }
            if states.pact(j,d) {
                if d % 3 == 0 {
                    let transfer = states.convoy(j,d,ports);
                    if transfer > 0 {
                        r.aid += transfer;
                        r.standing = (r.standing + 1).min(8);
                        r.allied = r.standing >= 4;
                    }
                }
                continue;
            }
            let base = |party| {
                self.offices
                    .iter()
                    .position(|o| o.town && o.leader == party)
                    .or_else(|| {
                        self.heroes
                            .iter()
                            .find(|h| h.party == party)
                            .map(|h| h.home)
                    })
            };
            let (Some(x), Some(y)) = (base(a), base(b)) else {
                continue;
            };
            if r.war > 0 {
                let k = r.zone;
                r.war -= 1;
                if ports[k].stock[3] > 3 {
                    ports[k].stock[3] -= 1;
                    ports[k].spent[3] += 1;
                }
                if r.war == 0 {
                    let strength = |p: usize| {
                        self.heroes
                            .iter()
                            .filter(|h| h.party == p)
                            .map(|h| h.service[k].min(20) + h.brain.gear * 3 + 1)
                            .sum::<u32>()
                            + u32::from(self.offices[k].leader == p) * 5
                            + states.strength(j,p)
                    };
                    let power=[strength(a),strength(b)];
                    let victor = if power[0] > power[1] { a } else { b };
                    states.conclude(d,j,k,Some(victor),Some(power));
                    if self.era.control[k] != Some(victor) {
                        self.era.captures += 1;
                    }
                    self.era.control[k] = Some(victor);
                    r.peace();
                }
                continue;
            }
            if d % 3 != 0 || x == y {
                continue;
            }
            // Compete for the scarcest shared input, or send real surplus to an ally.
            let n = (0..4)
                .min_by_key(|&n| ports[x].stock[n] + ports[y].stock[n])
                .unwrap();
            let (src, dst) = if ports[x].stock[n] > ports[y].stock[n] {
                (x, y)
            } else {
                (y, x)
            };
            r.zone = dst;
            let scarce = ports[src].stock[n] < [18, 11, 10, 9][n];
            let dispute = scarce || hash(seed ^ (d / 3 + 31 * j as u32)) % 5 < 2;
            if !dispute
                && ports[src].stock[n] > ports[dst].stock[n] + 2
                && ports[src].route
                && ports[dst].route
            {
                let count = if r.allied { 2 } else { 1 };
                ports[src].stock[n] -= count;
                ports[dst].stock[n] += count;
                states.report(d,j,dst,0,Some(src),None,Some(n),None);
                r.aid += count;
                r.standing += 2;
            } else if dispute {
                states.report(d,j,dst,if scarce {1} else {2},Some(src),None,Some(n),None);
                r.standing -= if scarce { 3 } else { 2 };
            } else {
                r.standing += 1;
            }
            r.standing = r.standing.clamp(-8, 8);
            r.allied = r.standing >= 4;
            if r.standing <= -4 {
                r.war = 4;
                r.wars += 1;
                states.report(d,j,dst,3,Some(src),None,Some(n),None);
            }
        }
        states.borders(self.era.control, d);
    }
}

impl Society {
    pub(super) fn validate_era(&self, c: &Villages, g: &Game) -> bool {
        let e = &self.era;
        if e.festivals.iter().any(|&n| n > e.day)
            || e.day > 10_000_000
            || e.deaths as usize != c.residents.len() - c.living_count() + self.memorial.count as usize
            || e.captures > 10_000_000
            || !e.charters.valid(e)
            || e.control.iter().flatten().any(|&p| p >= 3)
            || e.relations.iter().any(|r| {
                r.zone >= 5
                    || r.truce > 8
                    || r.war > 4
                    || (r.war > 0 && r.truce > 0)
                    || !(-8..=8).contains(&r.standing)
                    || r.allied != (r.standing >= 4)
                    || r.wars > 10_000_000
                    || r.treaties > 10_000_000
                    || r.aid > 100_000_000
            })
            || e.market.iter().flatten().any(|m| {
                m.trips > 100_000_000
                    || m.units < m.trips
                    || m.units > 5 * m.trips
                    || m.costs > u64::from(m.units) * 13
                    || m.receipts > u64::from(m.units) * 17
                    || m.price > 36
                    || m.previous > 36
                    || m.streak > m.shortages
                    || m.relief > e.day
                    || m.shortages > e.day
            })
            || !e.quest.valid(&self.heroes, e.day, g)
        {
            return false;
        }
        let mut claims = vec![0u64; c.residents.len()];
        let mut savings = 0u64;
        let mut commons = u64::from(self.memorial.returned);
        for (i, a) in self.citizens.iter().enumerate() {
            let r = &c.residents[i];
            if r.age > 20_000_000
                || r.child != ((r.age < 18).then_some(r.age))
                || r.dead != a.legacy.is_some()
                || !a.book.valid(i,&self.citizens,&c.residents,e.day)
                || a.book.former_tutor.is_some_and(|id| !self.memorial.retired(id))
                || a.milestones.len() > 12
                || a.milestones
                    .iter()
                    .any(|&(d, k, j)| d > e.day || k >= 8 || j >= c.residents.len())
            {
                return false;
            }
            savings += u64::from(a.purse);
            if let Some((heir, gold, d)) = a.legacy {
                if d > e.day || d == 0 || r.age < 82 || a.purse != 0 || r.friend.is_some() {
                    return false;
                }
                if let Some(j) = heir {
                    if j >= c.residents.len()
                        || j == i
                        || (a.partner != Some(j)
                            && !self.citizens[j].parents.is_some_and(|p| p.contains(&i)))
                        || self.citizens[j]
                            .legacy
                            .is_some_and(|(_, _, later)| later < d)
                    {
                        return false;
                    }
                    claims[j] += u64::from(gold);
                } else {
                    commons += u64::from(gold);
                }
            }
        }
        if claims.iter().sum::<u64>()+u64::from(self.memorial.inherited) != u64::from(e.inherited)
            || commons != u64::from(e.unclaimed)
            || savings + commons != u64::from(e.deposited)
            || self
                .citizens
                .iter()
                .enumerate()
                .any(|(i, a)| u64::from(a.received) != claims[i])
        {
            return false;
        }
        self.heroes.iter().enumerate().all(|(i, h)| {
            let b = &h.brain;
            b.insight.valid(i, self.heroes.len(), e.day)
                && b.ambition < 4
                && b.honors <= e.day
                && b.goal <= 600_000_000
                && b.progress <= 600_000_000
                && b.memory.iter().all(|v| v.unsigned_abs() <= 20)
                && b.focus < 5
                && b.stage < 3
                && b.started <= e.day
                && b.last_chat <= e.day
                && b.chat.map_or(true, |(peer, k, t)| {
                    peer != i && peer < self.heroes.len() && k < 5 && t < 3
                })
                && [b.changes, b.talks, b.losses, b.completed, b.battles, b.xp]
                    .iter()
                    .all(|&n| n <= 100_000_000)
                && b.gear == (b.xp / 4).min(6)
                && b.xp <= 6 * b.battles
        })
    }
}

#[cfg(test)]
mod reflection_tests {
    use super::*;
    #[test]
    fn peers_can_be_wrong_and_recover() {
        let mut a = Resolve::default();
        let mut b = Resolve::default();
        b.focus = 3;
        b.memory[3] = 8;
        for d in 1..=2 {
            a.talk(&mut b, 0, 1, d);
            a.record(d, 3, 0, 0);
        }
        assert_eq!(a.insight.credit[1], -2);
        a.talk(&mut b, 0, 1, 3);
        assert_eq!(a.insight.decision, 1);
        a.record(3, 3, 0, 1);
        assert_eq!(a.insight.credit[1], -1);
        a.record(3, 3, 0, 1);
        assert_eq!(a.insight.checked, 3);
        a.talk(&mut b, 0, 1, 4);
        a.record(9, 3, 0, 1);
        assert_eq!(a.insight.checked, 3);
        assert!(a.insight.valid(0, 2, 9));
        assert!(!a.insight.valid(0, 1, 9));
    }
}
