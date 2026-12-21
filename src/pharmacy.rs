//! One co-op boat redistributes actual local herb stock. No party purchases.
use crate::{harbors::Load, sim::Game, voyage::Voyage, world::Map};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

const KEEP: u32 = 8;
use crate::relief::Response;
// Covers the dawn settlement only. Trading, gifts and ferry receipts occur separately.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Dawn {
    pub tick: u64,
    pub opening: [u32; 5],
    pub closing: [u32; 5],
    pub used: [u32; 5],
    pub produced: [u32; 5],
}
impl Dawn {
    pub fn valid(&self, t: u64) -> bool {
        self.tick > 0
            && self.tick <= t
            && self.tick % 360 == 0
            && t - self.tick < 360
            && (0..5).all(|i| {
                self.opening[i] < 1_000_000
                    && self.closing[i] < 1_000_000
                    && self.used[i] < 1_000_000
                    && self.produced[i] <= 9
                    && self.opening[i] + self.produced[i] == self.used[i] + self.closing[i]
            })
    }
}
const CAP: u32 = 6;
const TARGET: u32 = 12;

// Per-patient accounting for the current queue. Assign seats to rounds first,
// then the ferry, so overlapping forecasts never count a patient twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Wait {
    Stocked,
    NoDonor,
    Busy,
    Sailed,
    Deferred,
    Manual,
    Threshold,
    OtherPort,
    Dispatch,
}
#[derive(Debug, Serialize)]
pub(crate) struct Queue {
    pub rounds: u32,
    pub ferry: u32,
    pub uncovered: u32,
    pub reason: Option<Wait>,
}

