//! Optional epilogue fair. Pay from the communal surplus only, with a pause to compare receipts.
use crate::{
    guild::RESERVE,
    sim::Game,
    voyage::{Cargo, Voyage},
};
#[cfg(test)]
#[path = "../tests/internal/fair.rs"]
mod tests;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Invitation {
    tick: u64,
    port: usize,
    kind: u8,
    host: usize,
    revision: u64,
    cost: Cargo,
    after: Cargo,
    patients: u32,
    treated: u32,
    food: u32,
    trust: i32,
    goodwill: i32,
    energy: i32,
    healed: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Fair {
    pub invitations: Vec<Invitation>,
}
fn cost(kind: u8) -> Cargo {
    if kind == 0 {
        Cargo {
            gold: 72,
            food: 24,
            ..Default::default()
        }
    } else {
        Cargo {
            gold: 48,
            food: 8,
            herb: 12,
            ..Default::default()
        }
    }
}
fn reserved(after: &Cargo) -> bool {
    after.gold >= RESERVE[0] && after.food >= RESERVE[1] && after.herb >= RESERVE[2]
}
impl Fair {
    pub fn hometown(&self) -> Option<usize> {
        if self.invitations.len() != 5 {
            return None;
        }
        self.invitations
            .iter()
            .max_by_key(|r| {
                (
                    r.treated,
                    r.food,
                    std::cmp::Reverse(r.tick),
                    std::cmp::Reverse(r.port),
                )
            })
            .map(|r| r.port)
    }
    pub fn valid(&self, v: &Voyage, g: &Game) -> bool {
        let Some(last) = v.history.last() else {
            return false;
        };
        if g.schema < 14
            || v.event != 25
            || v.guild.is_none()
            || self.invitations.is_empty()
            || self.invitations.len() > 5
        {
            return false;
        }
        let mut seen = [false; 5];
        let mut prior = last.tick;
        for r in &self.invitations {
            if r.tick < prior
                || r.tick > g.tick
                || r.port >= 5
                || seen[r.port]
                || r.host >= 3
                || r.kind > 1
                || r.cost != cost(r.kind)
                || !reserved(&r.after)
                || r.patients >= 1000
                || r.trust.abs_diff(0) >= 1_000_000
                || r.treated != r.patients.min(if r.kind == 1 { 12 } else { 0 })
                || r.food > if r.kind == 0 { 12 } else { 0 }
                || r.goodwill != (100 - r.trust).clamp(0, 5)
                || !(0..=if r.kind == 0 { 35 } else { 0 }).contains(&r.energy)
                || !(0..=if r.kind == 1 { 35 } else { 0 }).contains(&r.healed)
                || r.revision > g.agents[r.host].revision
                || [
                    r.after.gold,
                    r.after.wood,
                    r.after.ore,
                    r.after.food,
                    r.after.herb,
                ]
                .iter()
                .any(|n| *n >= 100_000_000)
            {
                return false;
            }
            seen[r.port] = true;
            prior = r.tick;
        }
        true
    }
    pub fn recall(&self, i: usize) -> String {
        use std::fmt::Write;
        let mut message = String::new();
        for r in self.invitations.iter().filter(|r| r.host == i) {
            write!(
                message,
                " 在第{}岛主持{}，补粮{}，接诊{}人。",
                r.port + 1,
                if r.kind == 0 {
                    "长桌宴"
                } else {
                    "义诊夜"
                },
                r.food,
                r.treated
            )
            .expect("write to string");
        }
        message
    }
}
impl Voyage {
    fn fair_open(&self, g: &Game) -> bool {
        self.event == 25 && self.guild.is_some() && g.schema >= 14
    }
    fn quote_fair(&self, g: &Game, k: usize, kind: u8, i: usize) -> Option<Invitation> {
        if !self.fair_open(g)
            || g.speed != 0
            || k >= 5
            || kind > 1
            || i >= 3
            || self.busy(i)
            || self
                .fair
                .as_ref()
                .is_some_and(|f| f.invitations.iter().any(|r| r.port == k))
        {
            return None;
        }
        let a = &g.agents[i];
        if !crate::sim::Mind::allowed_goals(&a.persona).contains(&"助人") {
            return None;
        }
        let cost = cost(kind);
        let mut after = self.ledger.clone();
        if !after.enough(&cost) {
            return None;
        }
        after.pay(&cost);
        if !reserved(&after) {
            return None;
        }
        let p = &self.ports[k];
        Some(Invitation {
            tick: g.tick,
            port: k,
            kind,
            host: i,
            revision: a.revision,
            cost,
            after,
            patients: p.patients,
            treated: if kind == 1 { p.patients.min(12) } else { 0 },
            food: if kind == 0 {
                60u32.saturating_sub(p.stock[0]).min(12)
            } else {
                0
            },
            trust: p.trust,
            goodwill: (100 - p.trust).clamp(0, 5),
            energy: if kind == 0 {
                (100 - a.energy).min(35)
            } else {
                0
            },
            healed: if kind == 1 { (100 - a.hp).min(35) } else { 0 },
        })
    }
    pub fn fair_info(&self, g: &Game) -> Option<Value> {
        if !self.fair_open(g) {
            return None;
        }
        let mut offers = vec![];
        for k in 0..5 {
            for kind in 0..=1 {
                for i in 0..3 {
                    if let Some(o) = self.quote_fair(g, k, kind, i) {
                        offers.push(o)
                    }
                }
            }
        }
        let hosts = (0..3)
            .map(|i| {
                !self.busy(i)
                    && crate::sim::Mind::allowed_goals(&g.agents[i].persona).contains(&"助人")
            })
            .collect::<Vec<_>>();
        Some(
            json!({"offers":offers,"costs":[cost(0),cost(1)],"hosts":hosts,"hometown":self.fair.as_ref().and_then(Fair::hometown)}),
        )
    }
    pub fn hold_fair(&mut self, g: &mut Game, r: Invitation) -> bool {
        if self.quote_fair(g, r.port, r.kind, r.host).as_ref() != Some(&r) {
            return false;
        }
        self.ledger = r.after.clone();
        let p = &mut self.ports[r.port];
        p.goodwill(5);
        p.treat(r.treated);
        p.stock[0] += r.food;
        if r.kind == 1 {
            p.clinic = true;
        }
        let a = &mut g.agents[r.host];
        a.energy += r.energy;
        a.hp += r.healed;
        self.fair
            .get_or_insert_with(|| Fair {
                invitations: vec![],
            })
            .invitations
            .push(r);
        true
    }
}
