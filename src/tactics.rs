//! Short, deterministic rescue and sluice missions. The save contains only
//! the player's actions. The engine reconstructs terrain and all rewards.
use super::Encounter;
use crate::{sim::Game, voyage::Voyage, world::hash};
use serde::Serialize;
use serde_json::{json, Value};

const START: u8 = 30;
const END: u8 = 5;
pub const ENTER: u8 = 11;
pub const FLEE: u8 = 10;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct Board {
    pos: u8,
    targets: [u8; 3],
    walls: [u8; 6],
    star: u8,
    bonus: bool,
    found: u8,
    turn: u8,
    limit: u8,
    hearts: u8,
    hits: u8,
    guard: bool,
    won: bool,
    lost: bool,
}
#[derive(Clone, Copy)]
struct Rules {
    wolf: bool,
    phase: u8,
    level: u8,
}
impl Rules {
    fn new(seed: u32, event: u8, level: u8) -> Self {
        Self {
            wolf: event == 17,
            phase: (hash(seed ^ u32::from(event)) % 12) as u8,
            level,
        }
    }
    fn start(self) -> Board {
        let (walls, mut targets, star) = if self.wolf {
            ([2, 8, 15, 19, 22, 33], [25, 6, 17], 35)
        } else {
            ([1, 9, 13, 16, 20, 27], [31, 7, 23], 0)
        };
        if self.phase % 2 == 1 {
            targets[1] = if self.wolf { 0 } else { 2 };
        }
        if self.phase % 3 == 1 {
            targets[2] = if self.wolf { 29 } else { 11 };
        }
        Board {
            pos: START,
            targets,
            walls,
            star,
            bonus: false,
            found: 0,
            turn: 0,
            limit: [32, 28, 25][self.level as usize],
            hearts: 4 - self.level,
            hits: 0,
            guard: true,
            won: false,
            lost: false,
        }
    }
    fn push(self, turn: u8) -> i8 {
        if self.wolf {
            return 0;
        }
        match (turn + self.phase) % 4 {
            0 => 1,
            2 => -1,
            _ => 0,
        }
    }
    fn danger(self, turn: u8, p: u8) -> bool {
        let t = turn + self.phase;
        let (x, y) = (p % 6, p / 6);
        if self.wolf {
            y == (t * 5 + 2) % 6 || x == (t + 1) % 6 && (y + t) % 2 == 0
        } else {
            x == (t + 3) % 6 || (y == t % 6 && x % 2 == 0)
        }
    }
    fn cells(self, turn: u8) -> Vec<u8> {
        (0..36).filter(|&p| self.danger(turn, p)).collect()
    }
    fn drift(self, b: &Board, p: u8) -> u8 {
        if !matches!(p / 6, 2 | 4) {
            return p;
        }
        let next = match self.push(b.turn) {
            1 if p % 6 < 5 => p + 1,
            -1 if p % 6 > 0 => p - 1,
            _ => p,
        };
        if b.walls.contains(&next) {
            p
        } else {
            next
        }
    }
    fn step(self, b: &mut Board, op: u8) -> bool {
        if b.won || b.lost || op > FLEE {
            return false;
        }
        if op == FLEE {
            b.lost = true;
            return true;
        }
        let shield = op >= 5;
        if shield && !b.guard {
            return false;
        }
        let p = b.pos;
        let dest = match op % 5 {
            0 if p >= 6 => p - 6,
            1 if p % 6 < 5 => p + 1,
            2 if p < 30 => p + 6,
            3 if p % 6 > 0 => p - 1,
            4 => p,
            _ => return false,
        };
        if b.walls.contains(&dest) {
            return false;
        }
        if shield {
            b.guard = false;
        }
        b.pos = if shield { dest } else { self.drift(b, dest) };
        if !shield && self.danger(b.turn, b.pos) {
            b.hearts -= 1;
            b.hits += 1;
        }
        b.turn += 1;
        if b.hearts > 0 {
            for (i, t) in b.targets.iter().enumerate() {
                if b.pos == *t {
                    b.found |= 1 << i;
                }
            }
            if b.pos == b.star {
                b.bonus = true;
            }
            b.won = b.found == 7 && b.pos == END;
        }
        b.lost = !b.won && (b.turn >= b.limit || b.hearts == 0);
        true
    }
    fn replay(self, trace: &[u8]) -> Option<Board> {
        let mut b = self.start();
        if trace.len() > usize::from(b.limit) {
            return None;
        }
        for &op in trace {
            if !self.step(&mut b, op) {
                return None;
            }
        }
        Some(b)
    }
}
impl Encounter {
    pub fn tactical_valid(&self, seed: u32, level: u8) -> bool {
        let Some(trace) = self.tactics.as_ref() else {
            return true;
        };
        if level > 2 || self.required != level + 2 || !self.plays.is_empty() {
            return false;
        }
        Rules::new(seed, self.event, level)
            .replay(trace)
            .is_some_and(|b| {
                b.won == self.cleared
                    && b.lost == self.retreat
                    && self.damage >= 0
                    && self.damage <= i32::from(b.hits) * 4
                    && (if b.won {
                        self.progress == self.required
                    } else {
                        self.progress <= 1
                    })
                    && (b.won || b.lost || self.damage == 0)
            })
    }
}
impl Voyage {
    pub fn tactical_active(&self) -> bool {
        self.challenging() && self.encounters.last().is_some_and(|c| c.tactics.is_some())
    }
    pub fn tactics_info(&self, g: &Game) -> Option<Value> {
        let c = self.encounters.last()?;
        if c.event != self.event {
            return None;
        }
        let r = Rules::new(g.map.seed, c.event, self.difficulty);
        let trace = c.tactics.as_ref()?;
        let b = r.replay(trace)?;
        let options: Vec<_> = (0..10)
            .map(|op| {
                let mut t = b.clone();
                r.step(&mut t, op)
                    .then_some(json!({"pos":t.pos,"hurt":t.hits>b.hits,"won":t.won,"lost":t.lost}))
            })
            .collect();
        Some(
            json!({"board":b,"exit":END,"current":r.push(b.turn),"danger":r.cells(b.turn),
            "next":r.cells(b.turn+1),"futureCurrent":r.push(b.turn+1),"options":options,"revision":trace.len()}),
        )
    }
    pub fn maneuver(&mut self, g: &mut Game, revision: usize, op: u8) -> bool {
        if self.auto || !self.waiting || !self.challenging() {
            return false;
        }
        let c = self.encounters.last_mut().unwrap();
        if !c.plays.is_empty() {
            return false;
        }
        if op == ENTER {
            if revision != 0 || c.tactics.is_some() {
                return false;
            }
            c.tactics = Some(vec![]);
            return true;
        }
        let Some(trace) = c.tactics.as_mut() else {
            return false;
        };
        if trace.len() != revision {
            return false;
        }
        let r = Rules::new(g.map.seed, c.event, self.difficulty);
        let Some(mut b) = r.replay(trace) else {
            return false;
        };
        if !r.step(&mut b, op) {
            return false;
        }
        trace.push(op);
        if !b.won && !b.lost {
            return true;
        }
        let i = if r.wolf { 0 } else { 2 };
        let a = &mut g.agents[i];
        c.damage = (i32::from(b.hits) * 4).min((a.hp - 1).max(0));
        a.hp -= c.damage;
        c.cleared = b.won;
        c.retreat = b.lost;
        if b.won {
            c.progress = c.required;
            self.people[i].xp += 2;
            a.bag.renown += if b.bonus { 7 } else { 4 };
            if r.wolf {
                self.safe_woods = true;
            } else {
                self.charts += 1;
            }
        } else {
            a.cancel();
            a.dest = g
                .map
                .sites
                .iter()
                .position(|s| s.kind == "village" && s.island == 1);
            a.path = g.map.path(a.pos, g.map.landmark(1, "village").pos);
            a.reason = "撤回苇风镇疗伤".into();
            a.note(g.tick, a.reason.clone());
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};
    #[test]
    fn every_mission_has_a_flawless_path() {
        let mut counts = [0; 2];
        for wolf in [true, false] {
            for level in 0..3 {
                for phase in 0..12 {
                    let rules = Rules { wolf, level, phase };
                    let mut seen = HashSet::new();
                    let mut queue = VecDeque::from([rules.start()]);
                    let mut solved = false;
                    let mut bonus = false;
                    while let Some(b) = queue.pop_front() {
                        if !seen.insert((b.pos, b.turn, b.guard, b.bonus, b.found)) {
                            continue;
                        }
                        for op in 0..10 {
                            let mut next = b.clone();
                            if !rules.step(&mut next, op) || next.lost || next.hits > 0 {
                                continue;
                            }
                            if next.won {
                                solved = true;
                                bonus |= next.bonus;
                            } else {
                                queue.push_back(next);
                            }
                        }
                        if bonus {
                            break;
                        }
                    }
                    assert!(solved, "wolf={wolf}, phase={phase}, difficulty={level}");
                    counts[usize::from(wolf)] += u32::from(bonus);
                }
            }
        }
        println!("bonus routes without damage {counts:?}");
        assert_eq!(counts, [36, 36]);
    }
    #[test]
    fn quit_and_spent_guard_cannot_be_replayed() {
        let r = Rules::new(741, 17, 2);
        let b = r.replay(&[9]).unwrap();
        assert!(!b.guard && b.turn == 1);
        for invalid in [&[9, 5][..], &[10, 0], &[3], &[11], &[2], &[255]] {
            assert!(r.replay(invalid).is_none());
        }
        assert!(r.replay(&[10]).unwrap().lost);
    }
}
