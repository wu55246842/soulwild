//! Five island response boards. The travelers advise the local on-duty crew by radio.
//! Paths are replayed on load. Only a finished route can affect the wider world.
use crate::{sim::Game, voyage::Voyage, world::hash};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;

pub const START: [u8; 5] = [3, 10, 12, 14, 19];
// S start, E pier, A safeguard, B secondary aim, K key, P stranded families.
// # cliff, ~ exposed tile. Placement is mirrored by the map seed.
const MAPS: [&[u8; 25]; 5] = [
    b"..A..~.#.~S~.~E.#.#.K.BP.",
    b"KA.~..#.~.S..~E~.#.P..B..",
    b"K~.B..#.#.S.~.E.#.~...AP.",
    b".A.P.~#.#.S.~.E.#~#.K..B.",
    b".B.~..#.#.S.K~E~#.#..PA..",
];
const A: u8 = 1;
const B: u8 = 2;
const P: u8 = 4;
const K: u8 = 8;
const EXIT: u8 = 14;
const LEAVE: u8 = 25;
const EQUIP: u8 = 26;
const MATERIAL: [usize; 5] = [1, 0, 1, 2, 3];
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Watch {
    pub id: usize,
    pub opened: u64,
    pub prepared: bool,
    pub moves: Vec<u8>,
    pub closed: Option<u64>,
    pub advisor: Option<usize>,
    pub automatic: bool,
    pub secured: u8,
    pub loss: u32,
}
#[derive(Clone, Copy, Hash, PartialEq, Eq, Default, Debug)]
struct State {
    at: u8,
    left: u8,
    flags: u8,
}
#[derive(Clone)]
struct Board {
    id: usize,
    tiles: [u8; 25],
    limit: u8,
    phase: u8,
}
#[derive(Clone, Default)]
struct Plan {
    score: i32,
    path: Vec<u8>,
    flags: u8,
    left: u8,
}
impl Board {
    fn new(id: usize, seed: u32, difficulty: u8, prepared: bool) -> Self {
        let h = hash(seed ^ ((id as u32 + 1) * 777));
        let tiles = std::array::from_fn(|i| {
            MAPS[id][if h % 2 == 1 {
                (4 - i / 5) * 5 + i % 5
            } else {
                i
            }]
        });
        Self {
            id,
            tiles,
            limit: [16, 13, 11][difficulty as usize] + 2 * u8::from(prepared),
            phase: ((h >> 3) % 3) as u8,
        }
    }
    fn start(&self) -> State {
        State {
            at: 10,
            left: self.limit,
            flags: 0,
        }
    }
    fn cost(&self, s: State, p: u8) -> Option<u8> {
        if p >= 25
            || s.at == EXIT
            || s.at.abs_diff(p) != 5 && (s.at.abs_diff(p) != 1 || p / 5 != s.at / 5)
        {
            return None;
        }
        let n = match self.tiles[p as usize] {
            b'#' => return None,
            b'B' if s.flags & K == 0 => return None,
            // Post ropes form crossings. A lit furnace makes icy ground passable.
            b'~' if matches!(self.id, 0 | 1) && s.flags & A != 0 => 1,
            // A loaded ore cart is hard to push across broken track.
            b'~' if self.id == 2 && s.flags & B != 0 && s.flags & A == 0 => 4,
            // Rescued fishers lay planks over the mud.
            b'~' if self.id == 3 && s.flags & P != 0 => 1,
            // Buoy data reveals the reef's one-way current.
            b'~' if self.id == 4 && (s.flags & A != 0 || p == s.at + 1) => 1,
            b'~' => {
                if (s.left + self.phase + p) % 3 == 0 {
                    3
                } else {
                    2
                }
            }
            _ => 1,
        };
        (s.left >= n).then_some(n)
    }
    fn step(&self, s: State, p: u8) -> Option<State> {
        let mut left = s.left.checked_sub(self.cost(s, p)?)?;
        // Picking up the emergency fuel restores warmth once. The flag is
        // monotone, so the planner cannot generate a positive-energy cycle.
        if self.id == 1 && self.tiles[p as usize] == b'K' && s.flags & K == 0 {
            left += 2;
        }
        let flags = s.flags
            | match self.tiles[p as usize] {
                b'A' => A,
                b'B' => B,
                b'P' => P,
                b'K' => K,
                _ => 0,
            };
        Some(State { at: p, left, flags })
    }
    fn legs(&self, s: State) -> impl Iterator<Item = (u8, State)> + '_ {
        [
            s.at.wrapping_sub(1),
            s.at + 1,
            s.at.wrapping_sub(5),
            s.at + 5,
        ]
        .into_iter()
        .filter_map(move |p| self.step(s, p).map(|x| (p, x)))
    }
    fn plan(&self, s: State, w: [i32; 4], memo: &mut HashMap<State, Option<Plan>>) -> Option<Plan> {
        if s.at == EXIT {
            let score = i32::from(s.left) * w[3]
                + [A, B, P]
                    .into_iter()
                    .enumerate()
                    .map(|(i, f)| if s.flags & f != 0 { w[i] } else { 0 })
                    .sum::<i32>();
            return Some(Plan {
                score,
                flags: s.flags,
                left: s.left,
                path: vec![],
            });
        }
        if let Some(best) = memo.get(&s) {
            return best.clone();
        }
        let best = self
            .legs(s)
            .filter_map(|(p, n)| {
                let mut plan = self.plan(n, w, memo)?;
                plan.path.insert(0, p);
                Some(plan)
            })
            .max_by_key(|x| (x.score, std::cmp::Reverse(x.path.len()), x.left));
        memo.insert(s, best.clone());
        best
    }
}
impl Watch {
    fn replay(&self, b: &Board) -> Option<(State, bool)> {
        let mut s = b.start();
        let mut done = false;
        if self.moves.len() > 24 {
            return None;
        }
        for (i, &p) in self.moves.iter().enumerate() {
            if done {
                return None;
            }
            match p {
                LEAVE => done = true,
                EQUIP if i == 0 => s.left += 3,
                _ => {
                    s = b.step(s, p)?;
                    done = s.at == EXIT || b.legs(s).next().is_none();
                }
            }
        }
        Some((s, done))
    }
    pub fn hazard(&self, t: u64) -> bool {
        self.secured & A == 0 && self.closed.is_some_and(|c| c <= t && t < c + 720)
    }
}
impl Voyage {
    pub fn alerts_valid(&self, g: &Game) -> bool {
        let Some(list) = &self.alerts else {
            return true;
        };
        if self.difficulty > 2
            || self.harbors.is_none()
            || list.len() != START.iter().filter(|e| **e < self.event).count()
        {
            return false;
        }
        list.iter().enumerate().all(|(i, r)| {
            if r.id != i
                || r.opened > g.tick
                || self.history.get(START[i] as usize - 1).map(|x| x.tick) != Some(r.opened)
                || r.advisor.is_some_and(|a| a >= 3)
                || r.automatic && r.advisor.is_none()
            {
                return false;
            }
            let b = Board::new(i, g.map.seed, self.difficulty, r.prepared);
            let Some((s, done)) = r.replay(&b) else {
                return false;
            };
            if done != r.closed.is_some() || r.secured != if s.at == EXIT { s.flags & 7 } else { 0 }
            {
                return false;
            }
            if let Some(t) = r.closed {
                t >= r.opened
                    && t <= g.tick
                    && self
                        .history
                        .get(START[i] as usize)
                        .map_or(true, |x| t <= x.tick)
                    && (r.loss == 0 || i == 1 && r.loss <= 4 && r.secured & A == 0)
            } else {
                self.event == START[i] + 1
                    && !self.waiting
                    && r.advisor.is_none()
                    && r.loss == 0
                    && !self.field_wait()
                    && self.distress().is_none()
            }
        })
    }
    pub fn watch(&self) -> Option<&Watch> {
        self.alerts.as_ref()?.last().filter(|r| r.closed.is_none())
    }
    pub fn risk(&self, k: usize, t: u64) -> bool {
        self.alerts
            .as_ref()
            .and_then(|v| v.get(k))
            .is_some_and(|r| r.hazard(t))
    }
    pub fn passage(&self, k: usize, t: u64) -> bool {
        (!self.ports[k].route && !(k == 0 && self.temporary_marker(t)))
            || self.risk(0, t)
            || k == 4 && self.risk(4, t)
    }
    pub fn begin_watch(&mut self, g: &mut Game, event: u8) {
        let Some(i) = START.iter().position(|&e| e == event) else {
            return;
        };
        if self.alerts.is_none() {
            return;
        }
        let prepared = match i {
            0 => self.warehouse || self.works[0].buildings[1].is_some(),
            1 => self.garden || self.ports[1].clinic && self.ports[1].stock[2] >= 2,
            2 => self.ports[2].stock[1] >= 12,
            3 => self.safe_woods,
            _ => self.charts >= 3 || self.dock,
        } || self
            .harbors
            .as_ref()
            .is_some_and(|h| h.staff[i].until > g.tick);
        self.alerts.as_mut().unwrap().push(Watch {
            id: i,
            opened: g.tick,
            prepared,
            moves: vec![],
            closed: None,
            advisor: None,
            automatic: false,
            secured: 0,
            loss: 0,
        });
        if !self.auto {
            self.speed = g.speed.max(1);
            g.speed = 0;
        }
    }
    fn weights(&self, g: &Game, i: usize, k: usize) -> [i32; 4] {
        let a = &g.agents[i];
        let mut w = match a.mind.nature.as_str() {
            "仁慈" => [38, 12, 76, 1],
            "好奇" => [24, 65, 21, 1],
            "勇敢" => [45, 28, 35, 0],
            "精明" => [26, 60, 18, 2],
            _ => [70, 15, 35, 4],
        };
        if self.ports[k].patients >= 3 {
            w[2] += 18;
        }
        if self.callings.as_ref().is_some_and(|x| x[i].home() == k) {
            w[0] += 30;
        }
        w
    }
    fn leader(&self, g: &Game, k: usize, plans: &[Option<Plan>]) -> usize {
        (0..3)
            .max_by_key(|&i| {
                let Some(p) = &plans[i] else {
                    return (-1, std::cmp::Reverse(i));
                };
                let urgent = self.ports[k].patients >= 3;
                let home = self.callings.as_ref().is_some_and(|cs| cs[i].home() == k);
                let local = self
                    .harbors
                    .as_ref()
                    .map_or(0, |h| h.staff[k].met[i].min(3) as i32);
                let aid = match k {
                    0 => "修灯塔",
                    1 => "助人",
                    2 => "采矿",
                    3 => "伐木",
                    _ => "探险",
                };
                let score = 55 * i32::from(p.flags & A != 0)
                    + 25 * i32::from(p.flags & B != 0)
                    + if p.flags & P == 0 {
                        0
                    } else if urgent {
                        85
                    } else {
                        40
                    }
                    + i32::from(p.left)
                    + i32::from(self.people[i].xp.min(8))
                    + 15 * i32::from(home)
                    + 10 * i32::from(g.agents[i].mind.aim == aid)
                    + local * 4;
                (score, std::cmp::Reverse(i))
            })
            .unwrap()
    }
    fn proposals(&self, g: &Game, r: &Watch, b: &Board, s: State) -> [Option<Plan>; 3] {
        std::array::from_fn(|i| b.plan(s, self.weights(g, i, r.id), &mut HashMap::new()))
    }
    pub fn watch_info(&self, g: &Game) -> Option<Value> {
        let r = self.watch()?;
        let i = r.id;
        let b = Board::new(i, g.map.seed, self.difficulty, r.prepared);
        let s = r.replay(&b)?.0;
        let proposed = self.proposals(g, r, &b, s);
        let leader = self.leader(g, i, &proposed);
        let plans: Vec<_> = proposed
            .into_iter()
            .enumerate()
            .map(|(j, plan)| {
                let weights = self.weights(g, j, i);
                let priority = (0..3).max_by_key(|&x| weights[x]).unwrap();
                plan.map(
                    |p| json!({"path":p.path,"left":p.left,"flags":p.flags&7,"priority":priority}),
                )
            })
            .collect();
        let supply = MATERIAL[i];
        Some(
            json!({"id":i,"at":s.at,"left":s.left,"flags":s.flags,"tiles":String::from_utf8_lossy(&b.tiles),"phase":b.phase,
            "costs":(0..25).map(|p|b.cost(s,p)).collect::<Vec<_>>(),"plans":plans,"leader":leader,
            "stock":self.ports[i].stock[supply],"material":supply,"equip":r.moves.is_empty()&&self.ports[i].stock[supply]>=2}),
        )
    }
    pub fn direct(&mut self, g: &mut Game, id: usize, turn: usize, order: u8, auto: bool) -> bool {
        let Some(r) = self.watch() else {
            return false;
        };
        if id != r.id || turn != r.moves.len() || order > 29 || auto && order < 27 {
            return false;
        }
        let b = Board::new(id, g.map.seed, self.difficulty, r.prepared);
        let mut s = r.replay(&b).unwrap().0;
        let advisor = order.checked_sub(27).map(usize::from);
        let mut path = vec![order];
        if let Some(a) = advisor {
            match b.plan(s, self.weights(g, a, id), &mut HashMap::new()) {
                Some(p) => path = p.path,
                None if auto => path = vec![LEAVE],
                None => return false,
            }
        }
        if order == EQUIP {
            let k = MATERIAL[id];
            let port = &mut self.ports[id];
            if turn != 0 || port.stock[k] < 2 {
                return false;
            }
            port.stock[k] -= 2;
            port.spent[k] += 2;
        } else if path[0] != LEAVE {
            for &p in &path {
                let Some(next) = b.step(s, p) else {
                    return false;
                };
                s = next;
            }
        }
        let r = self.alerts.as_mut().unwrap().last_mut().unwrap();
        let abort = path[0] == LEAVE;
        r.moves.extend(path);
        if !abort && s.at != EXIT && b.legs(s).next().is_some() {
            return true;
        }
        r.closed = Some(g.tick);
        r.automatic = auto;
        r.advisor = advisor;
        r.secured = if s.at == EXIT { s.flags & 7 } else { 0 };
        let ok = r.secured;
        let port = &mut self.ports[id];
        if ok & A == 0 {
            if id == 1 {
                let q = port.stock[2].min(4);
                port.stock[2] -= q;
                port.spent[2] += u64::from(q);
                r.loss = q;
            }
            port.goodwill(-3);
        } else {
            port.goodwill(5);
        }
        if ok & P != 0 {
            port.treat(2);
            port.goodwill(5);
        } else {
            port.patients = (port.patients + 1).min(10);
        }
        if ok & B != 0 {
            match id {
                0 => self.repairs += 1,
                1 => port.clinic = true,
                2 => self.ledger.ore += 2,
                3 => self.ledger.wood += 3,
                _ => self.charts += 1,
            }
        }
        if let Some(i) = advisor.filter(|_| ok != 0) {
            self.people[i].xp += 1;
        }
        if g.speed == 0 {
            g.speed = self.speed;
        }
        true
    }
    pub fn auto_watch(&mut self, g: &mut Game) {
        let Some(r) = self.watch() else { return };
        if self.auto && g.tick >= r.opened + 20 {
            let b = Board::new(r.id, g.map.seed, self.difficulty, r.prepared);
            let i = self.leader(g, r.id, &self.proposals(g, r, &b, r.replay(&b).unwrap().0));
            self.direct(g, r.id, r.moves.len(), 27 + i as u8, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn safe_and_rescue_paths_exist_without_purchases() {
        for id in 0..5 {
            for difficulty in 0..=2 {
                for seed in [0, 741, 49283, u32::MAX] {
                    for phase in 0..3 {
                        let mut b = Board::new(id, seed, difficulty, false);
                        b.phase = phase;
                        for (flag, w) in [(A, [9, 0, 0, 0]), (P, [0, 0, 9, 0])] {
                            let plan = b.plan(b.start(), w, &mut HashMap::new()).unwrap();
                            assert_eq!(plan.flags & flag, flag, "{id} {difficulty} {phase} {seed}");
                            let mut s = b.start();
                            for p in plan.path {
                                s = b.step(s, p).unwrap();
                            }
                            assert_eq!(s.at, EXIT);
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn gate_and_walls_require_a_real_route() {
        let b = Board::new(0, 0, 1, false);
        let pos = b.tiles.iter().position(|&k| k == b'B').unwrap() as u8;
        let mut s = State {
            at: pos - 1,
            left: 4,
            flags: 0,
        };
        assert!(b.step(s, pos).is_none());
        s.flags = K;
        assert!(b.step(s, pos).is_some());
        assert!(b.step(b.start(), 9).is_none());
        assert!(b.step(b.start(), 255).is_none());
    }
    #[test]
    fn unique_terrain_interactions_and_no_repeated_fuel() {
        for (id, flag, cost) in [(0, A, 1), (1, A, 1), (2, B, 4), (3, P, 1), (4, A, 1)] {
            let b = Board::new(id, 741, 1, false);
            let tide = b.tiles.iter().position(|&c| c == b'~').unwrap() as u8;
            let at = if tide >= 5 { tide - 5 } else { tide + 5 };
            let s = State {
                at,
                left: 8,
                flags: flag,
            };
            assert_eq!(b.cost(s, tide), Some(cost));
            assert_ne!(b.cost(State { flags: 0, ..s }, tide), Some(cost));
            if id == 1 {
                let key = b.tiles.iter().position(|&c| c == b'K').unwrap() as u8;
                let start = State {
                    at: key + 1,
                    left: 5,
                    flags: 0,
                };
                let next = b.step(start, key).unwrap();
                assert_eq!(next.left, 6);
                let back = b.step(next, start.at).unwrap();
                assert_eq!(b.step(back, key).unwrap().left, 4);
            }
        }
    }
}