// Incoming cargo is a forecast only. Never credit the destination until landing.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Inbound {
    pub qty: u32,
    pub capacity: u32,
    pub start: u64,
}
impl Inbound {
    pub fn forecast(self, stock: u32, queue: u32) -> (u32, u32) {
        let treated = queue.min(self.qty).min(self.capacity);
        (stock.saturating_add(self.qty - treated), queue - treated)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Offer {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rounds: Option<Inbound>,
    from: usize,
    to: usize,
    qty: u32,
    source: u32,
    stock: u32,
    queue: u32,
    clinic: bool,
}
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Order {
    Approve {
        agent: usize,
        tick: u64,
        offer: Offer,
    },
    Decline {
        agent: usize,
        tick: u64,
    },
    Dispatch {
        offer: Offer,
    },
    Automatic {
        enabled: bool,
    },
}
#[derive(Serialize, Deserialize, Clone, Debug)]
struct Receipt {
    offer: Offer,
    start: u64,
    arrived: u64,
    treated: u32,
    stock_before: u32,
    queue_before: u32,
    clinic: bool,
    automatic: bool,
}
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Service {
    automatic: bool,
    revision: u64,
    boat: Option<Load>,
    manifest: Option<Offer>,
    auto_sent: bool,
    last: Option<Receipt>,
    shipped: u64,
    received: u64,
    treated: u64,
}
fn capacity(clinic: bool) -> u32 {
    if clinic {
        3
    } else {
        1
    }
}
impl Offer {
    fn matches_shift(&self, v: &Voyage, start: u64) -> bool {
        self.rounds.map_or(true, |x| {
            v.recovery.as_ref().is_some_and(|job| {
                job.plan.work == crate::recovery::Work::Rounds
                    && job.days.iter().any(|d| {
                        d.tick == x.start
                            && d.to == self.to
                            && d.amount == x.qty
                            && d.tick <= start
                            && start < d.eta
                    })
            })
        })
    }
    fn remaining(&self) -> (u32, u32) {
        self.rounds.map_or((self.stock, self.queue), |x| {
            x.forecast(self.stock, self.queue)
        })
    }
    fn valid(&self) -> bool {
        let (stock, _) = self.remaining();
        self.from < 5
            && self.to < 5
            && self.from != self.to
            && self.source < 1_000_000
            && self.rounds.map_or(true, |r| {
                (1..=2).contains(&r.qty) && r.capacity == 2 && r.start % 360 == 180
            })
            && self.source > stock
            && stock < TARGET
            && self.queue < 1000
            && self.qty > 0
            && self.qty
                == CAP
                    .min(self.source.saturating_sub(KEEP))
                    .min(TARGET - stock)
    }
    fn route(&self, map: &Map) -> (usize, Vec<usize>) {
        let village = |i: usize| map.landmark(i as u8 + 1, "village").pos;
        let from = village(self.from);
        (from, map.path(from, village(self.to)))
    }
}
impl Service {
    pub fn inbound(&self) -> Option<(usize, u32, u64)> {
        self.boat.as_ref().map(|b| (b.to, b.qty, b.start))
    }
    pub fn route_stamp(&self) -> Option<(usize, u64)> {
        self.boat.as_ref().map(|b| (b.to, b.start))
    }
    fn available(&self, t: u64) -> bool {
        self.boat.is_none() && self.last.as_ref().map_or(true, |r| r.start / 360 < t / 360)
    }
    pub fn valid(&self, g: &Game, v: &Voyage) -> bool {
        if g.schema < 16
            || self.revision == 0
            || self.revision > u64::MAX - 10000
            || self.shipped > u64::from(CAP) * (g.tick / 360 + 1)
            || self.treated > self.received
            || self.received > self.shipped
            || self.last.is_some() != (self.received > 0)
            || self.manifest.is_some() != self.boat.is_some()
        {
            return false;
        }
        if let Some(r) = &self.last {
            if !r.offer.valid()
                || !r.offer.matches_shift(v, r.start)
                || (r.automatic && r.start % 30 != 0)
                || r.start >= r.arrived
                || r.arrived > g.tick
                || r.stock_before >= 1_000_000
                || r.queue_before >= 1000
                || r.treated != r.queue_before.min(r.offer.qty).min(capacity(r.clinic))
                || self.received < u64::from(r.offer.qty)
                || self.treated < u64::from(r.treated)
                || self.received - self.treated < u64::from(r.offer.qty - r.treated)
            {
                return false;
            }
        }
        let Some(s) = &self.boat else {
            return self.received == self.shipped && !self.auto_sent;
        };
        let m = self.manifest.as_ref().unwrap();
        if !m.valid()
            || !m.matches_shift(v, s.start)
            || (self.auto_sent && s.start % 30 != 0)
            || s.start > g.tick
            || s.to != m.to
            || s.qty != m.qty
            || s.wait > 3
            || self.shipped - self.received != u64::from(s.qty)
            || s.path.is_empty()
            || self
                .last
                .as_ref()
                .is_some_and(|r| r.arrived > s.start || r.start / 360 >= s.start / 360)
        {
            return false;
        }
        let (from, path) = m.route(&g.map);
        let n = s.path.len();
        let elapsed = g.tick - s.start;
        path.starts_with(&s.path)
            && s.pos == path.get(n).copied().unwrap_or(from)
            && (path.len() - n) as u64 <= elapsed
            && elapsed <= 4 * (path.len() - n) as u64
    }
}
impl Voyage {
    pub fn ferry_inbound(&self, k: usize) -> Option<Inbound> {
        let (to, qty, start) = self.harbors.as_ref()?.pharmacy.as_ref()?.inbound()?;
        (to == k).then(|| Inbound {
            qty,
            start,
            capacity: capacity(self.ports[k].clinic),
        })
    }
    pub fn after_rounds(&self, k: usize) -> (u32, u32) {
        let p = &self.ports[k];
        self.rounds_inbound(k)
            .map_or((p.stock[2], p.patients), |x| {
                x.forecast(p.stock[2], p.patients)
            })
    }
    fn offer_herbs(&self, to: usize) -> Option<Offer> {
        let p = self.ports.get(to)?;
        let (expected, _) = self.after_rounds(to);
        if expected >= TARGET {
            return None;
        }
        let (from, source) = self
            .ports
            .iter()
            .enumerate()
            .filter(|(k, s)| *k != to && s.patients == 0 && s.stock[2] > KEEP.max(expected))
            .max_by_key(|(k, s)| (s.stock[2], std::cmp::Reverse(*k)))?;
        let qty = CAP.min(source.stock[2] - KEEP).min(TARGET - expected);
        Some(Offer {
            rounds: self.rounds_inbound(to),
            from,
            to,
            qty,
            source: source.stock[2],
            stock: p.stock[2],
            queue: p.patients,
            clinic: p.clinic,
        })
    }
    fn urgent_herbs(&self, t: u64) -> Option<Offer> {
        (0..5)
            .filter(|&k| !self.declined(k, t))
            .filter_map(|i| self.offer_herbs(i))
            .filter(|q| {
                let (s, n) = q.remaining();
                s < 4 || (q.queue >= 2 && n > 0)
            })
            .min_by_key(|q| {
                let (s, n) = q.remaining();
                (std::cmp::Reverse(n), s, q.to)
            })
    }
    pub(crate) fn queues(&self, t: u64) -> [Queue; 5] {
        let service = self.harbors.as_ref().and_then(|h| h.pharmacy.as_ref());
        let priority = self.urgent_herbs(t).map(|q| q.to);
        std::array::from_fn(|k| {
            let (stock, waiting) = self.after_rounds(k);
            let uncovered = self
                .ferry_inbound(k)
                .map_or(waiting, |f| f.forecast(stock, waiting).1);
            let reason = (uncovered > 0).then(|| {
                if stock >= TARGET {
                    Wait::Stocked
                } else if self.offer_herbs(k).is_none() {
                    Wait::NoDonor
                } else if service.is_some_and(|s| s.boat.is_some()) {
                    Wait::Busy
                } else if service.is_some_and(|s| !s.available(t)) {
                    Wait::Sailed
                } else if self.declined(k, t) {
                    Wait::Deferred
                } else if !service.is_some_and(|s| s.automatic) {
                    Wait::Manual
                } else if stock >= 4 && self.ports[k].patients < 2 {
                    Wait::Threshold
                } else if priority != Some(k) {
                    Wait::OtherPort
                } else {
                    Wait::Dispatch
                }
            });
            Queue {
                rounds: self.ports[k].patients - waiting,
                ferry: waiting - uncovered,
                uncovered,
                reason,
            }
        })
    }
    pub fn herb_info(&self, t: u64) -> Option<Value> {
        let h = self.harbors.as_ref()?;
        let default = Service::default();
        let s = h.pharmacy.as_ref().unwrap_or(&default);
        let offers: Vec<_> = (0..5).filter_map(|i| self.offer_herbs(i)).collect();
        let coordination = (0..5).find_map(|k| {
            let load = self.rounds_inbound(k)?;
            let (stock, queue) = self.after_rounds(k);
            Some(json!({"port":k,"qty":load.qty,"stock":stock,"queue":queue,
                "eta":self.recovery.as_ref()?.days.last()?.eta}))
        });
        Some(
            json!({"available":s.available(t),"automatic":s.automatic,"revision":s.revision,
          "offers":offers,"urgent":self.urgent_herbs(t),"day":t/360,"coordination":coordination,
          "queues":self.queues(t)}),
        )
    }
    fn send_herbs(&mut self, g: &Game, s: &mut Service, offer: Offer, automatic: bool) {
        let (pos, path) = offer.route(&g.map);
        self.ports[offer.from].stock[2] -= offer.qty;
        s.shipped += u64::from(offer.qty);
        s.boat = Some(Load {
            pos,
            path,
            to: offer.to,
            qty: offer.qty,
            start: g.tick,
            wait: 0,
        });
        self.ferry_response(offer.to, Response::Sent);
        s.manifest = Some(offer);
        s.auto_sent = automatic;
        s.revision += 1;
    }
    pub fn herb_order(&mut self, g: &Game, day: u64, revision: u64, order: Order) -> bool {
        let Some(h) = self.harbors.as_ref() else {
            return false;
        };
        let mut s = h.pharmacy.clone().unwrap_or_default();
        if day != g.tick / 360 || s.revision != revision {
            return false;
        }
        match order {
            Order::Approve { agent, tick, offer } => {
                if self.review_report(g, agent, tick) != Some(offer.to)
                    || !s.available(g.tick)
                    || self.offer_herbs(offer.to).as_ref() != Some(&offer)
                {
                    return false;
                }
                self.send_herbs(g, &mut s, offer, false);
            }
            Order::Decline { agent, tick } => {
                let Some(r) = self.report(agent) else {
                    return false;
                };
                if r.tick != tick || r.response != Response::Pending || g.tick - tick >= 360 {
                    return false;
                }
                self.ferry_response(r.port, Response::Declined);
                s.revision += 1;
            }
            Order::Dispatch { offer } => {
                if !s.available(g.tick) || self.offer_herbs(offer.to).as_ref() != Some(&offer) {
                    return false;
                }
                self.send_herbs(g, &mut s, offer, false);
            }
            Order::Automatic { enabled } => {
                if s.automatic == enabled {
                    return false;
                }
                s.automatic = enabled;
                s.revision += 1;
            }
        }
        self.harbors.as_mut().unwrap().pharmacy = Some(s);
        true
    }
    pub fn herb_step(&mut self, g: &Game) {
        self.expire_reports(g.tick);
        let Some(mut s) = self.harbors.as_mut().and_then(|h| h.pharmacy.take()) else {
            return;
        };
        let t = g.tick;
        if let Some(boat) = &mut s.boat {
            if boat.wait > 0 {
                boat.wait -= 1
            } else if let Some(pos) = boat.path.pop() {
                boat.pos = pos;
                let k = boat.to;
                if g.map.tiles[pos] < 2 {
                    let storm = self.weather().unwrap_or_else(|| g.storm()) && !self.pilot(k, t);
                    boat.wait = Self::sea_delay(&g.map, k, t, storm, self.passage(k, t));
                }
                if boat.path.is_empty() {
                    let p = &mut self.ports[k];
                    let stock_before = p.stock[2];
                    let queue_before = p.patients;
                    let treated = p.treat(boat.qty.min(capacity(p.clinic)));
                    p.stock[2] += boat.qty - treated;
                    p.spent[2] += u64::from(treated);
                    s.received += u64::from(boat.qty);
                    s.treated += u64::from(treated);
                    s.last = Some(Receipt {
                        offer: s.manifest.take().unwrap(),
                        start: boat.start,
                        arrived: t,
                        treated,
                        stock_before,
                        queue_before,
                        clinic: p.clinic,
                        automatic: s.auto_sent,
                    });
                    self.ferry_response(
                        k,
                        Response::Delivered {
                            qty: boat.qty,
                            treated,
                        },
                    );
                    s.boat = None;
                    s.auto_sent = false;
                    s.revision += 1;
                }
            }
        } else if s.automatic && t % 30 == 0 && s.available(t) {
            if let Some(q) = self.urgent_herbs(t) {
                self.send_herbs(g, &mut s, q, true)
            }
        }
        self.harbors.as_mut().unwrap().pharmacy = Some(s);
    }
}

#[cfg(test)]
#[path = "../tests/internal/pharmacy.rs"]
mod tests;
