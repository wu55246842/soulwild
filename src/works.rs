use crate::{
    sim::Game,
    voyage::{Cargo, Voyage},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Project {
    pub kind: usize,
    pub start: u64,
    pub ready: u64,
    pub cost: Cargo,
}
#[derive(Default, Clone, Serialize, Deserialize, Debug)]
pub struct Works {
    pub revision: u32,
    pub active: Option<Project>,
    pub buildings: [Option<u64>; 4],
    pub output: [u32; 4],
    pub upkeep: u32,
}
impl Works {
    pub fn valid(&self, t: u64) -> bool {
        self.revision < 1000000
            && self.buildings.iter().flatten().all(|v| *v <= t)
            && self.active.as_ref().map_or(true, |p| {
                p.kind < 4
                    && self.buildings[p.kind].is_none()
                    && p.start <= t
                    && p.ready > t
                    && p.ready == p.start + Self::recipe(p.kind).1
                    && p.cost == Self::recipe(p.kind).0
            })
    }
    fn recipe(kind: usize) -> (Cargo, u64) {
        let (wood, ore, herb, gold, duration) = [
            (3, 0, 2, 4, 45),
            (6, 2, 0, 3, 90),
            (4, 3, 0, 6, 80),
            (8, 4, 0, 8, 120),
        ][kind];
        (
            Cargo {
                wood,
                ore,
                herb,
                gold,
                ..Default::default()
            },
            duration,
        )
    }
    pub fn catalog() -> Vec<serde_json::Value> {
        (0..4)
            .map(|k| {
                let (cost, duration) = Self::recipe(k);
                serde_json::json!({"cost":cost,"duration":duration})
            })
            .collect()
    }
}
impl Voyage {
    pub fn commission(&mut self, tick: u64, port: usize, kind: usize, revision: u32) -> bool {
        if port >= 5 || kind > 4 || self.works[port].revision != revision {
            return false;
        }
        let w = &mut self.works[port];
        if kind == 4 {
            let Some(project) = w.active.take() else {
                return false;
            };
            let scale = if tick > project.start + 10 { 2 } else { 1 };
            self.ledger.wood += project.cost.wood / scale;
            self.ledger.ore += project.cost.ore / scale;
            self.ledger.herb += project.cost.herb / scale;
            self.ledger.gold += project.cost.gold / scale;
        } else {
            let (cost, duration) = Works::recipe(kind);
            if !self.ledger.enough(&cost) || w.active.is_some() || w.buildings[kind].is_some() {
                return false;
            }
            self.ledger.pay(&cost);
            w.active = Some(Project {
                kind,
                cost,
                start: tick,
                ready: tick + duration,
            });
        }
        w.revision += 1;
        true
    }
    pub fn industry(&mut self, g: &mut Game) {
        for (i, w) in self.works.iter_mut().enumerate() {
            let p = &mut self.ports[i];
            if w.active.as_ref().is_some_and(|b| g.tick >= b.ready) {
                let project = w.active.take().unwrap();
                w.buildings[project.kind] = Some(g.tick);
                w.revision += 1;
                p.trust += 5;
                match project.kind {
                    0 => p.clinic = true,
                    1 => p.stock[0] += 4,
                    2 => {
                        let tower = g
                            .map
                            .sites
                            .iter_mut()
                            .find(|s| s.island as usize == i + 1 && s.kind == "tower")
                            .unwrap();
                        tower.ready = g.tick + 900;
                        tower.level += 1;
                    }
                    _ => p.route = true,
                }
            }
            if g.tick % 360 != 0 {
                continue;
            }
            for k in 0..4 {
                if w.buildings[k].is_none() {
                    continue;
                }
                if k == 2 {
                    let tower = g
                        .map
                        .sites
                        .iter_mut()
                        .find(|s| s.island as usize == i + 1 && s.kind == "tower")
                        .unwrap();
                    if tower.ready > g.tick + 360 || p.stock[3] == 0 {
                        continue;
                    }
                    p.stock[3] -= 1;
                    p.spent[3] += 1;
                    tower.ready = g.tick + 900;
                    tower.level += 1;
                } else {
                    if p.stock[0] == 0 {
                        continue;
                    }
                    p.stock[0] -= 1;
                    p.spent[0] += 1;
                    match k {
                        0 => {
                            p.stock[2] += 2;
                            self.ledger.herb += 1;
                        }
                        1 => {
                            self.ledger.food += 2;
                            p.stock[1] += 1;
                        }
                        _ => {
                            p.stock[3] += 1;
                            p.cash += 6;
                        }
                    }
                }
                w.upkeep += 1;
                w.output[k] += 1;
            }
        }
    }
}
