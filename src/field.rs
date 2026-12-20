//! An expedition runs between two letters. Only the assigned traveler leaves
//! their usual routine. The player can take over at either decision.
use crate::{sim::Game, voyage::Voyage, world::Map};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
#[path = "rubbing.rs"]
mod rubbing;

pub const START: [u8; 6] = [2, 4, 9, 13, 18, 20];
type Stop = (u8, &'static str);
// Destination, optional waypoint. The detour obtains evidence at a second site.
const STOPS: [(Stop, Stop); 6] = [
    ((2, "village"), (2, "ruin")),
    ((1, "tower"), (3, "tower")),
    ((3, "village"), (1, "village")),
    ((4, "ruin"), (4, "village")),
    ((2, "tower"), (4, "tower")),
    ((5, "ruin"), (5, "tower")),
];

#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct Expedition {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rubbing: Option<rubbing::Rubbing>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub departure: Option<Dispatch>,
    pub id: usize,
    pub opened: u64,
    pub agent: Option<usize>,
    pub detour: bool,
    pub via: Option<u64>,
    pub arrived: Option<u64>,
    pub deadline: u64,
    pub answer: Option<u8>,
    pub closed: Option<u64>,
}
#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct Journal {
    pub missions: Vec<Expedition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strategy: Option<Strategy>,
}
#[derive(Clone, Serialize, Deserialize, Debug, Default, PartialEq)]
pub struct Strategy {
    pub priority: u8,
    pub lamps: bool,
    pub revision: u32,
}
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Dispatch {
    pub tick: u64,
    pub expected: u64,
    pub lamp: bool,
    pub saved: u64,
    pub automatic: bool,
    pub priority: u8,
}
#[derive(Clone, Copy, Serialize, Debug)]
struct Estimate {
    free: bool,
    direct: u64,
    detour: u64,
    lit_direct: u64,
    lit_detour: u64,
    charges: u8,
}
#[derive(Clone, Copy)]
struct Trip {
    agent: usize,
    detour: bool,
    lamp: bool,
    eta: u64,
    saved: u64,
}
impl Estimate {
    fn trip(&self, agent: usize, detour: bool, lamp: bool) -> Option<Trip> {
        let (normal, lit) = if detour {
            (self.detour, self.lit_detour)
        } else {
            (self.direct, self.lit_direct)
        };
        if !self.free || lamp && (self.charges == 0 || lit >= normal) {
            return None;
        }
        Some(Trip {
            agent,
            detour,
            lamp,
            eta: if lamp { lit } else { normal },
            saved: if lamp { normal - lit } else { 0 },
        })
    }
}
impl Expedition {
    pub fn pending(&self) -> bool {
        self.closed.is_none()
    }
    pub fn question(&self) -> bool {
        self.pending() && (self.agent.is_none() || self.arrived.is_some())
    }
    fn target(&self, map: &Map) -> usize {
        let (end, via) = STOPS[self.id];
        let (island, kind) = if self.detour && self.via.is_none() {
            via
        } else {
            end
        };
        let site = map.landmark(island, kind);
        map.sites.iter().position(|s| s.id == site.id).unwrap()
    }
    fn route(&self, g: &mut Game) {
        let a = &mut g.agents[self.agent.unwrap()];
        a.cancel();
        let i = self.target(&g.map);
        let s = &g.map.sites[i];
        a.dest = Some(i);
        a.path = g.map.path(a.pos, s.pos);
        a.reason = format!("实地调查 · {}", s.name);
        a.note(g.tick, a.reason.clone());
        a.revision += 1;
    }
    fn valid(&self, g: &Game) -> bool {
        let t = g.tick;
        self.opened <= t
            && self
                .rubbing
                .as_ref()
                .map_or(true, |r| self.arrived.is_some() && r.valid(self.id))
            && self.departure.as_ref().map_or(true, |d| {
                self.agent.is_some()
                    && d.tick >= self.opened
                    && d.tick <= t
                    && d.expected > d.tick
                    && d.expected - d.tick < 100_000
                    && d.saved < 100_000
                    && d.lamp == (d.saved > 0)
                    && d.priority <= 2
                    && self.arrived.map_or(true, |a| a > d.tick)
                    && self.via.map_or(true, |a| a > d.tick)
                    && (!d.automatic || d.tick >= self.opened + 20)
            })
            && self.deadline > self.opened
            && self.deadline - self.opened <= 500
            && self.answer.is_some() == self.closed.is_some()
            && self.answer.map_or(true, |x| x <= 1)
            && self
                .closed
                .map_or(true, |c| self.arrived.is_some_and(|a| a <= c) && c <= t)
            && self.arrived.map_or(true, |r| {
                r >= self.via.unwrap_or(self.opened)
                    && r <= t
                    && (!self.detour || self.via.is_some())
            })
            && self
                .via
                .map_or(true, |r| self.detour && r >= self.opened && r <= t)
            && match self.agent {
                None => self.arrived.is_none() && !self.detour,
                Some(i) => {
                    i < 3
                        && (!self.pending()
                            || (g.agents[i].dest == Some(self.target(&g.map))
                                && (self.arrived.is_none() || g.agents[i].path.is_empty())))
                }
            }
    }
}
impl Voyage {
    pub fn field(&self) -> Option<&Expedition> {
        self.journal
            .as_ref()?
            .missions
            .last()
            .filter(|m| m.pending())
    }
    fn field_mut(&mut self) -> Option<&mut Expedition> {
        self.journal
            .as_mut()?
            .missions
            .last_mut()
            .filter(|m| m.pending())
    }
    pub fn field_wait(&self) -> bool {
        self.field().is_some_and(Expedition::question)
    }
    pub fn field_valid(&self, g: &Game) -> bool {
        let Some(book) = &self.journal else {
            return true;
        };
        book.strategy
            .as_ref()
            .map_or(true, |s| s.priority <= 2 && s.revision <= 1_000_000)
            && book.missions.len() == START.iter().filter(|&&e| e < self.event).count()
            && book.missions.iter().enumerate().all(|(id, m)| {
                m.id == id
                    && m.valid(g)
                    && self
                        .history
                        .get(id_to_index(id))
                        .is_some_and(|r| m.opened == r.tick)
                    && (!m.pending()
                        || (self.event == START[id] + 1
                            && !self.waiting
                            && !m.agent.is_some_and(|i| self.contracts.locked(i))))
            })
    }
    pub fn begin_field(&mut self, g: &mut Game, e: u8) {
        let Some(id) = START.iter().position(|&n| n == e) else {
            return;
        };
        let Some(book) = self.journal.as_mut() else {
            return;
        };
        let window = [102, 64, 88, 86, 72, 70][id] + [60, 19, 0][self.difficulty as usize];
        book.missions.push(Expedition {
            id,
            opened: g.tick,
            deadline: g.tick + window,
            ..Default::default()
        });
        if !self.auto {
            self.speed = g.speed.max(1);
            g.speed = 0
        }
    }
    fn fit(&self, g: &Game, id: usize, i: usize) -> i32 {
        let a = &g.agents[i];
        let specialty = match id {
            0 => matches!(a.mind.aim.as_str(), "助人" | "采药") || a.mind.nature == "仁慈",
            1 | 4 => a.mind.aim == "修灯塔" || a.mind.nature == "谨慎",
            2 => a.mind.nature == "精明" || a.mind.aim == "赚钱",
            3 => a.mind.nature == "勇敢" || a.mind.nature == "仁慈",
            _ => a.mind.aim == "探险" || a.mind.nature == "好奇",
        };
        let (island, kind) = STOPS[id].0;
        let distance = crate::world::distance(a.pos, g.map.landmark(island, kind).pos);
        i32::from(specialty) * 65 + a.hp / 2 + a.energy / 5 - i32::try_from(distance).unwrap()
            + i32::from(self.people[i].xp.min(9))
    }
    fn personal(&self, g: &Game, m: &Expedition) -> (usize, bool, u8) {
        let i = m.agent.unwrap_or_else(|| {
            (0..3)
                .filter(|&i| !self.busy(i))
                .max_by_key(|&i| self.fit(g, m.id, i))
                .unwrap()
        });
        let nature = g.agents[i].mind.nature.as_str();
        let route = matches!(nature, "好奇" | "勇敢") && g.agents[i].hp >= 55
            || (nature == "精明" && self.debt > 5);
        (i, route, self.field_preference(g, m, i))
    }
    fn field_preference(&self, g: &Game, m: &Expedition, i: usize) -> u8 {
        let nature = g.agents[i].mind.nature.as_str();
        let alternative = match m.id {
            // A cautious or trading leader keeps field dressings in reserve.
            // An overloaded clinic always takes priority over the squad.
            0 => {
                self.ports[1].patients < 2
                    && (nature != "仁慈"
                        || self.rescues.is_some()
                            && self.ledger.herb <= 2
                            && matches!(g.agents[0].mind.nature.as_str(), "谨慎" | "精明"))
            }
            1 => nature == "精明" || self.ledger.wood < 2,
            2 => self.debt < 4 || nature == "勇敢",
            3 => nature == "仁慈" || self.safe_woods,
            4 => self.ports[1].patients >= 3 || nature == "仁慈",
            _ => self.charts >= 3 && nature != "好奇",
        };
        u8::from(alternative)
    }
    pub fn set_strategy(&mut self, id: usize, revision: u32, priority: u8, lamps: bool) -> bool {
        if priority > 2
            || revision >= 1_000_000
            || !self
                .field()
                .is_some_and(|m| m.id == id && m.agent.is_none())
        {
            return false;
        }
        let book = self.journal.as_mut().unwrap();
        let old = book.strategy.clone().unwrap_or_default();
        if revision != old.revision || (old.priority, old.lamps) == (priority, lamps) {
            return false;
        }
        book.strategy = Some(Strategy {
            priority,
            lamps,
            revision: revision + 1,
        });
        true
    }
    fn strategy(&self) -> Strategy {
        self.journal
            .as_ref()
            .and_then(|b| b.strategy.clone())
            .unwrap_or_default()
    }
    fn field_estimates(&self, g: &Game, m: &Expedition) -> Vec<Estimate> {
        let (end, via) = STOPS[m.id];
        let destination = g.map.landmark(end.0, end.1);
        let waypoint = g.map.landmark(via.0, via.1);
        g.agents
            .iter()
            .enumerate()
            .filter(|_| m.agent.is_none())
            .map(|(j, a)| {
                let forecast = |detour: bool, lamp: bool| {
                    let mut t = g.tick;
                    let mut energy = a.energy;
                    let mut from = a.pos;
                    for site in [detour.then_some(waypoint), Some(destination)]
                        .into_iter()
                        .flatten()
                    {
                        let k = usize::from(site.island) - 1;
                        for p in g.map.path(from, site.pos).into_iter().rev() {
                            t += 1;
                            if !lamp && g.map.tiles[p] < 2 {
                                let rain =
                                    crate::world::hash(g.map.seed ^ (t / 90) as u32) % 5 == 0;
                                t += u64::from(
                                    Self::sea_delay(&g.map, k, t, rain, self.passage(k, t))
                                        .saturating_sub(u32::from(self.people[j].xp >= 9)),
                                );
                            }
                            energy -= 1;
                            if energy <= 0 {
                                energy = 45;
                                t += 10;
                            }
                        }
                        t += 1;
                        from = site.pos;
                    }
                    t - g.tick
                };
                Estimate {
                    free: !self.busy(j),
                    direct: forecast(false, false),
                    detour: forecast(true, false),
                    lit_direct: forecast(false, true),
                    lit_detour: forecast(true, true),
                    charges: self.people[j].lamp,
                }
            })
            .collect()
    }
    fn recommend_trip(&self, g: &Game, m: &Expedition, estimates: &[Estimate]) -> Trip {
        let (favorite, via, _) = self.personal(g, m);
        let policy = self.strategy();
        let personal = estimates[favorite].trip(favorite, via, false).unwrap();
        if policy.priority == 0 {
            return personal;
        }
        let mut best = personal;
        let rank = |t: Trip| {
            let safe = g.tick + t.eta <= m.deadline;
            let preference = self.fit(g, m.id, t.agent);
            // Preserve personal aims among equivalent routes. Lamp use must earn
            // either a deadline or an on-time detour, never just a shorter trip.
            (
                safe,
                safe && policy.priority == 2 && t.detour,
                !t.lamp,
                if safe { 0 } else { -(t.eta as i64) },
                preference,
                t.agent == favorite,
                t.detour == via,
                std::cmp::Reverse(t.eta),
            )
        };
        for (j, e) in estimates.iter().enumerate() {
            for detour in [false, true] {
                for lamp in [false, true] {
                    if lamp && !policy.lamps {
                        continue;
                    }
                    if let Some(trip) = e.trip(j, detour, lamp) {
                        if rank(trip) > rank(best) {
                            best = trip;
                        }
                    }
                }
            }
        }
        best
    }
    pub fn field_info(&self, g: &Game) -> Option<Value> {
        let m = self.field()?;
        let (end, via) = STOPS[m.id];
        let destination = g.map.landmark(end.0, end.1);
        let waypoint = g.map.landmark(via.0, via.1);
        let estimates = self.field_estimates(g, m);
        let (favorite, preferred, _) = self.personal(g, m);
        let (i, detour, lamp) = if let Some(i) = m.agent {
            (i, m.detour, m.departure.as_ref().is_some_and(|d| d.lamp))
        } else {
            let trip = self.recommend_trip(g, m, &estimates);
            (trip.agent, trip.detour, trip.lamp)
        };
        let answer = self.field_preference(g, m, i);
        Some(
            json!({"mission":m,"destination":destination.name,"waypoint":waypoint.name,"estimates":estimates,"suggested":i,"detour":detour,"answer":answer,
              "strategy":self.strategy(),"lamp":lamp,"favorite":favorite,"preferred":preferred,"print":m.impression()}),
        )
    }
    pub fn field_send(&mut self, g: &mut Game, id: usize, i: usize, detour: bool) -> bool {
        self.scout(g, id, i, detour, false)
    }
    pub fn scout(&mut self, g: &mut Game, id: usize, i: usize, detour: bool, lamp: bool) -> bool {
        let Some(m) = self.field().filter(|m| m.id == id && m.agent.is_none()) else {
            return false;
        };
        let estimates = self.field_estimates(g, m);
        let Some(trip) = estimates.get(i).and_then(|e| e.trip(i, detour, lamp)) else {
            return false;
        };
        self.depart_field(g, id, trip, false)
    }
    fn depart_field(&mut self, g: &mut Game, id: usize, trip: Trip, automatic: bool) -> bool {
        let Trip {
            agent: i,
            detour,
            lamp,
            eta,
            saved,
        } = trip;
        let priority = self.strategy().priority;
        if i >= 3 || self.busy(i) || lamp && self.people[i].lamp == 0 {
            return false;
        }
        let Some(m) = self.field_mut().filter(|m| m.id == id && m.agent.is_none()) else {
            return false;
        };
        m.agent = Some(i);
        m.detour = detour;
        m.departure = Some(Dispatch {
            tick: g.tick,
            expected: g.tick + eta,
            lamp,
            saved,
            automatic,
            priority,
        });
        m.route(g);
        if lamp {
            self.people[i].lamp -= 1;
        }
        if g.speed == 0 {
            g.speed = self.speed
        }
        true
    }
    pub fn field_answer(&mut self, g: &mut Game, id: usize, answer: u8) -> bool {
        if answer > 1 {
            return false;
        }
        let Some(m) = self
            .field_mut()
            .filter(|m| m.id == id && m.arrived.is_some())
        else {
            return false;
        };
        let i = m.agent.unwrap();
        let on_time = m.arrived.unwrap() <= m.deadline;
        let evidence = m.via.is_some();
        m.answer = Some(answer);
        m.closed = Some(g.tick);
        let a = &mut g.agents[i];
        a.cancel();
        a.decisions += 1;
        a.revision += 1;
        a.reason = format!(
            "调查完成 · S{:02} · {}",
            id + 1,
            if on_time {
                "及时抵达"
            } else {
                "错过潮窗"
            }
        );
        a.note(g.tick, a.reason.clone());
        self.people[i].xp += 1 + u16::from(evidence);
        let k = usize::from(STOPS[id].0 .0) - 1;
        if on_time {
            self.ports[k].trust += 6;
            a.bag.renown += 3
        } else {
            self.ports[k].patients += 1
        }
        match (id, answer) {
            (0, 0) => {
                self.ports[1].treat(u32::MAX);
                self.people[i].rope += 1;
            }
            (0, _) => self.ledger.herb += 2,
            (1, 0) => {
                self.charts += 1;
                self.people[i].lamp += 1
            }
            (1, _) => self.ledger.wood += 3,
            (2, 0) => self.debt = self.debt.saturating_sub(6),
            (2, _) => {
                self.ledger.ore += 2;
                self.ports[2].route = true
            }
            (3, 0) => {
                self.people[0].armor += 2;
                self.ledger.food += 2
            }
            (3, _) => {
                self.safe_woods = true;
                self.ports[3].trust += 7
            }
            (4, 0) => {
                self.boats += 1;
                self.people[2].rope += 1
            }
            (4, _) => {
                self.ports[1].clinic = true;
                self.garden = true
            }
            (5, 0) => {
                self.charts += 2;
                self.people[2].armor += 2
            }
            _ => {
                self.ports[4].clinic = true;
                self.ports[4].treat(u32::MAX);
                self.ledger.gold += 6
            }
        }
        if evidence {
            match id {
                0 => self.ledger.herb += 2,
                1 => self.ledger.ore += 1,
                2 => self.debt = self.debt.saturating_sub(4),
                3 => self.people[0].rope += 1,
                4 => self.ports[3].route = true,
                _ => self.charts += 1,
            }
        }
        // A report can arrive before the next letter, never after it.
        self.due = self.due.max(g.tick + 12);
        if g.speed == 0 {
            g.speed = self.speed
        }
        true
    }
    pub fn progress_field(&mut self, g: &mut Game) {
        let Some(m) = self.field() else { return };
        let id = m.id;
        if m.question() {
            if self.auto && g.tick >= m.arrived.unwrap_or(m.opened) + 20 {
                if let Some(i) = m.agent {
                    self.field_answer(g, id, self.field_preference(g, m, i));
                } else {
                    let estimates = self.field_estimates(g, m);
                    let trip = self.recommend_trip(g, m, &estimates);
                    self.depart_field(g, id, trip, true);
                }
            }
            return;
        }
        let i = m.agent.unwrap();
        let k = usize::from(m.target_island()) - 1;
        let a = &mut g.agents[i];
        if a.tired > 0 {
            a.tired -= 1;
            return;
        }
        if let Some(p) = a.path.pop() {
            a.pos = p;
            a.energy = (a.energy - 1).max(0);
            a.history.push(p);
            if a.history.len() > 90 {
                a.history.remove(0);
            }
            if !m.departure.as_ref().is_some_and(|d| d.lamp) && g.map.tiles[p] < 2 {
                let rain = crate::world::hash(g.map.seed ^ (g.tick / 90) as u32) % 5 == 0;
                a.tired = Self::sea_delay(&g.map, k, g.tick, rain, self.passage(k, g.tick))
                    .saturating_sub(u32::from(self.people[i].xp >= 9))
            }
            if a.energy == 0 {
                a.energy = 45;
                a.tired += 10
            }
            return;
        }
        let m = self.field_mut().unwrap();
        if m.detour && m.via.is_none() {
            m.via = Some(g.tick);
            m.route(g);
        } else {
            m.arrived = Some(g.tick);
            a.reason = "等待现场决定".into();
            if !self.auto {
                self.speed = g.speed.max(1);
                g.speed = 0
            }
        }
    }
}
impl Expedition {
    fn target_island(&self) -> u8 {
        let (end, via) = STOPS[self.id];
        if self.detour && self.via.is_none() {
            via.0
        } else {
            end.0
        }
    }
}
fn id_to_index(id: usize) -> usize {
    usize::from(START[id] - 1)
}
