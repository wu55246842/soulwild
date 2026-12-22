//! The outer chart is layered over the original shipping grid. Old convoys
//! validate against that grid, even when a save is opened mid-crossing.
use crate::{
    sim::Game,
    voyage::Voyage,
    world::{distance, hash, Map, N, W},
};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

const CENTERS: [usize; 3] = [54 + 6 * W, 5 + 42 * W, 55 + 74 * W];
const HOME: [u8; 3] = [1, 2, 5];
const DOCK: usize = 67;
const SITES: [usize; 3] = [28, 34, 13];
const LAND: [&str; 3] = [
    "000111000001111100011101110011111110001101110011111100001010100000010000000000000",
    "000010000001111100011101110011111110010101010011111110001111100000010000000000000",
    "000000000000111000001111100011111110011010110011111110001111100000010000000000000",
];
const LIMIT: u32 = 100000;
const COST: [u32; 3] = [1, 2, 2];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Chart {
    visits: [u32; 3],
    pub rare: [u32; 3],
    gathered: [u32; 3],
    pub gear: [Option<usize>; 3],
    made: [u32; 3],
    ready: [u64; 3],
    known: [u8; 3],
    pub trip: Option<Trip>,
    pub revision: u32,
    last: Option<(usize, u8, u32, u64)>,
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
    Return,
    Forge { item: usize, traveler: usize },
    Salvage { traveler: usize },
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
impl Chart {
    pub(crate) fn survey_awards(&self)->[bool;2]{
        [self.known.iter().all(|&n|n!=0),self.known.iter().all(|&n|n.count_ones()==3)]
    }
    pub fn next_season(&self) -> Self {
        let mut c = self.clone();
        // A new seed resets the shoreline and the regeneration clock.
        c.ready = [0; 3];
        c.last = None;
        c.trip = None;
        c
    }
    pub fn info(&self, g: &Game) -> serde_json::Value {
        let season = crate::climate::at(g.tick).index;
        let islands = std::array::from_fn::<_, 3, _>(|k| {
            let unlocked = k == 0 || self.known[k - 1].count_ones() >= 2;
            serde_json::json!({"center":CENTERS[k],"home":HOME[k]-1,"land":LAND[k],"sites":SITES,
                "unlocked":unlocked,"season":season==[3,0,2][k],"cost":COST[k],
                "tide":hash(g.map.seed^(k as u32*13)^self.visits[k])%3})
        });
        serde_json::json!({"islands":islands,"dock":DOCK,"endurance":20+2*kit_count(&self.gear,1)})
    }
    fn valid(&self, g: &Game) -> bool {
        if self.revision > 100_000_000 || self.gear.iter().flatten().any(|&i| i >= 3) {
            return false;
        }
        for k in 0..3 {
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
            k >= 3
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
        if k >= 3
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
            || r.energy > 30
            || r.energy + r.trail.len() as u32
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
        self.frontier.valid(g)
    }
    pub fn explore_outer(&mut self, g: &Game, revision: u32, order: Order) -> bool {
        if g.speed != 0
            || self.diving()
            || revision != self.frontier.revision
            || revision >= 99_999_990
        {
            return false;
        }
        let c = &mut self.frontier;
        match order {
            Order::Sail { island: k } => {
                if k >= 3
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
                if item >= 3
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
                                0 => &mut self.ledger.ore,
                                1 => &mut self.ledger.herb,
                                _ => &mut self.ledger.wood,
                            };
                            if *supply == 0 {
                                return false;
                            }
                            *supply -= 1;
                            let tide = hash(g.map.seed ^ (k as u32 * 13) ^ c.visits[k]) % 3;
                            if crate::climate::at(g.tick).index == [3, 0, 2][k] || n as u32 == tide
                            {
                                outcome = 2;
                            }
                        }
                        // A light survey finds a rest camp, a sheltered route or a
                        // dispatch for home. The latter two pay out on the return leg.
                        if n == 0 && choice == 0 {
                            r.energy += 4;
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
            for k in 0..3 {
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
        assert_eq!(chart(&g).known, [7; 3]);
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
        assert_eq!(v.frontier.next_season().rare, [0; 3]);
        assert!(order(&mut g, Order::Return));
        let v = g.voyage.as_mut().unwrap();
        let before = v.ports[0].trust;
        let length = v.frontier.trip.as_ref().unwrap().path.len();
        for i in 1..length {
            v.frontier.step(g.tick + i as u64, true, &mut v.ports);
        }
        assert_eq!(v.ports[0].trust, before + 2);
        assert!(v.frontier.trip.is_none());
        assert_eq!(v.frontier.next_season().rare, [3, 0, 0]);
        assert_eq!(v.frontier.next_season().known, [7, 0, 0]);
        assert_eq!(v.frontier.next_season().ready, [0; 3]);
    }
    #[test]
    fn relics_apply_in_the_main_world() {
        for (item, kind) in ["wolf", "ore", "ruin"].iter().enumerate() {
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
            expected[item] += [2, -2, 5][item];
            assert_eq!(run(Some(item)), expected);
        }
    }
    #[test]
    fn old_saves_and_bad_commands() {
        let mut g = world(19);
        let mut old = serde_json::json!(g);
        old["schema"] = 22.into();
        old["voyage"].as_object_mut().unwrap().remove("frontier");
        g = storage::decode(&serde_json::to_vec(&old).unwrap()).unwrap();
        assert_eq!(g.schema, storage::LATEST);
        assert_eq!(chart(&g).rare, [0; 3]);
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
