//! The outer chart is layered over the original shipping grid. Old convoys
//! validate against that grid, even when a save is opened mid-crossing.
use crate::{
    sim::Game,
    voyage::Voyage,
    world::{distance, hash, Map, N, W},
};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[path="outposts.rs"]
mod outposts;
#[path="finds.rs"]
mod finds;
const COUNT: usize = 7;
const CENTERS: [usize; COUNT] = [
    54 + 6 * W,
    5 + 42 * W,
    55 + 74 * W,
    4 + 4 * W,
    44 + 5 * W,
    66 + 5 * W,
    106 + 42 * W,
];
const HOME: [u8; COUNT] = [1, 2, 5, 2, 4, 3, 5];
const RICH: [u8; COUNT] = [3, 0, 2, 1, 3, 0, 2];
const DOCK: usize = 67;
const SITES: [usize; 3] = [28, 34, 13];
const LAND: [&str; COUNT] = [
    "000111000001111100011101110011111110001101110011111100001010100000010000000000000",
    "000010000001111100011101110011111110010101010011111110001111100000010000000000000",
    "000000000000111000001111100011111110011010110011111110001111100000010000000000000",
    "000111000001111100011110000011111110011011110011110100000111000000010000000000000",
    "000000000001111100011010110011010110011111110010010010011111110000010000000000000",
    "000010000000111110001110010011111110011111010000101110001111100000010000000000000",
    "000111100001111100011011110010010010011111110001010100001111100000010000000000000",
];
const LIMIT: u32 = 100000;
const COST: [u32; COUNT] = [1, 2, 2, 2, 2, 3, 3];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(try_from = "ChartWire")]
pub struct Chart {
    #[serde(default,skip_serializing_if="finds::Locker::empty")]
    finds:finds::Locker,
    visits: [u32; COUNT],
    pub rare: [u32; COUNT],
    gathered: [u32; COUNT],
    pub gear: [Option<usize>; 3],
    made: [u32; COUNT],
    ready: [u64; COUNT],
    known: [u8; COUNT],
    pub trip: Option<Trip>,
    pub revision: u32,
    #[serde(default)]
    projects: [u32; 4],
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    posts: Vec<outposts::Post>,
    last: Option<(usize, u8, u32, u64)>,
}
// Read the original three-island save as a unit. Reject partially
// truncated columns so loss of cargo cannot look like an upgrade.
#[derive(Deserialize)]
struct ChartWire {
    #[serde(default)]
    finds:finds::Locker,
    visits: Vec<u32>,
    rare: Vec<u32>,
    gathered: Vec<u32>,
    made: Vec<u32>,
    ready: Vec<u64>,
    known: Vec<u8>,
    gear: [Option<usize>; 3],
    trip: Option<Trip>,
    revision: u32,
    last: Option<(usize, u8, u32, u64)>,
    #[serde(default)]
    projects: Option<[u32; 4]>,
    #[serde(default)]
    posts: Vec<outposts::Post>,
}
impl TryFrom<ChartWire> for Chart {
    type Error = &'static str;
    fn try_from(w: ChartWire) -> Result<Self, Self::Error> {
        fn expand<T: Copy + Default>(v: Vec<T>, width: usize) -> Result<[T; COUNT], &'static str> {
            if v.len() != width {
                return Err("partial chart");
            }
            let mut out = [T::default(); COUNT];
            out[..width].copy_from_slice(&v);
            Ok(out)
        }
        let width = if w.projects.is_none() { 3 } else { COUNT };
        if width == 3
            && (w.gear.iter().flatten().any(|&n| n >= 3)
                || w.trip.as_ref().is_some_and(|r| r.island >= 3))
        {
            return Err("unknown legacy gear or route");
        }
        Ok(Self {
            finds:w.finds,
            visits: expand(w.visits, width)?,
            rare: expand(w.rare, width)?,
            gathered: expand(w.gathered, width)?,
            made: expand(w.made, width)?,
            ready: expand(w.ready, width)?,
            known: expand(w.known, width)?,
            gear: w.gear,
            trip: w.trip,
            revision: w.revision,
            last: w.last,
            projects: w.projects.unwrap_or_default(),
            posts: w.posts,
        })
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Trip {
    island: usize,
    start: u64,
    progress: usize,
    pub phase: Phase,
    path: Vec<usize>,
    trail: Vec<usize>,
    events: [Option<u8>; 3],
    energy: u32,
    hold: u32,
    weather: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    sequence: Vec<usize>,
    #[serde(default, skip_serializing_if="Option::is_none")]
    find:Option<usize>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Outbound,
    Ashore,
    Returning,
}
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Order {
    Sail { island: usize },
    Walk { cell: usize },
    Investigate { choice: u8 },
    Recover { item:usize,tick:u64 },
    Distribute { item:usize,gift:bool,tick:u64 },
    Return,
    Forge { item: usize, traveler: usize },
    Salvage { traveler: usize },
    Petition { island:usize, tick:u64, posted:u32, topic:usize, choice:u8 },
    Found { island: usize, tick: u64 },
    ManagePost { island: usize, mode:u8, tick:u64 },
}
fn land(k: usize, p: usize) -> bool {
    p < 81 && LAND[k].as_bytes()[p] == b'1'
}
fn adjacent(p: usize) -> impl Iterator<Item = usize> {
    [p.wrapping_sub(9), p + 9, p.wrapping_sub(1), p + 1]
        .into_iter()
        .filter(move |&n| n < 81 && ((p % 9).abs_diff(n % 9) + (p / 9).abs_diff(n / 9) == 1))
}
fn route(k: usize, start: usize, end: usize) -> Option<Vec<usize>> {
    if !land(k, end) || end == start {
        return None;
    }
    let mut q = VecDeque::from([start]);
    let mut prev = [81; 81];
    prev[start] = start;
    while let Some(p) = q.pop_front() {
        if p == end {
            let mut out = vec![];
            let mut n = p;
            while n != start {
                out.push(n);
                n = prev[n];
            }
            out.reverse();
            return Some(out);
        }
        for n in adjacent(p) {
            if land(k, n) && prev[n] == 81 {
                prev[n] = p;
                q.push_back(n);
            }
        }
    }
    None
}
// Find a coastal launch reachable entirely over water from the island.
fn crossing(m: &Map, k: usize) -> Vec<usize> {
    let start = CENTERS[k] + 3 * W;
    let village = m.landmark(HOME[k], "village").pos;
    let mut prev = vec![N; N];
    prev[start] = start;
    let mut q = VecDeque::from([start]);
    let mut best = start;
    while let Some(p) = q.pop_front() {
        if distance(p, village) < distance(best, village) {
            best = p;
        }
        for n in [p.wrapping_sub(1), p + 1, p.wrapping_sub(W), p + W] {
            if n < N && prev[n] == N && distance(p, n) == 1 && m.tiles[n] < 2 {
                prev[n] = p;
                q.push_back(n)
            }
        }
    }
    let mut out = vec![best];
    while best != start {
        best = prev[best];
        out.push(best)
    }
    out
}
fn kit_count(gear: &[Option<usize>; 3], item: usize) -> u32 {
    gear.iter().filter(|g| **g == Some(item)).count() as u32
}
fn mask(events: &[Option<u8>; 3]) -> u8 {
    events
        .iter()
        .enumerate()
        .fold(0, |m, (i, e)| m | (u8::from(e.is_some()) << i))
}
// A paid investigation spends a different local supply on each island.
// Free surveys find one shard. Supplies allow a second, plus a seasonal bonus.
fn yield_for(choice: u8) -> u32 {
    [1, 2, 3][choice as usize]
}
const SEQUENCES: [[usize; 3]; 4] = [[0, 1, 2], [1, 0, 2], [2, 0, 1], [2, 1, 0]];
impl Trip {
    fn valid_sequence(&self) -> bool {
        if self.island < 3 {
            return self.sequence.is_empty();
        }
        if self.sequence.len() > 3 || self.sequence.len() != self.events.iter().flatten().count() {
            return false;
        }
        let mut cursor = 0;
        for (i, &n) in self.sequence.iter().enumerate() {
            if n >= 3 || self.sequence[..i].contains(&n) || self.events[n].is_none() {
                return false;
            }
            let Some(offset) = self.trail[cursor..].iter().position(|&v| v == SITES[n]) else {
                return false;
            };
            cursor += offset + 1;
        }
        true
    }
    fn contract(&self) -> bool {
        self.island >= 3
            && self.sequence == SEQUENCES[self.island - 3]
            && match self.island {
                3 => self.events[0] == Some(0),
                4 => self.events[1].is_some_and(|n| n > 0),
                5 => self.events[2] == Some(0) && self.events[0].is_some_and(|n| n > 0),
                6 => self.events[1] == Some(0) && self.energy >= 2,
                _ => false,
            }
    }
}
impl Chart {
    pub(crate) fn survey_awards(&self) -> [bool; 2] {
        [
            self.known[..3].iter().all(|&n| n != 0),
            self.known[..3].iter().all(|&n| n.count_ones() == 3),
        ]
    }
    pub fn next_season(&self) -> Self {
        let mut c = self.clone();
        // A new seed resets the shoreline and the regeneration clock.
        c.ready = [0; COUNT];
        c.last = None;
        c.trip = None;
        c
    }
    pub fn info(&self, g: &Game) -> serde_json::Value {
        let season = crate::climate::at(g.tick).index;
        let islands = std::array::from_fn::<_, COUNT, _>(|k| {
            let unlocked = k == 0 || self.known[k - 1].count_ones() >= 2;
            serde_json::json!({"center":CENTERS[k],"home":HOME[k]-1,"land":LAND[k],"sites":SITES,
                "unlocked":unlocked,"season":season==RICH[k],"cost":COST[k],"exchange":outposts::terms(k),"petitions":outposts::details(k),"finds":finds::terms(k),
                "sequence":k.checked_sub(3).map(|i|SEQUENCES[i]),
                "contract":self.trip.as_ref().is_some_and(|r|r.island==k && r.contract()),
                "tide":hash(g.map.seed^(k as u32*13)^self.visits[k])%3})
        });
        serde_json::json!({"islands":islands,"dock":DOCK,"endurance":20+2*kit_count(&self.gear,1)})
    }
    fn valid(&self, g: &Game) -> bool {
        if !self.finds.valid(self,g.schema)||!self.posts_valid(g){return false}
        if g.schema < 27
            && (self.visits[3..].iter().any(|&n| n != 0)
                || self.trip.as_ref().is_some_and(|r| r.island >= 3))
        {
            return false;
        }
        if self.projects.iter().enumerate().any(|(i, &v)| {
            v > self.visits[i + 3]
                || v > 0 && (self.known[i + 3] != 7 || self.gathered[i + 3] < v.saturating_mul(3))
        }) {
            return false;
        }
        if self.revision > 100_000_000 || self.gear.iter().flatten().any(|&i| i >= COUNT) {
            return false;
        }
        for k in 0..COUNT {
            let n = self.visits[k];
            if n > LIMIT
                || self.known[k] > 7
                || self.ready[k] > g.tick + 720
                || (n == 0 && (self.known[k] != 0 || self.ready[k] != 0))
                || (k > 0 && n > 0 && self.known[k - 1].count_ones() < 2)
                || self.gathered[k] > n * 9
                || self.gathered[k] < self.known[k].count_ones()
                || self.made[k] != kit_count(&self.gear, k)
                || self.rare[k].checked_add(3 * self.made[k]) != Some(self.gathered[k])
            {
                return false;
            }
        }
        if self.last.is_some_and(|(k, flags, qty, t)| {
            k >= COUNT
                || flags > 7
                || qty > 9
                || t > g.tick
                || self.visits[k] == 0
                || self.ready[k] != t + 720
        }) {
            return false;
        }
        let Some(r) = &self.trip else { return true };
        let k = r.island;
        if k >= COUNT
            || self.visits[k] >= LIMIT
            || r.start > g.tick
            || self.ready[k] > r.start
            || (k > 0 && self.known[k - 1].count_ones() < 2)
            || r.trail.first() != Some(&DOCK)
            || r.trail.len() > 31
            || r.trail.iter().any(|&p| !land(k, p))
            || r.trail
                .windows(2)
                .any(|p| !adjacent(p[0]).any(|n| n == p[1]))
            || !r.valid_sequence()
            || r.energy > 30
            || !r.valid_find(self.known[k],&self.finds)
            || r.energy + r.spent_energy() + r.trail.len() as u32
                != 21 + 2 * kit_count(&self.gear, 1) + 4 * u32::from(r.events[0] == Some(0))
            || r.events
                .iter()
                .enumerate()
                .any(|(i, v)| v.is_some_and(|c| c > 2 || !r.trail.contains(&SITES[i])))
            || r.hold
                != r.events
                    .iter()
                    .flatten()
                    .map(|&c| yield_for(c))
                    .sum::<u32>()
            || r.path.len() < 2
            || r.progress >= r.path.len()
            || r.path != crossing(&g.map, k)
            || u64::from(r.weather) > g.tick - r.start
        {
            return false;
        }
        let distance = if r.phase == Phase::Returning {
            2 * (r.path.len() - 1) - r.progress
        } else {
            r.progress
        };
        if g.tick - r.start < distance as u64 + u64::from(r.weather) {
            return false;
        }
        match r.phase {
            Phase::Outbound => r.progress + 1 < r.path.len() && r.trail.len() == 1 && r.hold == 0,
            Phase::Ashore => r.progress + 1 == r.path.len(),
            Phase::Returning => r.progress > 0,
        }
    }
    pub fn step(&mut self, tick: u64, storm: bool, ports: &mut [crate::voyage::Port; 5]) {
        let Some(r) = &mut self.trip else { return };
        if r.phase == Phase::Ashore {
            return;
        }
        if storm && tick % 2 == 1 && !self.gear.contains(&Some(0)) && r.events[1] != Some(0) {
            r.weather += 1;
            return;
        }
        match r.phase {
            Phase::Outbound => {
                r.progress += 1;
                if r.progress + 1 == r.path.len() {
                    r.phase = Phase::Ashore;
                    self.revision += 1;
                }
            }
            Phase::Returning => {
                r.progress -= 1;
                if r.progress == 0 {
                    let k = r.island;
                    if r.events[2] == Some(0) {
                        ports[usize::from(HOME[k] - 1)].goodwill(2);
                    }
                    if r.contract() {
                        let p = &mut ports[usize::from(HOME[k] - 1)];
                        match k {
                            3 => {
                                p.stock[0] = (p.stock[0] + 6).min(999999);
                            }
                            4 => {
                                p.stock[1] = (p.stock[1] + 4).min(999999);
                                p.stock[3] = (p.stock[3] + 2).min(999999);
                            }
                            5 => {
                                p.treat(3);
                                p.stock[2] = (p.stock[2] + 3).min(999999);
                            }
                            6 => {
                                p.route = true;
                                p.goodwill(4);
                            }
                            _ => unreachable!(),
                        }
                        self.projects[k - 3] += 1;
                    }
                    if let Some(i)=r.find {self.finds.landed[i]+=1;}
                    self.visits[k] += 1;
                    self.rare[k] += r.hold;
                    self.gathered[k] += r.hold;
                    self.known[k] |= mask(&r.events);
                    self.ready[k] = tick + 720;
                    self.last = Some((k, mask(&r.events), r.hold, tick));
                    self.trip = None;
                    self.revision += 1;
                }
            }
            Phase::Ashore => {}
        }
    }
}
impl Voyage {
    pub fn outer_valid(&self, g: &Game) -> bool {
        self.frontier.valid(g) && (self.frontier.posts.is_empty() || self.has_island_council())
    }
    pub fn explore_outer(&mut self, g: &Game, revision: u32, order: Order) -> bool {
        if g.speed != 0
            || self.diving()
            || revision != self.frontier.revision
            || revision >= 99_999_990
        {
            return false;
        }
        let manage=g.schema>=36 && self.may_settle();
        let c = &mut self.frontier;
        match order {
            Order::Recover{item,tick}=>{
                if g.schema<39 || g.tick!=tick || item>=21 || !c.trip.as_mut().is_some_and(|r|
                    r.recover(item,c.known[item/3],&c.finds,&mut self.ledger)){return false}
            }
            Order::Distribute{item,gift,tick}=>{
                if g.schema<39 || g.tick!=tick || c.trip.is_some() ||
                    !c.finds.distribute(item,gift,&mut self.ledger,&mut self.ports){return false}
            }
            Order::Petition{island:k,tick,posted,topic,choice}=>{
                if !manage || g.schema<37 || tick!=g.tick ||
                    !c.posts.iter_mut().any(|p|p.island==k&&p.decide(topic,posted,choice)){return false}
            }
            Order::Found{island:k,tick}=>{
                if !manage || tick!=g.tick || k>=COUNT || c.known[k]!=7 || c.trip.is_some() ||
                   c.posts.iter().any(|p|p.island==k) || self.ledger.gold<4 || self.ledger.wood<2 || self.ledger.food<4 {return false}
                self.ledger.gold-=4;
                self.ledger.wood-=2;
                self.ledger.food-=4;
                c.posts.push(outposts::Post::new(k));
            }
            Order::ManagePost{island:k,tick,mode}=>{
                if !manage || tick!=g.tick || !c.posts.iter_mut().any(|p|p.island==k&&p.policy(mode)){return false}
            }
            Order::Sail { island: k } => {
                if k >= COUNT
                    || c.trip.is_some()
                    || c.ready[k] > g.tick
                    || c.visits[k] >= LIMIT
                    || (k > 0 && c.known[k - 1].count_ones() < 2)
                    || self.ledger.gold < COST[k]
                {
                    return false;
                }
                let path = crossing(&g.map, k);
                if path.len() < 2 {
                    return false;
                }
                self.ledger.gold -= COST[k];
                c.trip = Some(Trip {
                    island: k,
                    start: g.tick,
                    phase: Phase::Outbound,
                    progress: 0,
                    path,
                    energy: 20 + 2 * kit_count(&c.gear, 1),
                    trail: vec![DOCK],
                    events: [None; 3],
                    hold: 0,
                    weather: 0,
                    sequence: vec![],
                    find:None,
                });
            }
            Order::Salvage { traveler } => {
                if traveler >= 3 || c.trip.is_some() {
                    return false;
                }
                let Some(item) = c.gear[traveler].take() else {
                    return false;
                };
                c.rare[item] += 3;
                c.made[item] -= 1;
            }
            Order::Forge { item, traveler } => {
                if item >= COUNT
                    || traveler >= 3
                    || c.trip.is_some()
                    || c.rare[item] < 3
                    || c.gear[traveler].is_some()
                {
                    return false;
                }
                c.rare[item] -= 3;
                c.made[item] += 1;
                c.gear[traveler] = Some(item);
            }
            order => {
                let Some(r) = &mut c.trip else { return false };
                if r.phase != Phase::Ashore {
                    return false;
                }
                let k = r.island;
                let pos = *r.trail.last().unwrap();
                match order {
                    Order::Walk { cell } => {
                        let Some(path) = route(k, pos, cell) else {
                            return false;
                        };
                        if path.len() > r.energy as usize {
                            return false;
                        }
                        r.energy -= path.len() as u32;
                        r.trail.extend(path);
                    }
                    Order::Investigate { choice } => {
                        let Some(n) = SITES.iter().position(|&p| p == pos) else {
                            return false;
                        };
                        if choice > 1 || r.events[n].is_some() {
                            return false;
                        }
                        let mut outcome = choice;
                        if choice == 1 {
                            let supply = match k {
                                0 | 4 => &mut self.ledger.ore,
                                1 | 5 => &mut self.ledger.herb,
                                3 => &mut self.ledger.food,
                                _ => &mut self.ledger.wood,
                            };
                            if *supply == 0 {
                                return false;
                            }
                            *supply -= 1;
                            let tide = hash(g.map.seed ^ (k as u32 * 13) ^ c.visits[k]) % 3;
                            if crate::climate::at(g.tick).index == RICH[k] || n as u32 == tide {
                                outcome = 2;
                            }
                        }
                        // A light survey finds a rest camp, a sheltered route or a
                        // dispatch for home. The latter two pay out on the return leg.
                        if n == 0 && choice == 0 {
                            r.energy += 4;
                        }
                        if k >= 3 {
                            r.sequence.push(n)
                        }
                        r.events[n] = Some(outcome);
                        r.hold += yield_for(outcome);
                    }
                    Order::Return => {
                        r.phase = Phase::Returning;
                    }
                    _ => return false,
                }
            }
        }
        c.revision += 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage;
    mod finds_tests {include!("../tests/internal/finds.rs");}
    fn world(seed: u32) -> Game {
        let mut g = Game::new(seed);
        g.schema = storage::LATEST;
        g.speed = 0;
        let mut v = Voyage::new("outer".into(), true, 1);
        v.ledger.gold = 100;
        g.voyage = Some(v);
        g
    }
    fn chart(g: &Game) -> &Chart {
        &g.voyage.as_ref().unwrap().frontier
    }
    fn order(g: &mut Game, o: Order) -> bool {
        let mut v = g.voyage.take().unwrap();
        let ok = v.explore_outer(g, v.frontier.revision, o);
        g.voyage = Some(v);
        ok
    }
    fn reload(g: &Game) -> Game {
        storage::decode(&serde_json::to_vec(g).unwrap()).unwrap()
    }
    fn sail(g: &mut Game) {
        for _ in 0..500 {
            if chart(g)
                .trip
                .as_ref()
                .map_or(true, |r| r.phase == Phase::Ashore)
            {
                g.speed = 0;
                return;
            }
            g.step()
        }
        panic!("sailing did not finish")
    }
    #[test]
    fn routes_and_coasts() {
        for seed in [0, 741, 19, 49283, u32::MAX].into_iter().chain(1..60) {
            let m = Map::generate(seed);
            for k in 0..COUNT {
                let path = crossing(&m, k);
                assert!(
                    path.len() > 1 && path.iter().all(|&n| m.tiles[n] < 2),
                    "seed {seed} island {k}"
                );
                assert!(path.windows(2).all(|w| distance(w[0], w[1]) == 1));
                for p in 0..81 {
                    if !land(k, p) {
                        continue;
                    }
                    let world = CENTERS[k] + (p / 9) * W + p % 9 - 4 * W - 4;
                    assert!(m.tiles[world] < 2, "overlap seed={seed} k={k} p={p}");
                    if p != DOCK {
                        assert!(route(k, DOCK, p).is_some())
                    }
                }
            }
        }
    }
    #[test]
    fn survey_return_forge_repeat_and_reload() {
        let mut g = world(741);
        assert!(!order(&mut g, Order::Sail { island: 1 }));
        for k in 0..3 {
            assert!(order(&mut g, Order::Sail { island: k }));
            assert!(!order(&mut g, Order::Sail { island: k }));
            assert!(!order(&mut g, Order::Return));
            g.step();
            g = reload(&g);
            sail(&mut g);
            assert!(!order(&mut g, Order::Walk { cell: usize::MAX }));
            assert!(!order(&mut g, Order::Investigate { choice: 0 }));
            for cell in [28, 13, 34] {
                assert!(
                    order(&mut g, Order::Walk { cell }),
                    "k={k},cell={cell},speed={},trip={:?}",
                    g.speed,
                    chart(&g).trip
                );
                assert!(!order(&mut g, Order::Investigate { choice: 2 }));
                assert!(order(&mut g, Order::Investigate { choice: 0 }));
                assert!(!order(&mut g, Order::Investigate { choice: 0 }));
                g = reload(&g);
            }
            assert_eq!(chart(&g).rare[k], 0);
            assert!(order(&mut g, Order::Return));
            g = reload(&g);
            sail(&mut g);
            assert_eq!(chart(&g).rare[k], 3);
            assert!(!order(&mut g, Order::Sail { island: k }));
            assert!(order(
                &mut g,
                Order::Forge {
                    item: k,
                    traveler: k
                }
            ));
            assert!(!order(
                &mut g,
                Order::Forge {
                    item: k,
                    traveler: k
                }
            ));
            assert!(order(&mut g, Order::Salvage { traveler: k }));
            assert!(order(
                &mut g,
                Order::Forge {
                    item: k,
                    traveler: k
                }
            ));
            g = reload(&g);
        }
        assert_eq!(chart(&g).gear, [Some(0), Some(1), Some(2)]);
        assert_eq!(chart(&g).known, [7, 7, 7, 0, 0, 0, 0]);
        for _ in 0..720 {
            g.step()
        }
        g.speed = 0;
        assert!(order(&mut g, Order::Sail { island: 0 }));
        sail(&mut g);
        let v = g.voyage.as_mut().unwrap();
        v.ledger.ore = 0;
        assert!(order(&mut g, Order::Walk { cell: 28 }));
        assert!(!order(&mut g, Order::Investigate { choice: 1 }));
        g.voyage.as_mut().unwrap().ledger.ore = 1;
        assert!(order(&mut g, Order::Investigate { choice: 1 }));
        assert_eq!(g.voyage.as_ref().unwrap().ledger.ore, 0);
        assert!((2..=3).contains(&chart(&reload(&g)).trip.as_ref().unwrap().hold));
    }
    #[test]
    fn weather_gates_cargo_and_legacy() {
        let mut g = world(19);
        assert!(order(&mut g, Order::Sail { island: 0 }));
        let mut v = g.voyage.take().unwrap();
        v.frontier.step(1, true, &mut v.ports);
        assert_eq!(v.frontier.trip.as_ref().unwrap().progress, 0);
        assert_eq!(v.frontier.trip.as_ref().unwrap().weather, 1);
        assert!(!v.explore_outer(&g, 0, Order::Return));
        g.tick = 1;
        g.voyage = Some(v);
        sail(&mut g);
        for cell in [28, 13, 34] {
            assert!(order(&mut g, Order::Walk { cell }));
            assert!(order(&mut g, Order::Investigate { choice: 0 }));
        }
        let v = g.voyage.as_ref().unwrap();
        assert_eq!(v.frontier.next_season().rare, [0; COUNT]);
        assert!(order(&mut g, Order::Return));
        let v = g.voyage.as_mut().unwrap();
        let before = v.ports[0].trust;
        let length = v.frontier.trip.as_ref().unwrap().path.len();
        for i in 1..length {
            v.frontier.step(g.tick + i as u64, true, &mut v.ports);
        }
        assert_eq!(v.ports[0].trust, before + 2);
        assert!(v.frontier.trip.is_none());
        assert_eq!(v.frontier.next_season().rare, [3, 0, 0, 0, 0, 0, 0]);
        assert_eq!(v.frontier.next_season().known, [7, 0, 0, 0, 0, 0, 0]);
        assert_eq!(v.frontier.next_season().ready, [0; COUNT]);
    }
    #[test]
    fn relics_apply_in_the_main_world() {
        for (item, kind) in ["wolf", "ore", "ruin", "fish", "wood", "herb", "tower"]
            .iter()
            .enumerate()
        {
            let run = |kit| {
                let mut g = world(741);
                let v = g.voyage.as_mut().unwrap();
                v.frontier.gear[0] = kit;
                let a = &mut g.agents[0];
                a.pos = g.map.sites.iter().find(|s| s.kind == *kind).unwrap().pos;
                a.note(12, "survey");
                a.decisions = 1;
                a.energy = 50;
                a.tired = 8;
                a.hp = 66;
                let before = (0, a.bag.clone(), 80);
                v.after_action(0, a, &g.map, 12, before);
                [a.hp, a.tired as i32, a.energy]
            };
            let mut expected = run(None);
            expected[[0, 1, 2, 2, 2, 0, 1][item]] += [2, -2, 5, 6, 4, 3, -4][item];
            assert_eq!(run(Some(item)), expected);
        }
    }
    #[test]
    fn relief_contracts_require_the_right_order_and_settle_once() {
        for k in 3..COUNT {
            let mut g = world(741);
            let v = g.voyage.as_mut().unwrap();
            for j in 0..k {
                v.frontier.visits[j] = 1;
                v.frontier.gathered[j] = 3;
                v.frontier.rare[j] = 3;
                v.frontier.known[j] = 7;
            }
            assert!(order(&mut g, Order::Sail { island: k }));
            sail(&mut g);
            for n in SEQUENCES[k - 3] {
                assert!(
                    order(&mut g, Order::Walk { cell: SITES[n] }),
                    "island {k} site {n}"
                );
                let choice = u8::from(matches!((k, n), (4, 1) | (5, 0)));
                assert!(order(&mut g, Order::Investigate { choice }));
                g = reload(&g);
            }
            let mut wrong = chart(&g).trip.clone().unwrap();
            assert!(wrong.contract());
            wrong.sequence.swap(0, 1);
            assert!(!wrong.contract());
            let mut bad = serde_json::json!(g);
            bad["voyage"]["frontier"]["trip"]["sequence"] = serde_json::json!([0, 0, 1]);
            assert!(storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err());
            assert!(order(&mut g, Order::Return));
            g = reload(&g);
            let v = g.voyage.as_mut().unwrap();
            let h = usize::from(HOME[k] - 1);
            v.ports[h].patients = 5;
            v.ports[h].route = false;
            let before = v.ports[h].clone();
            let count = v.frontier.trip.as_ref().unwrap().path.len();
            for _ in 0..count + 2 {
                g.tick += 1;
                v.frontier.step(g.tick, false, &mut v.ports)
            }
            let p = &v.ports[h];
            assert_eq!(v.frontier.projects[k - 3], 1);
            match k {
                3 => assert_eq!(p.stock[0], before.stock[0] + 6),
                4 => {
                    assert_eq!(p.stock[1], before.stock[1] + 4);
                    assert_eq!(p.stock[3], before.stock[3] + 2)
                }
                5 => {
                    assert_eq!(p.stock[2], before.stock[2] + 3);
                    assert_eq!(p.patients, 2)
                }
                6 => assert!(p.route),
                _ => unreachable!(),
            }
            g = reload(&g);
            assert!(order(
                &mut g,
                Order::Forge {
                    item: k,
                    traveler: 0
                }
            ));
            g = reload(&g);
            assert!(order(&mut g, Order::Salvage { traveler: 0 }));
            assert_eq!(chart(&g).projects[k - 3], 1);
        }
    }
    #[test]
    fn legacy_chart_keeps_the_ship_and_rejects_mixed_columns() {
        let mut g = world(741);
        assert!(order(&mut g, Order::Sail { island: 0 }));
        g.step();
        let mut x = serde_json::json!(g);
        x["schema"] = 26.into();
        let c = &mut x["voyage"]["frontier"];
        c.as_object_mut().unwrap().remove("projects");
        for key in ["visits", "rare", "gathered", "made", "ready", "known"] {
            c[key].as_array_mut().unwrap().truncate(3);
        }
        let old = storage::decode(&serde_json::to_vec(&x).unwrap()).unwrap();
        assert_eq!(serde_json::json!(chart(&old)), serde_json::json!(chart(&g)));
        x["voyage"]["frontier"]["rare"]
            .as_array_mut()
            .unwrap()
            .push(0.into());
        assert!(storage::decode(&serde_json::to_vec(&x).unwrap()).is_err());
    }
    #[test]
    fn old_saves_and_bad_commands() {
        let mut g = world(19);
        let mut old = serde_json::json!(g);
        old["schema"] = 22.into();
        old["voyage"].as_object_mut().unwrap().remove("frontier");
        g = storage::decode(&serde_json::to_vec(&old).unwrap()).unwrap();
        assert_eq!(g.schema, storage::LATEST);
        assert_eq!(chart(&g).rare, [0; COUNT]);
        g.speed = 1;
        assert!(!order(&mut g, Order::Sail { island: 0 }));
        g.speed = 0;
        assert!(!order(&mut g, Order::Sail { island: 3 }));
        assert!(order(&mut g, Order::Sail { island: 0 }));
        let v = g.voyage.as_mut().unwrap();
        let c = &mut v.frontier;
        c.trip.as_mut().unwrap().hold = 100;
        assert!(storage::decode(&serde_json::to_vec(&g).unwrap()).is_err());
        let v = g.voyage.as_mut().unwrap();
        v.frontier.trip = None;
        v.frontier.rare[0] = 1;
        assert!(storage::decode(&serde_json::to_vec(&g).unwrap()).is_err());
    }
}
