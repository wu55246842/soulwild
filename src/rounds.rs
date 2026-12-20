//! Green Sun: three optional, persistent local relief rosters. No time passes at the planning table.
use crate::{
    sim::Game,
    voyage::{Cargo, Voyage},
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const STOPS: [u8; 3] = [2, 10, 19];
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Visit {
    pub event: u8,
    pub tick: u64,
    pub port: usize,
    pub agent: usize,
    pub kit: u8,
    pub cost: Cargo,
    pub before: u32,
    pub served: u32,
    pub trust: i32,
    pub opened: bool,
    pub repeat: bool,
    pub recommendation: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Roster {
    pub event: u8,
    pub tick: u64,
    pub ports: [usize; 3],
    pub arrivals: [u32; 3],
    pub visits: Vec<Visit>,
}

impl Roster {
    pub fn missed(&self) -> Option<usize> {
        self.ports
            .iter()
            .copied()
            .find(|p| !self.visits.iter().any(|r| r.port == *p))
    }
}
fn roster(event: u8, old: &[Roster], late: bool, level: u8) -> ([usize; 3], [u32; 3]) {
    let returning = old.last().and_then(Roster::missed);
    let order = match event {
        2 => [1, 0, 2, 3, 4],
        10 => [1, 3, 4, 0, 2],
        _ => [1, 0, 2, 4, 3],
    };
    let mut ids = order;
    if let Some(k) = returning {
        if let Some(pos) = ids.iter().position(|i| *i == k) {
            ids[..=pos].rotate_right(1);
        }
    }
    let ports = [ids[0], ids[1], ids[2]];
    let arrivals = ports.map(|p| {
        1 + u32::from(level == 2)
            + u32::from(returning == Some(p))
            + u32::from(event == 10 && p == 1 && late)
    });
    (ports, arrivals)
}
fn price(kit: u8) -> Cargo {
    let mut cost = Cargo::default();
    if kit == 1 {
        cost.herb = 1;
    }
    if kit == 2 {
        cost.wood = 2;
    }
    cost
}
fn impact(kit: u8, queue: u32, repeat: bool) -> (u32, i32) {
    let continuity = u32::from(repeat);
    (
        queue.min(if kit == 1 { 3 } else { 1 } + continuity),
        [1, 2, 4][kit as usize] + continuity as i32,
    )
}
impl Voyage {
    pub fn community_clinic(&self) -> Option<usize> {
        let mut staffed = [false; 5];
        for visit in self.rounds.iter().flat_map(|row| &row.visits) {
            if visit.repeat && staffed[visit.port] {
                return Some(visit.port);
            }
            staffed[visit.port] |= visit.opened;
        }
        None
    }
    fn round_roster(&self, event: u8, old: &[Roster]) -> ([usize; 3], [u32; 3]) {
        let late = self
            .fleet
            .as_ref()
            .and_then(|f| f.on_time)
            .is_some_and(|x| !x[0]);
        roster(event, old, late, self.difficulty)
    }
    pub fn rounds_valid(&self, g: &Game) -> bool {
        if self.rounds.is_empty() {
            return true;
        }
        if g.schema < 12 || self.journal.is_none() || self.rounds.len() > 3 {
            return false;
        }
        for (n, row) in self.rounds.iter().enumerate() {
            if !STOPS.contains(&row.event)
                || row.event > self.event
                || row.tick > g.tick
                || (n > 0 && self.rounds[n - 1].event >= row.event)
                || (row.event == self.event && (!self.waiting || row.tick < self.opened))
                || row.tick < self.history[row.event as usize - 2].tick
                || self
                    .history
                    .get(row.event as usize - 1)
                    .is_some_and(|r| r.tick < row.tick)
                || (row.ports, row.arrivals) != self.round_roster(row.event, &self.rounds[..n])
                || !(1..=2).contains(&row.visits.len())
            {
                return false;
            }
            for (j, r) in row.visits.iter().enumerate() {
                if r.agent >= 3
                    || r.kit >= 3
                    || r.event != row.event
                    || r.tick < row.tick
                    || r.tick > g.tick
                    || !row.ports.contains(&r.port)
                    || r.before == 0
                    || r.before >= 1000
                    || (j == 0 && r.tick != row.tick)
                    || (j > 0
                        && (row.visits[0].port == r.port
                            || row.visits[0].agent == r.agent
                            || row.visits[0].tick > r.tick))
                    || self
                        .history
                        .get(row.event as usize - 1)
                        .is_some_and(|x| r.tick > x.tick)
                    || r.cost != price(r.kit)
                    || (r.opened != (r.kit == 2))
                    || (r.served, r.trust) != impact(r.kit, r.before, r.repeat)
                    || r.repeat
                        != self.rounds[..n]
                            .iter()
                            .flat_map(|o| &o.visits)
                            .any(|x| x.port == r.port && x.agent == r.agent)
                {
                    return false;
                }
            }
        }
        true
    }
    fn roster_now(&self) -> Option<Roster> {
        if !self.waiting
            || self.auto
            || !STOPS.contains(&self.event)
            || self.journal.is_none()
            || self.field().is_some()
            || self.distress().is_some()
            || self.watch().is_some()
        {
            return None;
        }
        if let Some(row) = self.rounds.last().filter(|x| x.event == self.event) {
            return Some(row.clone());
        }
        let (ports, arrivals) = self.round_roster(self.event, &self.rounds);
        Some(Roster {
            event: self.event,
            tick: 0,
            ports,
            arrivals,
            visits: vec![],
        })
    }
    fn proposal(
        &self,
        g: &Game,
        row: &Roster,
        agent: usize,
        port: usize,
        kit: u8,
    ) -> Option<Visit> {
        if agent >= 3
            || kit >= 3
            || self.busy(agent)
            || !crate::sim::Mind::allowed_goals(&g.agents[agent].persona).contains(&"助人")
            || row.visits.len() >= 2
            || row
                .visits
                .iter()
                .any(|r| r.agent == agent || r.port == port)
        {
            return None;
        }
        let idx = row.ports.iter().position(|p| *p == port)?;
        let cost = price(kit);
        let p = &self.ports[port];
        if !self.ledger.enough(&cost) || kit == 2 && p.clinic {
            return None;
        }
        let before = p.patients
            + if row.visits.is_empty() {
                row.arrivals[idx]
            } else {
                0
            };
        if before == 0 || before >= 1000 {
            return None;
        }
        let repeat = self
            .rounds
            .iter()
            .flat_map(|r| &r.visits)
            .any(|x| x.agent == agent && x.port == port);
        let (served, trust) = impact(kit, before, repeat);
        if p.trust + trust >= 1_000_000 || p.served.checked_add(served).is_none() {
            return None;
        }
        Some(Visit {
            event: self.event,
            tick: g.tick,
            port,
            agent,
            kit,
            cost,
            before,
            served,
            trust,
            repeat,
            opened: kit == 2,
            recommendation: false,
        })
    }
    fn suggestions(&self, g: &Game, row: &Roster) -> Vec<Visit> {
        let mut plans = vec![];
        for (i, a) in g.agents.iter().enumerate() {
            let mut options = vec![];
            for port in row.ports {
                for kit in 0..3 {
                    if let Some(v) = self.proposal(g, row, i, port, kit) {
                        options.push(v);
                    }
                }
            }
            // Only the actor's own disposition, past visits and public queue/cargo are visible.
            let style = a.mind.nature.as_str();
            let best = options
                .iter()
                .enumerate()
                .max_by_key(|(_, v)| {
                    let affinity = match style {
                        "精明" if v.kit == 0 => 9,
                        "谨慎" if v.opened => 8,
                        "仁慈" if v.kit == 1 => 6,
                        "勇敢" if !self.ports[v.port].route => 5,
                        "好奇" if !v.repeat => 3,
                        _ => 0,
                    };
                    2 * v.before
                        + 3 * v.served
                        + affinity
                        + u32::from(v.repeat) * 4
                        + u32::from(v.opened)
                })
                .map(|(k, _)| k);
            if let Some(k) = best {
                options[k].recommendation = true;
            }
            plans.extend(options);
        }
        plans
    }
    pub fn rounds_info(&self, g: &Game) -> Option<Value> {
        let row = self.roster_now()?;
        let plans = self.suggestions(g, &row);
        let prior = self
            .rounds
            .iter()
            .rev()
            .find(|r| r.event < self.event)
            .and_then(Roster::missed);
        Some(json!({"row":row,"plans":plans,"returning":prior,"clinic":self.community_clinic()}))
    }
    pub fn visit(
        &mut self,
        g: &Game,
        event: u8,
        turn: usize,
        agent: usize,
        port: usize,
        kit: u8,
    ) -> bool {
        let Some(mut row) = self.roster_now() else {
            return false;
        };
        if g.schema < 12 || event != row.event || turn != row.visits.len() || g.speed != 0 {
            return false;
        }
        let Some(plan) = self
            .suggestions(g, &row)
            .into_iter()
            .find(|p| p.agent == agent && p.port == port && p.kit == kit)
        else {
            return false;
        };
        if turn == 0 {
            if row
                .ports
                .iter()
                .zip(row.arrivals)
                .any(|(i, n)| self.ports[*i].patients + n >= 1000)
            {
                return false;
            }
            row.tick = g.tick;
            for (i, n) in row.ports.into_iter().zip(row.arrivals) {
                self.ports[i].patients += n;
            }
            self.rounds.push(row);
        }
        self.ledger.pay(&plan.cost);
        let p = &mut self.ports[port];
        p.treat(plan.served);
        p.trust += plan.trust;
        p.clinic |= plan.opened;
        self.rounds.last_mut().unwrap().visits.push(plan);
        true
    }
}
