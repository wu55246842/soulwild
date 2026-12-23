//! Stable display IDs survive compaction of archived families. No personal names
//! or gameplay effects are generated in the client save.
use super::*;
#[path = "municipal.rs"]
mod municipal;
fn full_control()->u8 {2}
#[path = "society.rs"]
mod society;
use crate::{voyage::Port, world::hash};

// Wood, ore, days. New construction uses local materials, never shared funds.
const COST: [(u32, u32, u64); 4] = [(4, 1, 2), (3, 1, 2), (3, 2, 3), (5, 2, 3)];
const LIMIT: [usize; 4] = [3, 1, 1, 1];

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Resident {
    home: usize,
    origin: usize,
    job: usize,
    experience: u32,
    since: u64,
    moves: u32,
    friend: Option<usize>,
    rapport: u8,
    clients: [u8; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    child: Option<u32>,
    #[serde(default)]
    age: u32,
    #[serde(default)]
    dead: bool,
}
impl Resident {
    fn new(k: usize, job: usize, t: u64) -> Self {
        Self {
            home: k,
            origin: k,
            job,
            experience: 0,
            since: t,
            moves: 0,
            friend: None,
            rapport: 0,
            clients: [0; 3],
            child: None,
            age: 18,
            dead: false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct SiteWork {
    plan: usize,
    start: u64,
    ready: u64,
    guided: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct District {
    #[serde(default)]
    wards: u8,
    built: [usize; 4],
    site: Option<SiteWork>,
    sent: u32,
    received: u32,
    arrivals: u32,
    exits: u32,
    newcomers: u32,
}
impl District {
    fn beds(&self) -> u32 {
        12 + 4 * self.built[0] as u32 + 12 * u32::from(self.wards)
    }
    fn start(&mut self, p: &mut Port, t: u64, plan: usize, guided: bool) -> bool {
        if plan >= 4 || self.site.is_some() || self.built[plan] >= LIMIT[plan] {
            return false;
        }
        let (wood, ore, days) = COST[plan];
        if p.stock[1] < wood || p.stock[3] < ore {
            return false;
        }
        p.stock[1] -= wood;
        p.stock[3] -= ore;
        p.spent[1] += u64::from(wood);
        p.spent[3] += u64::from(ore);
        self.site = Some(SiteWork {
            plan,
            start: t,
            ready: t.div_ceil(360) * 360 + days * 360,
            guided,
        });
        true
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Story {
    tick: u64,
    kind: u8,
    port: usize,
    detail: usize,
    person: Option<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Villages {
    #[serde(default="full_control")]
    mode:u8,
    #[serde(default)]
    expansion:bool,
    born: u64,
    residents: Vec<Resident>,
    districts: [District; 5],
    stories: Vec<Story>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    society: Option<society::Society>,
}
impl Villages {
    pub(super) fn pack_scout(&mut self,k:usize)->bool{
        self.society.as_mut().is_some_and(|s|s.provision_scout(k))
    }
    pub(super) fn autonomous(&self) -> bool {
        self.society.is_some()
    }
    pub(super) fn receipt(&mut self, k: usize, n: usize, qty: u32, cost: u32, net: u32) {
        if let Some(s) = &mut self.society {
            s.receipt(k, n, qty, cost, net)
        }
    }
    pub(super) fn upgrade_era(&mut self, seed: u32) {
        if let Some(s) = self.society.take() {
            s.initialize_ages(self, seed);
            self.society = Some(s);
        }
    }
    fn living_count(&self) -> usize {
        self.residents.iter().filter(|r| !r.dead).count()
    }
    fn new(towns: &[Town; 5], t: u64, seed: u32) -> Self {
        let mut residents = Vec::new();
        let mut districts: [District; 5] = Default::default();
        for (k, town) in towns.iter().enumerate() {
            // A village upgraded from the head-count model retains its occupied homes.
            districts[k].built[0] = town.residents.saturating_sub(12).div_ceil(4) as usize;
            for j in 0..town.residents {
                let job = ((j + hash(seed ^ k as u32) % 4) % 4) as usize;
                residents.push(Resident::new(k, job, t));
            }
        }
        Self {
            mode:full_control(),
            expansion:false,
            born: t,
            residents,
            districts,
            stories: vec![],
            society: None,
        }
    }
    pub(super) fn next_season(&self, towns: &mut [Town; 5], g: &Game) -> Self {
        let mut next = self.clone();
        next.born = 0;
        if let Some(s) = &mut next.society {
            s.inherit(g);
        }
        next.stories.clear();
        for (k, d) in next.districts.iter_mut().enumerate() {
            towns[k].residents = 0;
            *d = District {
                built: d.built,
                wards:d.wards,
                ..Default::default()
            };
        }
        for r in &mut next.residents {
            towns[r.home].residents += u32::from(!r.dead);
            r.since = 0;
            r.moves = 0;
        }
        next
    }
    fn record(&mut self, tick: u64, kind: u8, port: usize, detail: usize, person: Option<usize>) {
        if self.stories.len() == 48 {
            self.stories.remove(0);
        }
        self.stories.push(Story {
            tick,
            kind,
            port,
            detail,
            person,
        });
    }
    fn start(&mut self, k: usize, port: &mut Port, t: u64, plan: usize, guided: bool) -> bool {
        if !self.districts[k].start(port, t, plan, guided) {
            return false;
        }
        self.record(t, if guided { 1 } else { 0 }, k, plan, None);
        true
    }
    pub(super) fn delivery(&mut self, i: usize, k: usize, good: usize, t: u64) {
        let Some((n, r)) = self
            .residents
            .iter_mut()
            .enumerate()
            .filter(|(_, r)| {
                !r.dead && r.age < 64 && r.child.is_none() && r.home == k && r.job == good
            })
            .max_by_key(|(_, r)| (r.clients[i], r.experience))
        else {
            return;
        };
        r.clients[i] = (r.clients[i] + 1).min(10);
        if r.clients[i] == 3 {
            self.record(t, 8, k, i, Some(n));
        }
    }
    pub(super) fn contacts(&self, i: usize, k: usize) -> i32 {
        self.residents
            .iter()
            .filter(|r| !r.dead && r.home == k && r.clients[i] >= 3)
            .count()
            .min(3) as i32
            * 2
    }
    pub(super) fn work(&mut self, k: usize, p: &mut Port, t: u64) -> [u32; 4] {
        if self.districts[k]
            .site
            .as_ref()
            .is_some_and(|s| s.ready <= t)
        {
            let plan = self.districts[k].site.take().unwrap().plan;
            self.districts[k].built[plan] += 1;
            p.goodwill(2);
            self.record(t, 2, k, plan, None);
        }
        let mut labor = [0u32; 4];
        for r in self
            .residents
            .iter_mut()
            .filter(|r| !r.dead && r.age < 64 && r.home == k && r.child.is_none())
        {
            r.experience = r.experience.saturating_add(1);
            labor[r.job] += 1 + u32::from(r.experience >= 10);
        }
        let b = self.districts[k].built;
        // Fishing and medicine are staple occupations. Extra output requires
        // a worker, even when a field or herb garden has already been built.
        let mut out = labor.map(|n| (n / 4).min(3));
        if labor[0] > 0 {
            out[0] += 1 + 2 * b[1] as u32;
            // Additional docks let urban fishers land the catch beyond farm capacity.
            if self.districts[k].wards>0 {
                // Expanded docks run a second shift only when grain falls
                // below the reserve. Catch still scales with active workers.
                let shift=if p.stock[0]<24 && self.districts[k].wards>=4 {2}else{3};
                out[0]+=(labor[0]/shift).min(24);
            }
        }
        if labor[2] > 0 {
            out[2] += 2 * b[2] as u32;
        }
        if let Some(s) = &mut self.society {
            s.rotate(k, p, &mut out);
        }
        out
    }
    fn socialize(&mut self, t: u64) {
        for i in 0..self.residents.len() {
            let r = &self.residents[i];
            if r.dead {
                continue;
            }
            if let Some(j) = r.friend {
                if i > j || r.home != self.residents[j].home {
                    continue;
                }
                let n = (r.rapport + 1).min(10);
                let k = r.home;
                self.residents[i].rapport = n;
                self.residents[j].rapport = n;
                if n == 3 {
                    self.record(t, 3, k, j, Some(i));
                }
                if n >= 3
                    && self.residents[i].age < 64
                    && self.residents[j].age < 64
                    && self.residents[i].child.is_none()
                    && self.residents[j].child.is_none()
                    && self.residents[i].job == self.residents[j].job
                {
                    let (student, master) =
                        if self.residents[i].experience < self.residents[j].experience {
                            (i, j)
                        } else {
                            (j, i)
                        };
                    if self.residents[master].experience >= 10
                        && self.residents[student].experience < 10
                    {
                        self.residents[student].experience += 1;
                        if self.residents[student].experience == 10 {
                            self.record(t, 12, k, master, Some(student));
                        }
                    }
                }
            } else {
                // Apprentices prefer an experienced colleague. If none is available
                // a neighbor from another occupation can still become a friend.
                let k = r.home;
                let other = self
                    .residents
                    .iter()
                    .enumerate()
                    .filter(|(j, b)| {
                        *j != i
                            && !b.dead
                            && b.home == k
                            && b.friend.is_none()
                            && r.child.is_none() == b.child.is_none()
                    })
                    .max_by_key(|(_, b)| (b.job == r.job, b.experience))
                    .map(|(j, _)| j);
                if let Some(j) = other {
                    self.residents[i].friend = Some(j);
                    self.residents[j].friend = Some(i);
                    self.residents[i].rapport = 1;
                    self.residents[j].rapport = 1;
                }
            }
        }
    }
    fn relief(&mut self, towns: &mut [Town; 5], ports: &mut [Port; 5], t: u64) {
        // Each hall sends at most one parcel per dawn. One unit leaves the
        // sender's stock and reaches the other port, never a second ledger.
        for k in 0..5 {
            if self.districts[k].built[3] == 0 || !ports[k].route {
                continue;
            }
            for (i, r) in self.residents.iter().enumerate() {
                if r.home != k || r.rapport < 3 || r.child.is_some() {
                    continue;
                }
                let Some(j) = r.friend else {
                    continue;
                };
                let h = self.residents[j].home;
                if h == k || !ports[h].route {
                    continue;
                }
                let good = if ports[h].stock[0] < 12 && ports[k].stock[0] >= 18 {
                    0
                } else if (ports[h].patients >= 3 || ports[h].stock[2] < 8)
                    && ports[k].stock[2] >= 10
                {
                    2
                } else if ports[h].stock[1] < 7 && ports[k].stock[1] >= 12 {
                    1
                } else if ports[h].stock[3] < 5 && ports[k].stock[3] >= 9 {
                    3
                } else {
                    continue;
                };
                ports[k].stock[good] -= 1;
                ports[h].stock[good] += 1;
                if good == 2 && ports[h].patients > 0 {
                    ports[h].stock[2] -= 1;
                    ports[h].spent[2] += 1;
                    towns[h].consumed[2] += 1;
                    ports[h].treat(1);
                }
                self.districts[k].sent += 1;
                self.districts[h].received += 1;
                self.record(t, [6, 14, 7, 15][good], k, h, Some(i));
                break;
            }
        }
    }
    fn workers(&self, k: usize, job: usize) -> usize {
        self.residents
            .iter()
            .filter(|r| !r.dead && r.age < 64 && r.child.is_none() && r.home == k && r.job == job)
            .count()
    }
    fn can_move(&self, i: usize, h: usize, towns: &[Town; 5], ports: &[Port; 5], t: u64, counts:&[[usize;4];5]) -> bool {
        let r = &self.residents[i];
        let k = r.home;
        h != k
            && !r.dead
            && r.age < 64
            && r.child.is_none()
            && !self.society.as_ref().is_some_and(|s| s.settled(i))
            && t >= r.since + 3 * 360
            && towns[k].residents > 6
            && ports[k].route
            && ports[h].route
            && towns[h].residents < self.districts[h].beds()
            && ports[h].stock[0] >= 6
            && towns[h].health >= 40
            && counts[k][r.job] > 1
    }
    // Shared between the preview and the write path. The engine chooses
    // a specific reason to display when a resident declines.
    fn refusal(&self, i: usize, k: usize, towns: &[Town; 5], ports: &[Port; 5], t: u64, counts:&[[usize;4];5]) -> u8 {
        let r = &self.residents[i];
        if k == r.home {
            return 1;
        }
        if r.dead
            || r.age >= 64
            || r.child.is_some()
            || self.society.as_ref().is_some_and(|s| s.settled(i))
        {
            return 9;
        }
        if t < r.since + 1080 {
            return 2;
        }
        if !ports[k].route || !ports[r.home].route {
            return 3;
        }
        if towns[k].residents >= self.districts[k].beds() {
            return 4;
        }
        if ports[k].stock[0] < 6 || towns[k].health < 40 {
            return 5;
        }
        if !self.can_move(i, k, towns, ports, t,counts) {
            return 6;
        }
        let friend = r.friend.map(|j| self.residents[j].home);
        if r.rapport >= 3
            && friend == Some(r.home)
            && counts[k][r.job] >= counts[r.home][r.job]
            && towns[k].health < towns[r.home].health + 15
        {
            return 7;
        }
        if towns[k].health < towns[r.home].health - 10 && friend != Some(k) {
            return 8;
        }
        0
    }
    fn relocate(&mut self, i: usize, h: usize, towns: &mut [Town; 5], t: u64, why: u8) {
        let r = &mut self.residents[i];
        let k = r.home;
        r.home = h;
        r.moves += 1;
        r.since = t;
        towns[k].residents -= 1;
        towns[h].residents += 1;
        self.districts[k].exits += 1;
        self.districts[h].arrivals += 1;
        self.record(t, why, h, k, Some(i));
    }
    fn migrate(&mut self, towns: &mut [Town; 5], ports: &mut [Port; 5], t: u64, seed: u32) {
        let day = t / 360;
        // One voluntary crossing per day; the rotating start avoids a fixed
        // preference for the first name in the census.
        let len = self.residents.len();
        let counts=self.labor_counts();
        let start = hash(seed ^ day as u32) as usize % len;
        let mut best = None;
        let mut score = 0;
        for offset in 0..len {
            let i = (start + offset) % len;
            let r = &self.residents[i];
            let k = r.home;
            let close = r
                .friend
                .filter(|_| r.rapport >= 3)
                .map(|j| self.residents[j].home);
            for h in 0..5 {
                if !self.can_move(i, h, towns, ports, t,&counts) {
                    continue;
                }
                let gain = towns[h].health - towns[k].health;
                let jobs = counts[k][r.job] as i32 - counts[h][r.job] as i32;
                let reunion = close == Some(h);
                // A scarce local good can pay better even with the same headcount.
                let demand = towns[h].bids[r.job] as i32 - towns[k].bids[r.job] as i32;
                let shortage = ports[h].stock[r.job] < [16, 9, 9, 6][r.job]
                    && ports[k].stock[r.job] >= ports[h].stock[r.job] + 5
                    && demand > 0
                    && counts[h][r.job] < 6;
                // Do not chase tiny price fluctuations every three days.
                let placement = shortage && (r.moves == 0 || t >= r.since + 3600);
                let why = if reunion {
                    9
                } else if gain >= 22 {
                    4
                } else if placement {
                    13
                } else if jobs >= 2 {
                    10
                } else {
                    continue;
                };
                let value = gain
                    + jobs * 7
                    + if placement { 12 + demand * 5 } else { 0 }
                    + if reunion {
                        65
                    } else if close == Some(k) {
                        -10
                    } else {
                        0
                    };
                if value > score {
                    score = value;
                    best = Some((i, h, why));
                }
            }
        }
        if let Some((i, h, why)) = best {
            self.relocate(i, h, towns, t, why);
        }
        // External settlement is separate from internal moves. Each new
        // resident needs a free bed, food, an open route and a job.
        self.settle_wards(towns,ports,t);
        if (day % 2 != 0 && (self.society.is_none() || self.living_count() >= 80))
            || self.residents.len() >= municipal::HISTORY
            || self.living_count() >= if self.society.is_some() { 90 } else { 100 }
        {
            return;
        }
        let Some(k) = (0..5)
            .filter(|&k| {
                towns[k].health >= 60
                    && ports[k].route
                    && ports[k].stock[0] >= 12
                    && towns[k].residents < self.districts[k].beds()
            })
            .min_by_key(|&k| (towns[k].residents, std::cmp::Reverse(towns[k].health)))
        else {
            return;
        };
        let job = (0..4)
            .min_by_key(|&j| (self.workers(k, j), ports[k].stock[j]))
            .unwrap();
        ports[k].stock[0] -= 2;
        ports[k].spent[0] += 2;
        towns[k].consumed[0] += 2;
        self.districts[k].newcomers += 1;
        towns[k].residents += 1;
        let i = self.residents.len();
        self.residents.push(Resident::new(k, job, t));
        self.record(t, 5, k, job, Some(i));
    }
    pub(super) fn dawn(&mut self, towns: &mut [Town; 5], v: &mut Voyage, t: u64, seed: u32, aftermath:[u8;5], habitats:&mut [ecology::Habitat;5]) {
        self.socialize(t);
        self.relief(towns, &mut v.ports, t);
        self.migrate(towns, &mut v.ports, t, seed);
        if let Some(mut society) = self.society.take() {
            society.dawn(self, towns, v, t, seed, aftermath, habitats);
            society.archive_families(self);
            self.society = Some(society);
        }
        for (k, p) in v.ports.iter_mut().enumerate() {
            let town = &mut towns[k];
            let d = &self.districts[k];
            if d.site.is_some() || t < self.born + 360 {
                continue;
            }
            let crowded = town.residents >= d.beds().saturating_sub(1);
            let priority = if p.stock[0] < 16 || town.consumed[0] < 1 + town.residents / 8 {
                1
            } else if p.stock[2] < 8 || p.patients > 2 {
                2
            } else if crowded && d.built[0] < 3 {
                0
            } else {
                3
            };
            for plan in [priority, 1, 2, 3, 0] {
                if plan == 0 && !crowded {
                    continue;
                }
                let (wood, ore, _) = COST[plan];
                if p.stock[1] >= wood + 2
                    && p.stock[3] >= ore + 1
                    && self.start(k, p, t, plan, false)
                {
                    break;
                }
            }
        }
    }
    pub(super) fn valid(&self, l: &Living, g: &Game) -> bool {
        let t = g.tick;
        let count = self.residents.len();
        if self.born < l.born
            || self.born > t
            || !(30..=municipal::HISTORY).contains(&count)
            || self.mode>2
            || (self.society.is_none() && (self.mode!=2 || self.expansion || self.growing()))
            || self.living_count() > if self.growing(){600}else{120}
            || self.stories.len() > 48
        {
            return false;
        }
        let mut heads = [0; 5];
        let (mut moves,archived)=self.society.as_ref().map_or((0,0),|s|s.archived());
        for (i, r) in self.residents.iter().enumerate() {
            if r.home >= 5
                || r.origin >= 5
                || r.job >= 4
                || r.since < self.born
                || r.since > t
                || r.moves > 100_000_000
                || r.rapport > 10
                || r.clients.iter().any(|&n| n > 10)
                || r.friend.is_some() != (r.rapport > 0)
                || r.friend.is_some_and(|j| {
                    j == i
                        || !self
                            .residents
                            .get(j)
                            .is_some_and(|b| b.friend == Some(i) && b.rapport == r.rapport)
                })
            {
                return false;
            }
            heads[r.home] += u32::from(!r.dead);
            moves += u64::from(r.moves);
        }
        let mut net = 0i64;
        let mut total = 0u64;
        let mut settled = 0u64;
        for (k, d) in self.districts.iter().enumerate() {
            if d.wards>8 || (d.wards>0 && (d.built[0]!=3 || d.built[1]==0))
                || d.built.iter().zip(LIMIT).any(|(&b, n)| b > n)
                || heads[k] != l.towns[k].residents
                || heads[k] > d.beds()
                || [d.exits, d.arrivals, d.sent, d.received, d.newcomers]
                    .iter()
                    .any(|&x| x > 100_000_000)
                || d.site.as_ref().is_some_and(|s| {
                    s.plan >= 4
                        || d.built[s.plan] >= LIMIT[s.plan]
                        || s.start < self.born
                        || s.start > t
                        || s.ready != s.start.div_ceil(360) * 360 + COST[s.plan].2 * 360
                        || s.ready <= t
                })
            {
                return false;
            }
            net += i64::from(d.sent) - i64::from(d.received);
            total += u64::from(d.exits);
            settled += u64::from(d.newcomers);
        }
        self.society.as_ref().map_or_else(
            || {
                self.residents
                    .iter()
                    .all(|r| r.child.is_none() && !r.dead && r.age <= 18)
            },
            |s| g.schema >= 21 && s.valid(self, g) && s.active_care(l,g),
        ) && moves == total
            && total
                == self
                    .districts
                    .iter()
                    .map(|d| u64::from(d.arrivals))
                    .sum::<u64>()
            && net == 0
            && settled + 30 <= count as u64 + archived
            && !self.stories.windows(2).any(|s| s[0].tick > s[1].tick)
            && self.stories.iter().all(|s| {
                s.tick >= self.born
                    && s.tick <= t
                    && s.port < 5
                    && s.person.map_or(true, |i| i < count)
                    && (s.kind >= 3) == s.person.is_some()
                    && match s.kind {
                        0..=2 | 5 => s.detail < 4,
                        3 | 12 => s.detail < count && s.person != Some(s.detail),
                        4 | 6 | 7 | 9..=11 | 13..=15 => s.detail < 5 && s.detail != s.port,
                        8 => s.detail < 3,
                        _ => false,
                    }
            })
    }
}

impl Voyage {
    pub(crate) fn has_island_council(&self)->bool{
        self.living.as_ref().and_then(|l|l.villages.as_ref()).is_some_and(|c|c.society.is_some())
    }
    pub(crate) fn may_settle(&self)->bool{
        self.living.as_ref().and_then(|l|l.villages.as_ref()).is_some_and(|c|c.mode==2 && c.society.is_some())
    }
    pub fn village_info(&self, g: &Game) -> Option<serde_json::Value> {
        let l = self.living.as_ref()?;
        let c = l.villages.as_ref()?;
        let offers: Vec<[u8; 5]> = if g.speed == 0 {
            let counts=c.labor_counts();
            c.residents
                .iter()
                .enumerate()
                .map(|(i, _)| {
                    std::array::from_fn(|k| c.refusal(i, k, &l.towns, &self.ports, g.tick,&counts))
                })
                .collect()
        } else {
            vec![]
        };
        Some(
            serde_json::json!({"cost":COST,"limit":LIMIT,"offers":offers,
            "stationPlans":c.society.as_ref().map(|_|legacy_ports::Network::plans()),
            "wilds":c.society.as_ref().filter(|_|g.schema>=52&&(g.speed==0||!l.tidewilds.empty())).map(|_|l.tidewilds.info(self,g)),
            "sunletters":c.society.as_ref().filter(|_|g.schema>=51&&g.speed==0).map(|_|l.sunletters.info(self,g)),
            "lifeboat":c.society.as_ref().filter(|_|g.schema>=50&&g.speed==0).map(|_|l.lifeboat.info(self,g)),
            "pilotage":c.society.as_ref().filter(|_|g.schema>=49).map(|_|l.pilotage.info(self)),
            "echoes":c.society.as_ref().map(|_|l.echoes.info(g)),
            "maneuvers":c.society.as_ref().map(|s|s.maneuvers()),
            "rangers":c.society.as_ref().map(|s|s.ranger_terms()),
            "courses":c.society.as_ref().map(|s|s.courses(c)),
            "envoys":c.society.as_ref().map(|s|s.envoy_info(&self.ports)),
            "questions":c.society.as_ref().map(|s|s.question_rules()),
            "bills":c.society.as_ref().map(|s|s.bill_plans()),
            "proposal":c.society.as_ref().and_then(|s|s.proposal()),
            "warnings":c.society.as_ref().and_then(|s|s.warnings(g,self.event)),
            "reserves":c.society.as_ref().map(|s|s.reserve_plans()),
            "armory":c.society.as_ref().map(|s|s.armory_info()),
            "dispatch":c.society.as_ref().and_then(|s|s.dispatch_offer(&self.ports,&l.towns,c)),
            "toolPlans":c.society.as_ref().map(|s|s.tool_plans()),
            "guild":c.society.as_ref().map(|s|s.blueprints()),
            "beds":c.districts.iter().map(|d|d.beds()).collect::<Vec<_>>()}),
        )
    }
    pub fn start_villages(&mut self, g: &Game) -> bool {
        let Some(l) = self.living.as_mut() else {
            return false;
        };
        if l.villages.is_some() {
            return false;
        }
        l.villages = Some(Villages::new(&l.towns, g.tick, g.map.seed));
        true
    }
    pub(super) fn village_order(&mut self, g: &Game, order: Order) -> bool {
        if matches!(
            order,
            Order::Counter { .. } | Order::Tend { .. } | Order::Scholarship { .. } | Order::Negotiate { .. } | Order::Counsel { .. } | Order::Waybill { .. } | Order::Pack { .. } | Order::Vote { .. } | Order::Reserve { .. } | Order::Equip { .. } | Order::Reply { .. } | Order::Fit { .. } | Order::Guild { .. } | Order::Suggest { .. } | Order::PublicWork { .. }
                | Order::School { .. }
                | Order::Will { .. }
                | Order::Compact { .. }
                | Order::Muster { .. }
                | Order::RaidPlan { .. }
                | Order::Train { .. }
                | Order::Temper { .. }
                | Order::AidTeam { .. }
                | Order::Drydock { .. }
                | Order::Restructure { .. }
                | Order::Summit { .. }
                | Order::Strategy { .. }
                | Order::CharterSociety { .. }
                | Order::Mandate { .. }
                | Order::Wish { .. }
                | Order::Mediate { .. }
        ) {
            return g.schema >= 21 && self.society_order(g, order);
        }
        if let Order::Organize { tick } = order {
            return tick == g.tick && self.start_villages(g);
        }
        let Some(l) = self.living.as_mut() else {
            return false;
        };
        let Some(c) = l.villages.as_mut() else {
            return false;
        };
        match order {
            Order::Govern {tick,mode} if tick==g.tick && mode<=2 && mode!=c.mode && c.society.is_some()=>{c.mode=mode;true}
            Order::Expand {tick,active} if tick==g.tick && c.society.is_some() && active!=c.expansion=>{c.expansion=active;true}
            Order::Construct {
                tick,
                port: k,
                plan,
            } if k < 5 && tick == g.tick => {
                if !c.start(k, &mut self.ports[k], tick, plan, true) {
                    return false;
                }
                l.towns[k].quote(&mut self.ports[k]);
                true
            }
            Order::Invite {
                tick,
                port: k,
                resident: i,
            } if k < 5 && tick == g.tick => {
                let Some(r) = c.residents.get(i) else {
                    return false;
                };
                if self.ledger.gold < 2 || c.refusal(i, k, &l.towns, &self.ports, tick,&c.labor_counts()) != 0 {
                    return false;
                }
                let from = r.home;
                self.ledger.gold -= 2;
                self.ports[from].cash += 2;
                c.relocate(i, k, &mut l.towns, tick, 11);
                for h in [from, k] {
                    l.towns[h].quote(&mut self.ports[h]);
                }
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
#[path = "../tests/internal/village.rs"]
mod tests;
