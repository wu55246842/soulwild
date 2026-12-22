//! Local public stores. Assemble one unit from surplus, keep it until a real need,
//! consume at most one per dawn. Each product has a distinct trigger and target.
use super::*;
use crate::living::ecology::Habitat;

const COUNT: usize = 32;
const PLOTS: usize = 8;
const LIMIT: u32 = 4;
// Primary and secondary ingredients. Equal indices mean two units of that ingredient.
const RECIPE: [[usize; 2]; COUNT] = [
    [0, 0],
    [1, 1],
    [2, 2],
    [3, 3],
    [0, 1],
    [2, 3],
    [0, 3],
    [1, 3],
    [0, 2],
    [1, 2],
    [0, 2],
    [0, 1],
    [0, 0],
    [1, 2],
    [0, 1],
    [0, 3],
    [0, 2],
    [2, 3],
    [1, 3],
    [1, 2],
    [0, 0],
    [1, 2],
    [1, 1],
    [0, 1],
    [0, 1],
    [0, 2],
    [1, 3],
    [1, 2],
    [0, 0],
    [0, 3],
    [2, 3],
    [1, 3],
];
fn plan(n: usize) -> [u32; 5] {
    let [a, b] = RECIPE[n];
    [
        2 + (n % 4) as u32,
        1 + (n / 8 % 2) as u32,
        2 + (n % 2) as u32,
        a as u32,
        b as u32,
    ]
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Depot {
    k: usize,
    site: usize,
    start: u32,
    revision: u32,
    // 0 automatic, 1 stock only, 2 release only, 3 closed.
    mode: u8,
    made: u32,
    gifts: u32,
    used: u32,
    last: u32,
    amount: u32,
    // 0 under construction, 1 empty, 2 short of raw goods, 3 stocked,
    // 4 released, 5 closed, 6 delivered this dawn, 7 reserve on hand.
    status: u8,
}
impl Depot {
    fn new(k: usize, site: usize, start: u32) -> Self {
        Self {
            k,
            site,
            start,
            revision: 1,
            mode: 0,
            made: 0,
            gifts: 0,
            used: 0,
            last: 0,
            amount: 0,
            status: 0,
        }
    }
    fn ready(&self) -> u32 {
        self.start + plan(self.site)[2]
    }
    pub(super) fn matches_report(&self, k: usize, site: usize, d: u32, count: u32) -> bool {
        self.site == site
            && self.k == k
            && self.ready() <= d
            && self.last >= d
            && self.used >= count
    }
    pub(super) fn available(&self, k: usize, site: usize, day: u32) -> bool {
        self.k == k
            && self.site == site
            && self.mode % 2 == 0
            && self.ready() <= day
            && self.stock() > 0
            && self.last != day
    }
    pub(super) fn deploy(&mut self, day: u32, amount: u32) {
        self.used += 1;
        self.last = day;
        self.amount = amount;
        self.status = 4;
    }
    fn stock(&self) -> u32 {
        self.made + self.gifts - self.used
    }
    fn fill(&mut self, p: &mut Port, pop: u32) -> bool {
        let mut cost = [0u32; 4];
        for n in RECIPE[self.site] {
            cost[n] += 1
        }
        let floor = [(2 * (1 + pop / 8)).max(18), 9, 9, 6];
        if (0..4).any(|n| cost[n] > 0 && p.stock[n] < floor[n] + cost[n]) {
            return false;
        }
        for n in 0..4 {
            p.stock[n] -= cost[n];
            p.spent[n] += u64::from(cost[n]);
        }
        self.made += 1;
        true
    }
}
impl Society {
    pub(in crate::living::village) fn reserve_plans(&self) -> Vec<[u32; 5]> {
        (0..COUNT).map(plan).collect()
    }
    pub(super) fn reserve_order(
        &mut self,
        k: usize,
        site: usize,
        revision: u32,
        mode: u8,
        p: &mut Port,
    ) -> bool {
        if k >= 5 || site >= COUNT || mode > 3 || revision >= 10_000_000 {
            return false;
        }
        let d = self.era.day;
        if let Some(b) = self.stores.iter_mut().find(|b| b.k == k && b.site == site) {
            if revision != b.revision || mode == b.mode || d < b.ready() {
                return false;
            }
            b.mode = mode;
            b.revision += 1;
            b.status = if mode == 3 {
                5
            } else if b.stock() == 0 {
                1
            } else {
                7
            };
            return true;
        }
        let [wood, ore, ..] = plan(site);
        if revision != 0
            || mode != 0
            || p.stock[1] < wood
            || p.stock[3] < ore
            || self.stores.iter().filter(|b| b.k == k).count() >= PLOTS
            || self.stores.iter().any(|b| b.k == k && d < b.ready())
        {
            return false;
        }
        p.stock[1] -= wood;
        p.stock[3] -= ore;
        p.spent[1] += u64::from(wood);
        p.spent[3] += u64::from(ore);
        self.stores.push(Depot::new(k, site, d));
        true
    }
    pub(super) fn valid_reserves(&self, schema: u32) -> bool {
        let d = self.era.day;
        if self.stores.len() > 5 * PLOTS
            || (!self.stores.is_empty() && schema < 32)
            || d > 10_000_000
        {
            return false;
        }
        let gifts = self.stores.iter().map(|b| u64::from(b.gifts)).sum::<u64>();
        if gifts > self.mail.paid_count() {
            return false;
        }
        let mut seen = [0u32; 5];
        let mut ready = [0u32; 5];
        for b in &self.stores {
            if b.k >= 5
                || b.site >= COUNT
                || b.start > d
                || b.start < ready[b.k]
                || seen[b.k] & (1 << b.site) != 0
                || seen[b.k].count_ones() >= PLOTS as u32
                || !(1..=10_000_000).contains(&b.revision)
                || b.mode > 3
                || b.status > 7
                || b.status == 6
                || b.made > d
                || b.gifts > d
                || b.used > d
                || b.last > d
                || b.used > b.made + b.gifts
                || b.stock() > LIMIT
                || b.amount > 100
                || (b.last == 0) != (b.used == 0)
                || (b.amount == 0) != (b.used == 0)
                || (b.status == 0) != (b.ready() > d)
                || (b.mode == 3) != (b.status == 5)
                || (b.mode != 0 && b.revision == 1)
                || (b.status == 0 && (b.revision != 1 || b.stock() > 0 || b.used > 0))
                || (b.used > 0 && (b.last < b.ready() || b.used > b.last - b.ready() + 1))
                || b.made > (d + 1).saturating_sub(b.ready())
                || b.gifts > (d + 1).saturating_sub(b.ready())
                || b.made + b.gifts > (d + 1).saturating_sub(b.ready())
                || (b.gifts > 0 && !(16..=22).contains(&b.site))
                || (b.status == 4 && b.last != d)
                || (matches!(b.status, 3 | 7) && b.stock() == 0)
                || (b.status == 1 && b.stock() != 0)
            {
                return false;
            }
            seen[b.k] |= 1 << b.site;
            ready[b.k] = b.ready();
        }
        true
    }
    pub(super) fn received_gifts(&self, k: usize, site: usize) -> u32 {
        self.stores
            .iter()
            .find(|b| b.k == k && b.site == site)
            .map_or(0, |b| b.gifts)
    }
    pub(super) fn store_gift(&mut self, k: usize, e: usize) -> bool {
        if !(5..=11).contains(&e) {
            return false;
        }
        let Some(b) = self.stores.iter_mut().find(|b| {
            b.k == k
                && b.site == e + 11
                && b.mode < 2
                && b.ready() <= self.era.day
                && b.stock() < LIMIT
        }) else {
            return false;
        };
        b.gifts += 1;
        b.status = 6;
        true
    }
    pub(super) fn reserves(
        &mut self,
        c: &mut Villages,
        towns: &mut [Town; 5],
        ports: &mut [Port; 5],
        habitats: &mut [Habitat; 5],
        t: u64,
    ) {
        let mut stores = std::mem::take(&mut self.stores);
        let d = self.era.day;
        for i in 0..stores.len() {
            let ix = (i + d as usize) % stores.len();
            let b = &mut stores[ix];
            if d < b.ready() || b.mode == 3 || b.last == d {
                continue;
            }
            let k = b.k;
            let given = b.status == 6;
            b.status = if b.stock() == 0 { 1 } else { 7 };
            if b.mode != 1 && b.stock() > 0 {
                let amount = self.issue(b.site, k, c, towns, ports, &mut habitats[k], t);
                if amount > 0 {
                    b.deploy(d, amount);
                    continue;
                }
            }
            if given {
                b.status = 7;
                continue;
            }
            // Auto leaves the final slot available for delayed aid.
            let limit = LIMIT - u32::from(b.mode == 0 && (16..=22).contains(&b.site));
            if b.mode < 2 && b.stock() < limit {
                b.status = if b.fill(&mut ports[k], towns[k].residents) {
                    3
                } else {
                    2
                };
            }
        }
        self.stores = stores;
    }
    fn issue(
        &mut self,
        n: usize,
        k: usize,
        c: &mut Villages,
        towns: &mut [Town; 5],
        ports: &mut [Port; 5],
        h: &mut Habitat,
        t: u64,
    ) -> u32 {
        let p = &mut ports[k];
        let town = &mut towns[k];
        match n {
            0..=3 => {
                let limit = [(2 * (1 + town.residents / 8)).max(12), 5, 5, 4][n];
                if p.stock[n] >= limit {
                    return 0;
                }
                p.stock[n] += 2;
                2
            }
            4 if !p.route && !self.era.blockaded(k) => {
                p.route = true;
                self.offices[k].closed_days = 0;
                1
            }
            5 if p.patients >= 3 => p.treat(3),
            6 if crate::climate::at(t).index == 3 && town.health < 95 => {
                let gain = (100 - town.health).min(9);
                town.health += gain;
                gain as u32
            }
            7 if self.offices[k].intermediate == 0 => {
                self.offices[k].made += 1;
                self.offices[k].intermediate += 1;
                1
            }
            8..=13 => h.restore(n - 8, t),
            14 if h.aftermath(t) == 1 && p.stock[1] < 16 => {
                p.stock[1] += 3;
                3
            }
            15 if self.era.blockaded(k) && p.trust < 40 => {
                p.goodwill(3);
                3
            }
            16..=22 => {
                let e = n - 11;
                if self.capacity(e, k, c, town, p) == 0 {
                    return 0;
                }
                self.project(e, k, c, town, p).1
            }
            23 => {
                let Some(link) = self
                    .ties
                    .iter_mut()
                    .filter(|l| {
                        (c.residents[l.a].home == k || c.residents[l.b].home == k)
                            && l.trust.iter().any(|&v| v < 0)
                    })
                    .min_by_key(|l| l.trust[0] + l.trust[1])
                else {
                    return 0;
                };
                let mut gain = 0;
                for v in &mut link.trust {
                    if *v < 0 {
                        let a = 2.min(-*v);
                        *v += a;
                        gain += a as u32;
                    }
                }
                gain
            }
            24 => {
                let Some(i) = c.residents.iter().position(|r| {
                    r.home == k
                        && r.rapport < 8
                        && r.friend.is_some_and(|j| c.residents[j].home != k)
                }) else {
                    return 0;
                };
                let j = c.residents[i].friend.unwrap();
                c.residents[i].rapport += 1;
                c.residents[j].rapport += 1;
                1
            }
            25 => {
                let q = &self.era.quest;
                let Some((i, j)) = (0..self.heroes.len())
                    .flat_map(|i| (0..self.heroes.len()).map(move |j| (i, j)))
                    .filter(|&(i, j)| {
                        i != j
                            && self.heroes[i].home == k
                            && !q.on_team(i)
                            && !q.on_team(j)
                            && self.heroes[i].bonds[j + 3] < 12
                    })
                    .min_by_key(|&(i, j)| self.heroes[i].bonds[j + 3])
                else {
                    return 0;
                };
                self.heroes[i].bonds[j + 3] += 1;
                1
            }
            26 => {
                // A class for recent arrivals, up to four different occupations.
                let mut trained = [false; 4];
                for r in &mut c.residents {
                    if r.home == k
                        && !r.dead
                        && r.child.is_none()
                        && r.age < 64
                        && r.experience < 3
                        && !trained[r.job]
                    {
                        r.experience += 1;
                        trained[r.job] = true;
                    }
                }
                trained.iter().filter(|&&v| v).count() as u32
            }
            27 => {
                let mut gain = 0;
                for (i, a) in self.heroes.iter_mut().enumerate() {
                    if a.home == k
                        && a.brain.battles > 0
                        && !self.era.quest.on_team(i)
                        && a.agent.hp < 75
                    {
                        a.agent.hp += 10;
                        gain += 10;
                    }
                }
                gain
            }
            28 if p.stock[0] >= 18 && p.route && !self.era.blockaded(k) => {
                // Send the packed food to the most crowded hungry port without touching its cash.
                let Some(j) = (0..5)
                    .filter(|&j| {
                        j != k
                            && ports[j].route
                            && !self.era.blockaded(j)
                            && ports[j].stock[0] < (2 * (1 + towns[j].residents / 8)).max(12)
                    })
                    .max_by_key(|&j| towns[j].residents)
                else {
                    return 0;
                };
                ports[j].stock[0] += 2;
                2
            }
            29 if p.cash < 24 && self.offices[k].treasury >= 3 => {
                self.offices[k].treasury -= 3;
                self.offices[k].spent += 3;
                p.cash += 3;
                3
            }
            30 if town.residents >= 24 && p.patients >= 1 => {
                let gain = p.treat(1);
                let extra = 3.min(100 - town.health);
                town.health += extra;
                gain + extra as u32
            }
            31 if p.route && !self.era.blockaded(k) => {
                let Some(f) = self
                    .fleet
                    .iter_mut()
                    .filter(|f| f.from == k && f.eta > t + 30)
                    .max_by_key(|f| f.eta)
                else {
                    return 0;
                };
                f.eta -= 30;
                30
            }
            _ => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::world;
    use super::*;

    #[test]
    fn all_reserves_produce_and_respond_once() {
        let winter = (1..360)
            .map(|x| x * DAY)
            .find(|&t| crate::climate::at(t).index == 3)
            .unwrap();
        for n in 0..COUNT {
            let mut g = world(741);
            let mut v = g.voyage.take().unwrap();
            let l = v.living.as_mut().unwrap();
            let c = l.villages.as_mut().unwrap();
            let mut s = c.society.take().unwrap();
            g.tick = 4 * DAY;
            s.recruit(&g);
            let k = 0;
            let p = &mut v.ports[k];
            p.stock = [40; 5];
            assert!(s.reserve_order(k, n, 0, 0, p));
            assert!(!s.reserve_order(k, n, 1, 2, p));
            assert!(!s.reserve_order(k, (n + 1) % COUNT, 0, 0, p));
            let before = p.stock;
            s.era.day = 3;
            s.reserves(c, &mut l.towns, &mut v.ports, &mut l.habitats, 3 * DAY);
            let mut after = before;
            for slot in RECIPE[n] {
                after[slot] -= 1
            }
            assert_eq!(v.ports[k].stock, after, "recipe {n}");
            assert_eq!(s.stores[0].stock(), 1);
            assert!(s.valid_reserves(32) && !s.valid_reserves(31));
            let p = &mut v.ports[k];
            p.patients = 5;
            p.stock[0] = 36;
            p.cash = 5;
            p.trust = 0;
            l.towns[k].residents = 36;
            l.towns[k].health = 60;
            s.offices[k].treasury = 3;
            s.era.relations[0].zone = k;
            s.era.relations[0].war = if n == 15 { 2 } else { 0 };
            s.heroes[4].agent.hp = 64;
            s.heroes[4].brain.battles = 2;
            s.heroes[4].agent.energy = 34;
            match n {
                0..=3 => p.stock[n] = 1,
                4 => p.route = false,
                8..=14 => {
                    l.habitats[k]=serde_json::from_value(json!({"stock":[35,35,35,35,35],"takes":[0,0,0,0,0],"protected_until":0,"refuges":0,"events":1,"spared":0,"deer":3,"otters":3,"disturbance":{"kind":0,"day":winter/DAY,"loss":12}})).unwrap();
                    p.stock[1] = 9;
                }
                23 => s.ties.push(Tie {
                    a: 0,
                    b: 1,
                    trust: [-4, -2],
                    meetings: 2,
                    last: 0,
                    peace: 0,
                }),
                24 => {
                    c.residents[0].friend = Some(12);
                    c.residents[12].friend = Some(0);
                    c.residents[0].rapport = 1;
                    c.residents[12].rapport = 1;
                }
                28 => v.ports[1].stock[0] = 1,
                31 => s.fleet.push(Freight {
                    from: 0,
                    firm: 0,
                    start: winter,
                    eta: winter + 100,
                    ask: 3,
                    bid: 7,
                }),
                _ => {}
            }
            assert!(s.reserve_order(k, n, 1, 2, &mut v.ports[k]));
            assert!(!s.reserve_order(k, n, 1, 0, &mut v.ports[k]));
            s.era.day = 4;
            s.reserves(c, &mut l.towns, &mut v.ports, &mut l.habitats, winter);
            let b = &s.stores[0];
            assert_eq!((b.used, b.stock(), b.last), (1, 0, 4), "failed release {n}");
            assert!(b.amount > 0 && s.valid_reserves(32));
            s.era.day += 1;
            s.reserves(c, &mut l.towns, &mut v.ports, &mut l.habitats, winter + DAY);
            assert_eq!(s.stores[0].used, 1);
            assert!(s.valid_reserves(32));
            s.stores[0].used = 2;
            assert!(!s.valid_reserves(32));
        }
    }
    #[test]
    fn emergency_slot_is_reserved_only_in_auto() {
        let mut g = world(19);
        let v = g.voyage.as_mut().unwrap();
        let l = v.living.as_mut().unwrap();
        let c = l.villages.as_mut().unwrap();
        let mut s = c.society.take().unwrap();
        v.ports[0].stock = [50; 5];
        v.ports[0].patients = 0;
        assert!(s.reserve_order(0, 17, 0, 0, &mut v.ports[0]));
        for d in 1..10 {
            s.era.day = d;
            s.reserves(
                c,
                &mut l.towns,
                &mut v.ports,
                &mut l.habitats,
                u64::from(d) * DAY,
            );
        }
        assert_eq!(s.stores[0].stock(), 3);
        let mut saved = s.clone();
        assert!(s.store_gift(0, 6));
        assert!(!s.store_gift(0, 6));
        assert!(saved.reserve_order(0, 17, 1, 1, &mut v.ports[0]));
        saved.era.day = 10;
        saved.reserves(c, &mut l.towns, &mut v.ports, &mut l.habitats, 10 * DAY);
        assert_eq!(saved.stores[0].stock(), 4);
        assert!(!saved.store_gift(0, 6));
        assert!(saved.valid_reserves(32));
    }
    #[test]
    fn reserve_limits_and_mode_switch() {
        let mut g = world(19);
        let v = g.voyage.as_mut().unwrap();
        let l = v.living.as_mut().unwrap();
        let c = l.villages.as_mut().unwrap();
        let mut s = c.society.take().unwrap();
        v.ports[0].stock = [6, 65, 6, 50, 1];
        for n in 0..PLOTS {
            assert!(s.reserve_order(0, n, 0, 0, &mut v.ports[0]));
            for _ in 0..3 {
                s.era.day += 1;
                s.reserves(
                    c,
                    &mut l.towns,
                    &mut v.ports,
                    &mut l.habitats,
                    u64::from(s.era.day) * DAY,
                );
            }
            assert!(s.valid_reserves(32));
        }
        assert_eq!(s.stores[0].made, 0);
        assert_eq!(s.stores[1].stock(), 4);
        assert!(!s.reserve_order(0, 8, 0, 0, &mut v.ports[0]));
        assert!(s.reserve_order(0, 1, 1, 3, &mut v.ports[0]));
        assert!(s.reserve_order(0, 0, 1, 1, &mut v.ports[0]));
        v.ports[0].stock[0] = 20;
        for _ in 0..3 {
            s.era.day += 1;
            s.reserves(
                c,
                &mut l.towns,
                &mut v.ports,
                &mut l.habitats,
                u64::from(s.era.day) * DAY,
            );
        }
        let drawn = s
            .stores
            .iter()
            .map(|b| b.made * RECIPE[b.site].iter().filter(|&&i| i == 0).count() as u32)
            .sum::<u32>();
        assert_eq!(drawn, 2);
        assert_eq!(v.ports[0].stock[0], 18);
        for n in 2..PLOTS {
            assert!(s.reserve_order(0, n, 1, 3, &mut v.ports[0]));
        }
        let before = s.stores[0].stock();
        v.ports[0].stock[0] = 20;
        s.era.day += 1;
        s.reserves(
            c,
            &mut l.towns,
            &mut v.ports,
            &mut l.habitats,
            u64::from(s.era.day) * DAY,
        );
        assert_eq!(s.stores[0].stock(), before + 1);
        assert_eq!(v.ports[0].stock[0], 18);
        assert!(s.valid_reserves(32));
        s.stores.push(s.stores[0].clone());
        assert!(!s.valid_reserves(32));
    }
}
