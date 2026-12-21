//! A field consultation belongs to the two people at the rendezvous.
//! Read current stocks for the preview, freeze the offer only on commitment.
use crate::{
    rescue::{Rescue, Stage},
    sim::Game,
    voyage::Voyage,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Consultation {
    pub tick: u64,
    pub doctor: usize,
    pub port: usize,
    pub queue: u32,
    pub stock: u32,
    pub clinic: bool,
    pub party: u32,
    pub hp: i32,
    pub energy: i32,
    pub escort_energy: i32,
    pub advice: String,
}

impl Voyage {
    fn doctor(&self, r: &Rescue) -> Option<usize> {
        let roles = self.callings.as_ref()?;
        [r.helper?, r.scout]
            .into_iter()
            .find(|&i| roles.get(i).is_some_and(|c| c.role == 1))
    }
    pub fn consultation(&self, g: &Game, r: &Rescue, port: usize) -> Option<Consultation> {
        if r.stage != Stage::Triage {
            return None;
        }
        let p = &self.ports[port];
        let mut c = Consultation {
            tick: g.tick,
            doctor: self.doctor(r)?,
            port,
            queue: p.patients,
            stock: p.stock[2],
            clinic: p.clinic,
            party: self.ledger.herb,
            hp: g.agents[r.scout].hp,
            energy: g.agents[r.scout].energy,
            escort_energy: g.agents[r.helper?].energy,
            advice: String::new(),
        };
        c.advice = c.plan(r).1.into();
        Some(c)
    }
}
impl Consultation {
    pub fn valid(&self, r: &Rescue, v: &Voyage, now: u64) -> bool {
        v.doctor(r) == Some(self.doctor)
            && self.port < 5
            && self.stock < 1_000_000
            && self.party < 100_000_000
            && self.advice == self.plan(r).1
            && self.queue < 1000
            && (1..=100).contains(&self.hp)
            && (0..=100).contains(&self.energy)
            && (0..=100).contains(&self.escort_energy)
            && r.reached.is_some_and(|t| t <= self.tick)
            && self.tick <= r.finished.unwrap_or(now)
            && r.hp_after.map_or(true, |hp| hp >= self.hp)
            && match r.treatment {
                Some(0) => {
                    self.party > 0
                        && r.finished == Some(self.tick)
                        && r.hp_after == Some(self.hp.max(if r.late { 65 } else { 88 }))
                }
                Some(1) => r.port == Some(self.port),
                _ => false,
            }
    }
    pub fn plan(&self, r: &Rescue) -> (usize, &'static str) {
        if self.party == 0 {
            return (1, "empty");
        }
        if !self.clinic || self.stock == 0 {
            return (0, "unstocked");
        }
        if self.hp < 45 || r.late {
            return (1, "urgent");
        }
        if self.queue >= 2 || self.stock <= 2 {
            return (0, "reserve");
        }
        if self.party == 1 {
            return (1, "last");
        }
        if self.escort_energy < 20 {
            return (0, "fatigue");
        }
        if self.energy < 40 {
            return (1, "rest");
        }
        if self.hp < 80 {
            return (1, "recover");
        }
        (0, "mobile")
    }
}

impl Rescue {
    // Replace the generic rescue reason, never add two votes for one event.
    pub fn clinical_vote(&self, v: &Voyage, i: usize) -> Option<(&'static str, u8, u8)> {
        let c = self.consultation.as_ref()?;
        if !self.involved(i) || self.finished.is_none() || v.callings.as_ref()?.get(i)?.role != 1 {
            return None;
        }
        if self.late {
            return Some(("late", 0, 5));
        }
        if self.treatment == Some(1) && self.herbs == 0 {
            return Some(("ward_gap", 0, 5));
        }
        if self.treatment == Some(0) && c.hp >= 80 && c.energy >= 40 {
            return Some(("mobile_care", 2, 3));
        }
        None
    }
}

#[cfg(test)]
#[path = "../tests/internal/care.rs"]
mod tests;
