//! Optional restorations at the six survey stops. Only clue runs leave the engine.
use crate::{field::Expedition, sim::Game, voyage::Voyage};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
const PRINTS: [&[&str]; 6] = [
    &["..#..", "..#..", "#####", "..#..", "..#.."],
    &["..#..", ".###.", "..#..", ".###.", "#####"],
    &["..##..", ".####.", "##..##", "######", ".####.", "..##.."],
    &[".#..#.", "#.##.#", "......", "..##..", ".####.", "##..##"],
    &[
        "..###..", ".#####.", "#######", "#.#.#.#", "#.#.#.#", "#.#.#.#", "#######",
    ],
    &[
        ".#...#.", "#######", ".#.#.#.", ".#####.", ".#.#.#.", "#######", ".#...#.",
    ],
];
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Rubbing {
    pub revision: u32,
    pub cells: Vec<u8>,
    pub hints: u8,
    pub attempts: u32,
    pub solved: bool,
}
fn ink(id: usize, n: usize) -> bool {
    let p = PRINTS[id];
    p[n / p.len()].as_bytes()[n % p.len()] == b'#'
}
fn runs(iter: impl Iterator<Item = bool>) -> Vec<u8> {
    let mut lengths = vec![];
    let mut current = 0;
    for dark in iter.chain(std::iter::once(false)) {
        if dark {
            current += 1;
        } else if current > 0 {
            lengths.push(current);
            current = 0;
        }
    }
    lengths
}
impl Rubbing {
    fn exact(&self, id: usize) -> bool {
        self.cells
            .iter()
            .enumerate()
            .all(|(i, c)| (*c == 1) == ink(id, i))
    }
    pub fn valid(&self, id: usize) -> bool {
        id < PRINTS.len()
            && self.cells.len() == PRINTS[id].len().pow(2)
            && self.cells.iter().all(|c| *c <= 2)
            && self.hints <= 3
            && self.revision > 0
            && self.revision <= 1_000_000
            && self.revision >= self.attempts.saturating_add(u32::from(self.hints))
            && (!self.solved || self.attempts > 0 && self.exact(id))
    }
}
impl Expedition {
    pub fn impression(&self) -> Option<Value> {
        if self.arrived.is_none() || self.closed.is_some() {
            return None;
        }
        let n = PRINTS[self.id].len();
        let line = |vertical: bool, i: usize| {
            runs((0..n).map(|j| ink(self.id, if vertical { j * n + i } else { i * n + j })))
        };
        let rows: Vec<_> = (0..n).map(|i| line(false, i)).collect();
        let cols: Vec<_> = (0..n).map(|i| line(true, i)).collect();
        Some(json!({"size":n,"rows":rows,"columns":cols,"reward":self.id%3}))
    }
}
impl Voyage {
    pub fn restore_print(
        &mut self,
        g: &mut Game,
        id: usize,
        revision: u32,
        op: u8,
        cell: usize,
    ) -> bool {
        let Some(m) = self
            .journal
            .as_mut()
            .and_then(|b| b.missions.last_mut())
            .filter(|m| m.pending() && m.id == id && m.arrived.is_some() && !self.auto)
        else {
            return false;
        };
        let n = PRINTS[id].len();
        let mut work = m.rubbing.clone().unwrap_or_else(|| Rubbing {
            cells: vec![0; n * n],
            ..Default::default()
        });
        if work.solved || revision != work.revision || revision >= 1_000_000 {
            return false;
        }
        if op >= 3 && cell != 0 {
            return false;
        }
        match op {
            0..=2 if cell < n * n && work.cells[cell] != op => work.cells[cell] = op,
            3 if work.cells.iter().any(|&v| v != 0) => work.cells.fill(0),
            4 if work.hints < 3 => {
                let wrong = work
                    .cells
                    .iter()
                    .enumerate()
                    .find(|(i, c)| **c != 0 && (**c == 1) != ink(id, *i));
                let Some(i) = wrong
                    .map(|(i, _)| i)
                    .or_else(|| (0..n * n).find(|&i| work.cells[i] == 0 && ink(id, i)))
                else {
                    return false;
                };
                work.cells[i] = if ink(id, i) { 1 } else { 2 };
                work.hints += 1;
            }
            5 => {
                work.attempts += 1;
                if work.exact(id) {
                    let i = m.agent.unwrap();
                    let person = &mut self.people[i];
                    let bonus = if work.hints == 0 { 3 } else { 1 };
                    if person.xp >= 59998 || g.agents[i].bag.renown > u32::MAX - bonus {
                        return false;
                    }
                    person.xp += 1;
                    g.agents[i].bag.renown += bonus;
                    let gear = match id % 3 {
                        0 => &mut person.rope,
                        1 => &mut person.lamp,
                        _ => &mut person.armor,
                    };
                    *gear = (*gear + 1).min(99);
                    work.solved = true;
                }
            }
            _ => return false,
        }
        work.revision += 1;
        m.rubbing = Some(work);
        true
    }
}
