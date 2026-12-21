//! The village co-op owns its boats. Players can redirect one departure per day.
//! Each ration belongs to exactly one of the sender, cargo hold or recipient.
use crate::{
    sim::Game,
    voyage::Voyage,
    world::{distance, Map, N},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Worker {
    pub met: [u32; 3],
    pub last: Option<usize>,
    pub until: u64,
    pub received: u64,
    pub fish: u64,
    pub last_drop: Option<u64>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Load {
    pub to: usize,
    pub qty: u32,
    pub start: u64,
    pub pos: usize,
    pub path: Vec<usize>,
    pub wait: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Harbors {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relay: Option<crate::relay::Relay>,
    #[serde(default, skip_serializing_if = "crate::relief::empty")]
    pub reports: crate::relief::Reports,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub herbs_at_dawn: Option<crate::pharmacy::Dawn>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pharmacy: Option<crate::pharmacy::Service>,
    pub staff: [Worker; 5],
    pub priority: Option<usize>,
    pub sailings: Vec<Load>,
    pub catch: u64,
    pub shipped: u64,
    pub held: u32,
}
impl Harbors {
    pub fn valid(&self, v: &Voyage, g: &Game) -> bool {
        if self.pharmacy.as_ref().is_some_and(|s| !s.valid(g,v))
            || self.relay.as_ref().is_some_and(|r| !r.valid(g))
            || !crate::relief::valid(
                &self.reports,
                g,
                self.pharmacy.as_ref().and_then(|s| s.route_stamp()),
            )
            || self
                .herbs_at_dawn
                .as_ref()
                .is_some_and(|d| !d.valid(g.tick))
            || self.sailings.len() > 4
            || self
                .priority
                .is_some_and(|k| !(1..5).contains(&k) || g.tick % 360 >= 150)
            || self.catch > 10 * (g.tick / 360)
            || self.shipped > 15 * (g.tick / 360 + 1)
            || u64::from(self.held) > 3 * (g.tick / 360 + 1)
        {
            return false;
        }
        let mut total = 0u64;
        for (i, w) in self.staff.iter().enumerate() {
            if w.received > self.shipped
                || w.fish > 4 * (g.tick / 360)
                || w.last_drop.is_some_and(|t| t > g.tick)
                || w.last_drop.is_some() != (w.received > 0)
                || (i == 0 && w.received > 0)
                || w.met.iter().map(|q| u64::from(*q)).sum::<u64>()
                    != u64::from(v.contracts.completed[i])
                || w.last.is_some() != (v.contracts.completed[i] > 0)
                || w.last.is_some_and(|a| a >= 3 || w.met[a] == 0)
                || w.until > g.tick + 720
                || w.last.is_none() != (w.until == 0)
            {
                return false;
            }
            total += w.received;
        }
        let mut seen = [false; 5];
        for s in &self.sailings {
            if !(1..5).contains(&s.to)
                || seen[s.to]
                || !(1..=5).contains(&s.qty)
                || s.start > g.tick
                || !matches!(s.start % 360, 30 | 90 | 150)
                || s.pos >= N
                || s.wait > 3
                || s.path.len() > N
            {
                return false;
            }
            seen[s.to] = true;
            let mut p = s.pos;
            for &next in s.path.iter().rev() {
                if next >= N || distance(p, next) != 1 {
                    return false;
                }
                p = next;
            }
            if p != g.map.landmark(s.to as u8 + 1, "village").pos {
                return false;
            }
            total += u64::from(s.qty);
        }
        total == self.shipped
    }
    pub fn introduce(&mut self, k: usize, i: usize, t: u64) {
        let w = &mut self.staff[k];
        w.met[i] += 1;
        w.last = Some(i);
        w.until = t + 720;
    }
    fn active(&self, k: usize, t: u64) -> bool {
        self.staff[k].until > t
    }
    pub(super) fn advance(
        &mut self,
        ports: &mut [crate::voyage::Port; 5],
        map: &mut Map,
        t: u64,
        storm: bool,
        disrupted: [bool; 5],
        local_pilot: Option<usize>,
    ) {
        let pilot = self.active(4, t);
        let hull = self.active(3, t);
        self.sailings.retain_mut(|s| {
            if s.wait > 0 {
                s.wait -= 1;
                return true;
            }
            let k = s.to;
            if let Some(p) = s.path.pop() {
                s.pos = p;
                if map.tiles[p] < 2 {
                    s.wait = Voyage::sea_delay(
                        map,
                        k,
                        t,
                        storm && !pilot && Some(k) != local_pilot,
                        disrupted[k] && !hull,
                    );
                }
                if !s.path.is_empty() {
                    return true;
                }
            }
            ports[k].stock[0] += s.qty;
            let w = &mut self.staff[k];
            w.received += u64::from(s.qty);
            w.last_drop = Some(t);
            false
        });
        let time = t % 360;
        if time == 0 {
            let fish = if storm { 6 } else { 10 };
            ports[0].stock[0] += fish;
            self.catch += u64::from(fish);
            if self.active(1, t) && ports[1].patients > 0 && ports[1].stock[2] > 0 {
                ports[1].treat(1);
                ports[1].stock[2] -= 1;
                ports[1].spent[2] += 1;
            }
            if self.active(2, t) && ports[2].stock[3] > 0 {
                // A donated bar extends an expiring light for one day.
                let beacon = map
                    .sites
                    .iter_mut()
                    .find(|s| s.island == 3 && s.kind == "tower")
                    .unwrap();
                if beacon.ready < t + 360 {
                    ports[2].stock[3] -= 1;
                    ports[2].spent[3] += 1;
                    ports[2].tower += 1;
                    beacon.ready = t + 360;
                    beacon.level += 1;
                }
            }
        }
        if !matches!(time, 30 | 90 | 150) {
            return;
        }
        let chosen = self.priority.take();
        let next = (1..5)
            .filter(|&k| {
                ports[k].stock[0] < (if chosen == Some(k) { 40 } else { 16 })
                    && !self.sailings.iter().any(|s| s.to == k)
            })
            .min_by_key(|&k| {
                (
                    chosen != Some(k),
                    ports[k].stock[0],
                    self.staff[k].last_drop,
                    k,
                )
            });
        let Some(to) = next else { return };
        let target = if chosen == Some(to) { 40 } else { 16 };
        let qty = ports[0].stock[0]
            .saturating_sub(8)
            .min(5)
            .min(target - ports[to].stock[0]);
        if qty == 0 {
            return;
        }
        if time != 150
            && storm
            && map.landmark(1, "tower").ready <= t
            && !self.active(0, t)
            && Some(to) != local_pilot
        {
            self.priority = chosen;
            self.held += 1;
            return;
        }
        let pos = map.landmark(1, "village").pos;
        let path = map.path(pos, map.landmark(to as u8 + 1, "village").pos);
        ports[0].stock[0] -= qty;
        self.shipped += u64::from(qty);
        self.sailings.push(Load {
            to,
            qty,
            pos,
            path,
            start: t,
            wait: 0,
        });
    }
}
impl Voyage {
    pub fn priority(&mut self, t: u64, day: u64, port: usize) -> bool {
        let Some(h) = &mut self.harbors else {
            return false;
        };
        if t / 360 != day
            || t % 360 >= 30
            || !(1..5).contains(&port)
            || h.priority.is_some()
            || self.ports[port].stock[0] >= 40
            || h.sailings.iter().any(|s| s.to == port)
        {
            return false;
        }
        h.priority = Some(port);
        true
    }
    pub fn harbor_step(&mut self, g: &mut Game) {
        if self.harbors.is_none() {
            return;
        }
        let storm = self.weather().unwrap_or_else(|| g.storm());
        let disrupted = std::array::from_fn(|k| self.passage(k, g.tick));
        let pilot = if storm {
            (0..5).find(|&k| self.pilot(k, g.tick))
        } else {
            None
        };
        if let Some(h) = &mut self.harbors {
            if g.tick % 360 == 0 {
                for (i, w) in self.works.iter().enumerate() {
                    if w.buildings[1].is_some() {
                        let fish = if storm { 1 } else { 3 } + u32::from(w.buildings[3].is_some());
                        self.ports[i].stock[0] += fish;
                        h.staff[i].fish += u64::from(fish);
                    }
                }
            }
            h.advance(&mut self.ports, &mut g.map, g.tick, storm, disrupted, pilot);
        }
    }
}
