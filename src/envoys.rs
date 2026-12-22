//! Bilateral missions. Each offer belongs to one relation and one port.
//! The public order names the actual sending harbor so a stale quote cannot
//! redirect a shipment after a player spends the offer's local stock.
use super::*;
use crate::voyage::Cargo;
const N: usize = 24;
const KEEP: usize = 12;
const FLOOR: [u32; 4] = [9, 5, 5, 4];
// context (war, truce, tension, peace), condition, cargo, crates,
// local fee, standing gain for a shipment / local team, local treatment slots.
const TERMS: [[u32; 8]; N] = [
    [0, 0, 0, 3, 3, 2, 1, 1],
    [0, 1, 1, 2, 3, 1, 2, 0],
    [0, 2, 2, 2, 2, 2, 1, 2],
    [0, 3, 3, 1, 3, 3, 1, 0],
    [1, 0, 1, 3, 2, 2, 1, 0],
    [1, 1, 2, 1, 3, 1, 2, 2],
    [1, 2, 0, 3, 2, 2, 1, 1],
    [1, 3, 3, 2, 2, 1, 2, 0],
    [1, 4, 0, 2, 3, 1, 2, 0],
    [2, 0, 3, 1, 2, 2, 1, 0],
    [2, 1, 1, 2, 2, 2, 1, 0],
    [2, 2, 2, 1, 3, 1, 2, 3],
    [2, 3, 0, 2, 3, 2, 1, 1],
    [2, 4, 3, 2, 3, 2, 2, 0],
    [2, 5, 1, 3, 2, 2, 1, 1],
    [3, 0, 0, 2, 2, 1, 2, 1],
    [3, 1, 1, 1, 2, 2, 1, 0],
    [3, 2, 2, 2, 3, 1, 2, 3],
    [3, 3, 3, 2, 3, 2, 1, 0],
    [3, 4, 1, 3, 2, 2, 1, 0],
    [3, 5, 0, 3, 2, 1, 2, 0],
    [3, 6, 2, 1, 2, 2, 1, 2],
    [3, 7, 3, 1, 3, 1, 2, 0],
    [3, 8, 0, 4, 3, 2, 1, 1],
];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Missions {
    serial: u32,
    offered: [u32; N],
    settled: [[u32; 2]; N],
    lapsed: u32,
    active: [Option<Offer>; 3],
    recent: Vec<Outcome>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Offer {
    id: u32,
    topic: usize,
    day: u32,
    zone: usize,
    pair: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Outcome {
    offer: Offer,
    day: u32,
    source: Option<usize>,
    before: i32,
    after: i32,
    treated: u32,
    peace: bool,
    trust: u32,
}
fn context(r: &era::Relation) -> u32 {
    if r.war > 0 {
        0
    } else if r.truce > 0 {
        1
    } else if r.standing < 0 {
        2
    } else {
        3
    }
}
fn eligible(topic: usize, r: &era::Relation, p: &Port, controlled: bool) -> bool {
    let [phase, signal, ..] = TERMS[topic];
    if context(r) != phase {
        return false;
    }
    match phase {
        0 => r.war == 4 - signal,
        1 => match signal {
            0 => r.truce >= 6,
            1 => p.patients > 0,
            2 => r.truce <= 3,
            3 => controlled,
            _ => p.route,
        },
        2 => match signal {
            0 => r.standing <= -2,
            1 => p.stock[1] < 11,
            2 => p.patients > 0,
            3 => r.standing == -1,
            4 => controlled,
            _ => p.route,
        },
        _ => match signal {
            0 => r.standing <= 3,
            1 => p.stock[1] < 11,
            2 => p.patients > 0,
            3 => p.stock[3] < 9,
            4 => controlled,
            5 => p.stock[0] < 18,
            6 => r.allied,
            7 => r.standing >= 7,
            _ => p.route,
        },
    }
}
impl Offer {
    fn valid(&self, d: u32, serial: u32) -> bool {
        self.id > 0
            && self.id <= serial
            && self.topic < N
            && self.day > 0
            && self.day <= d
            && self.pair < 3
            && self.zone < 5
    }
    fn matches(&self, e: &Era) -> bool {
        let r = &e.relations[self.pair];
        r.zone == self.zone
            && context(r) == TERMS[self.topic][0]
            && e.day < self.day + 2
            && (r.war == 0 || (self.day == e.day && r.war == 4 - TERMS[self.topic][1]))
    }
    fn source(&self, ports: &[Port; 5]) -> Option<usize> {
        let [_, _, kind, qty, ..] = TERMS[self.topic];
        let n = kind as usize;
        let to = &ports[self.zone];
        if !to.route || to.stock[n] >= 1_000_000 - qty {
            return None;
        }
        (0..5)
            .filter(|&k| k != self.zone && ports[k].route && ports[k].stock[n] >= FLOOR[n] + qty)
            .max_by_key(|&k| ports[k].stock[n])
    }
}
impl Missions {
    pub(super) fn empty(&self) -> bool {
        self.serial == 0
    }
    pub(super) fn valid(&self, e: &Era, schema: u32) -> bool {
        if e.day > 10_000_000
            || schema < 42 && !self.empty()
            || self.serial > 3 * e.day
            || self.offered.iter().map(|&n| u64::from(n)).sum::<u64>() != u64::from(self.serial)
            || self.recent.len() > KEEP
        {
            return false;
        }
        let mut seen = std::collections::HashSet::new();
        let mut counts = self.offered;
        let mut paid = self.settled;
        for (pair, entry) in self.active.iter().enumerate() {
            if let Some(o) = entry {
                if !o.valid(e.day, self.serial)
                    || o.pair != pair
                    || !o.matches(e)
                    || !seen.insert(o.id)
                    || counts[o.topic] == 0
                {
                    return false;
                }
                counts[o.topic] -= 1;
            }
        }
        let mut last = 0;
        let mut per_pair = [0; 3];
        for a in &self.recent {
            let o = &a.offer;
            if !o.valid(e.day, self.serial)
                || !seen.insert(o.id)
                || a.day < o.day
                || a.day >= o.day + 2
                || a.day > e.day
                || a.day < last
                || per_pair[o.pair] >= o.day
                || a.source.is_some_and(|k| k >= 5 || k == o.zone)
                || !(-8..=8).contains(&a.before)
            {
                return false;
            }
            let terms = TERMS[o.topic];
            let m = usize::from(a.source.is_none());
            let predicted = (a.before + terms[5 + m] as i32).min(8);
            if terms[0] == 0 && a.day != o.day
                || a.peace != (terms[0] == 0 && predicted >= -2)
                || a.after != if a.peace { 1 } else { predicted }
                || a.treated > terms[7] * m as u32
                || a.trust > if m == 0 { 1 } else { 2 }
                || paid[o.topic][m] == 0
                || counts[o.topic] == 0
            {
                return false;
            }
            last = a.day;
            per_pair[o.pair] = a.day;
            paid[o.topic][m] -= 1;
            counts[o.topic] -= 1;
        }
        for o in self.active.iter().flatten() {
            if o.day <= per_pair[o.pair] {
                return false;
            }
        }
        let mut missing = 0u64;
        for (k, row) in paid.iter().enumerate() {
            let older = u64::from(row[0]) + u64::from(row[1]);
            if older > u64::from(counts[k]) || older > 0 && self.recent.len() != KEEP {
                return false;
            }
            missing += u64::from(counts[k]) - older;
        }
        missing == u64::from(self.lapsed)
    }
    pub(super) fn refresh(&mut self, e: &Era) {
        for a in &mut self.active {
            if a.as_ref().is_some_and(|x| !x.matches(e)) {
                *a = None;
                self.lapsed += 1;
            }
        }
    }
}
impl Society {
    pub(in crate::living::village) fn envoy_info(&self, ports: &[Port; 5]) -> serde_json::Value {
        serde_json::json!({"terms":TERMS,"floor":FLOOR,"sources":self.missions.active.map(|o|o.and_then(|x|x.source(ports)))})
    }
    pub(super) fn envoys(&mut self, seed: u32, ports: &[Port; 5]) {
        let b = &mut self.missions;
        b.refresh(&self.era);
        let day = self.era.day;
        for (j, r) in self.era.relations.iter().enumerate() {
            if b.active[j].is_some() || r.war == 0 && r.truce != 8 && (day + j as u32) % 5 != 0 {
                continue;
            }
            let k = r.zone;
            let port = &ports[k];
            // Fully respected allies only need an invitation if a resource is scarce.
            // Occasional fiscal hearings remain when local wages are at risk.
            if r.standing == 8 && r.war == 0 && r.truce == 0 && port.trust >= 100 {
                let shortage = port.patients > 0
                    || port.stock[0] < 18
                    || port.stock[1] < 11
                    || port.stock[2] < 5
                    || port.stock[3] < 9;
                if !shortage && (port.cash >= 20 || (day + j as u32) % 20 != 0) {
                    continue;
                }
            }
            let best = (0..N)
                .filter(|&i| eligible(i, r, &ports[k], self.era.control[k].is_some()))
                .min_by_key(|&i| {
                    (
                        b.offered[i],
                        hash(seed ^ day.wrapping_mul(331) ^ ((j * N + i) as u32)),
                    )
                });
            if let Some(topic) = best {
                b.serial += 1;
                b.offered[topic] += 1;
                b.active[j] = Some(Offer {
                    id: b.serial,
                    topic,
                    day,
                    zone: k,
                    pair: j,
                });
            }
        }
    }
    pub(super) fn negotiate(
        &mut self,
        id: u32,
        source: Option<usize>,
        ports: &mut [Port; 5],
        cash: &mut Cargo,
    ) -> Option<usize> {
        let b = &mut self.missions;
        let o = b.active.iter().flatten().find(|a| a.id == id).copied()?;
        if !o.matches(&self.era) {
            return None;
        }
        let [_, _, kind, qty, fee, shipping, local, slots] = TERMS[o.topic];
        let k = o.zone;
        let n = kind as usize;
        let r = &mut self.era.relations[o.pair];
        let before = r.standing;
        let (gain, treated) = if let Some(h) = source {
            if Some(h) != o.source(ports) {
                return None;
            }
            ports[h].stock[n] -= qty;
            ports[k].stock[n] += qty;
            (shipping, 0)
        } else {
            if cash.gold < fee || ports[k].cash >= 1_000_000 - fee {
                return None;
            }
            cash.gold -= fee;
            ports[k].cash += fee;
            (local, ports[k].treat(slots))
        };
        let prior = ports[k].trust;
        ports[k].goodwill(if source.is_some() { 1 } else { 2 });
        let trust = prior.abs_diff(ports[k].trust);
        r.standing = (before + gain as i32).min(8);
        r.allied = r.standing >= 4;
        let peace = r.war > 0 && r.standing >= -2;
        if peace {
            self.era
                .charters
                .conclude(self.era.day, o.pair, k, None, None);
            r.peace();
        }
        b.settled[o.topic][usize::from(source.is_none())] += 1;
        b.active[o.pair] = None;
        if b.recent.len() == KEEP {
            b.recent.remove(0);
        }
        b.recent.push(Outcome {
            offer: o,
            day: self.era.day,
            source,
            before,
            after: r.standing,
            treated,
            peace,
            trust,
        });
        Some(k)
    }
}
