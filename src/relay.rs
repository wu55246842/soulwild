//! Local notices have a short lifetime. Reading one never creates another notice.
use crate::{
    relief::{needs, Report, Response, LIFETIME},
    sim::{Agent, Game, Mind},
    voyage::Voyage,
};
use serde::{Deserialize, Serialize};

const BOARD: u64 = 90;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Note {
    pub source: usize,
    pub port: usize,
    pub tick: u64,
    pub stock: u32,
    pub queue: u32,
    pub limit: u32,
    pub posted: u64,
    pub via: usize,
    pub courier: bool,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Choice {
    Help,
    Doubt,
    Old,
    Refuse,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Check {
    pub tick: u64,
    pub stock: u32,
    pub queue: u32,
    pub delta: i16,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Message {
    pub note: Note,
    pub read: u64,
    pub direct: bool,
    pub trust: i16,
    pub threshold: i16,
    pub choice: Choice,
    pub check: Option<Check>,
    pub stale: bool,
    pub expired: bool,
}
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Relay {
    pub board: [Option<Note>; 5],
    pub underway: [Option<Note>; 3],
    pub inbox: [Option<Message>; 3],
    seen: [[u64; 5]; 3],
}
impl Note {
    fn from_report(i: usize, r: Report, k: usize, t: u64) -> Self {
        Self {
            source: i,
            port: r.port,
            tick: r.tick,
            stock: r.stock,
            queue: r.queue,
            limit: r.limit,
            posted: t,
            via: k,
            courier: false,
        }
    }
    fn valid(self, t: u64) -> bool {
        self.source < 3
            && self.port < 5
            && self.via < 5
            && self.via != self.port
            && self.tick > 0
            && self.tick <= self.posted
            && self.posted <= t
            && self.posted - self.tick < LIFETIME
            && matches!(self.limit, 4 | 6 | 8)
            && self.queue < 1000
            && needs(self.stock, self.queue, self.limit)
    }
    fn live(self, t: u64) -> bool {
        t - self.tick < LIFETIME && t - self.posted < BOARD
    }
    fn voyage(g: &Game, port: usize, via: usize) -> u64 {
        let village = |k: usize| g.map.landmark(k as u8 + 1, "village").pos;
        g.map
            .path(village(port), village(via))
            .into_iter()
            .map(|p| if g.map.tiles[p] < 2 { 2 } else { 1 })
            .sum()
    }
    fn sent_by_boat(self, g: &Game) -> bool {
        self.posted - self.tick == Self::voyage(g, self.port, self.via)
    }
}
fn choose(age: u64, trust: i16, threshold: i16, allowed: bool) -> Choice {
    if !allowed {
        Choice::Refuse
    } else if age >= 240 {
        Choice::Old
    } else if trust < threshold {
        Choice::Doubt
    } else {
        Choice::Help
    }
}
impl Relay {
    pub fn valid(&self, g: &Game) -> bool {
        let t = g.tick;
        (g.schema >= 16
            || (self.board.iter().all(Option::is_none)
                && self.underway.iter().all(Option::is_none)
                && self.inbox.iter().all(Option::is_none)))
            && self.seen.iter().flatten().all(|&s| s <= t)
            && self.underway.iter().enumerate().all(|(i, b)| {
                b.map_or(true, |n| {
                    n.valid(n.posted)
                        && n.source == i
                        && n.courier
                        && n.tick <= t
                        && n.posted > t
                        && self.seen[i][n.port] >= n.tick
                        && n.sent_by_boat(g)
                })
            })
            && self.board.iter().enumerate().all(|(k, b)| {
                b.map_or(true, |n| {
                    n.valid(t)
                        && n.via == k
                        && n.live(t)
                        && (if n.courier {
                            n.sent_by_boat(g)
                        } else {
                            self.seen[n.source][k] >= n.posted
                        })
                        && self.seen[n.source][n.port] >= n.tick
                })
            })
            && self.inbox.iter().enumerate().all(|(i, b)| {
                b.map_or(true, |m| {
                    let n = m.note;
                    n.valid(t)
                        && n.source != i
                        && n.posted <= m.read
                        && m.read <= t
                        && n.live(m.read)
                        && self.seen[i][n.via] >= m.read
                        && (if n.courier {
                            !m.direct && n.sent_by_boat(g)
                        } else {
                            self.seen[n.source][n.via] >= n.posted
                        })
                        && self.seen[n.source][n.port] >= n.tick
                        && (-1000..=1000).contains(&m.trust)
                        && m.stale == (t - n.tick >= 240)
                        && matches!(m.threshold, 0 | 3 | 6)
                        && choose(
                            m.read - n.tick,
                            m.trust,
                            m.threshold,
                            m.choice != Choice::Refuse,
                        ) == m.choice
                        && match m.check {
                            Some(c) => {
                                !m.expired
                                    && c.tick > m.read
                                    && c.tick <= t
                                    && c.tick - n.tick < LIFETIME
                                    && self.seen[i][n.port] >= c.tick
                                    && c.stock < 1_000_000
                                    && c.queue < 1000
                                    && (0..=2).contains(&c.delta)
                                    && (c.delta == 0 || needs(c.stock, c.queue, n.limit))
                            }
                            None => {
                                m.expired == (t - n.tick >= LIFETIME)
                                    && (m.expired || self.seen[i][n.port] < n.tick)
                            }
                        }
                })
            })
    }
    fn expire(&mut self, t: u64) {
        for b in &mut self.board {
            if b.is_some_and(|n| !n.live(t)) {
                *b = None
            }
        }
        for m in self.inbox.iter_mut().flatten() {
            m.stale = t - m.note.tick >= 240;
            if m.check.is_none() && t - m.note.tick >= LIFETIME {
                m.expired = true
            }
        }
    }
}
impl Voyage {
    pub fn message(&self, i: usize) -> Option<Message> {
        self.harbors
            .as_ref()?
            .relay
            .as_ref()?
            .inbox
            .get(i)
            .copied()
            .flatten()
    }
    // Capture the queue before the visitor either trades or treats anyone.
    pub fn check_message(&mut self, i: usize, k: usize, t: u64) {
        let Some(h) = &mut self.harbors else { return };
        let relay = h.relay.get_or_insert_with(Default::default);
        relay.seen[i][k] = t;
        let Some(m) = &mut relay.inbox[i] else { return };
        let n = m.note;
        if n.port != k || m.check.is_some() || t - n.tick >= LIFETIME || t <= m.read {
            return;
        }
        let p = &self.ports[k];
        let (stock, queue) = (p.stock[2], p.patients);
        let trust = &mut self.people[i].trust[n.source];
        let delta = if needs(stock, queue, n.limit) {
            (100 - *trust).clamp(0, 2)
        } else {
            0
        };
        *trust += delta;
        m.check = Some(Check {
            tick: t,
            stock,
            queue,
            delta,
        });
    }
    pub fn exchange_notes(&mut self, g: &Game) {
        let Some(relay) = self.harbors.as_ref().and_then(|h| h.relay.as_ref()) else {
            return;
        };
        let t = g.tick;
        // Resolve all arrivals together, independently of rotating simulation order.
        let visits: [Option<usize>; 3] =
            std::array::from_fn(|i| relay.seen[i].iter().position(|&s| s == t && t > 0));
        let h = self.harbors.as_mut().unwrap();
        let relay = h.relay.as_mut().unwrap();
        relay.expire(t);
        // Forward one sealed copy to a recent stop recorded by another port.
        // The postal service knows check-ins, never future routes or private plans.
        // No goods or shared transport slots are consumed by the postal service.
        for (i, slot) in relay.underway.iter_mut().enumerate() {
            if let Some(n) = slot.filter(|n| n.posted <= t) {
                if n.live(t) && relay.board[n.via].map_or(true, |old| old.tick < n.tick) {
                    relay.board[n.via] = Some(n);
                }
                *slot = None;
            }
            if let Some(r) = h.reports[i].filter(|r| {
                r.tick == t && r.response == Response::Pending && visits[i] == Some(r.port)
            }) {
                let fallback = usize::from(r.port != 1);
                let via = (0..5)
                    .filter(|&k| k != r.port)
                    .max_by_key(|&k| {
                        let last = relay
                            .seen
                            .iter()
                            .enumerate()
                            .filter(|(j, _)| *j != i)
                            .map(|(_, stops)| stops[k])
                            .filter(|&s| s > 0 && t - s < LIFETIME)
                            .max()
                            .unwrap_or(0);
                        (last, k == fallback)
                    })
                    .unwrap_or(fallback);
                let travel = Note::voyage(g, r.port, via);
                if travel > 0 && travel < LIFETIME {
                    let mut n = Note::from_report(i, r, via, t + travel);
                    n.courier = true;
                    *slot = Some(n);
                }
            }
        }
        if !visits.iter().any(Option::is_some) {
            return;
        }
        for (i, visit) in visits.iter().enumerate() {
            let (Some(k), Some(r)) = (*visit, h.reports[i]) else {
                continue;
            };
            if k == r.port
                || !matches!(r.response, Response::Pending | Response::Declined)
                || t - r.tick >= LIFETIME
                || !can_share(&g.agents[i])
            {
                continue;
            }
            let slot = &mut relay.board[k];
            if slot.map_or(true, |n| n.tick < r.tick) {
                // A pre-relay save may already contain a firsthand report.
                relay.seen[i][r.port] = relay.seen[i][r.port].max(r.tick);
                *slot = Some(Note::from_report(i, r, k, t));
            }
        }
        for (i, visit) in visits.iter().enumerate() {
            let Some(k) = *visit else { continue };
            let Some(n) = relay.board[k] else { continue };
            if n.source == i
                || relay.seen[i][n.port] >= n.tick
                || relay.inbox[i].is_some_and(|m| m.note.tick >= n.tick)
            {
                continue;
            }
            let a = &g.agents[i];
            let trust = self.people[i].trust[n.source];
            let threshold = match a.mind.nature.as_str() {
                "仁慈" => 0,
                "谨慎" => 6,
                _ => 3,
            };
            let choice = choose(t - n.tick, trust, threshold, can_share(a));
            let direct = !n.courier
                && g.agents[n.source].pos == a.pos
                && relay.seen[n.source][k] >= n.posted
                && can_share(&g.agents[n.source]);
            relay.inbox[i] = Some(Message {
                note: n,
                read: t,
                direct,
                trust,
                threshold,
                choice,
                check: None,
                stale: t - n.tick >= 240,
                expired: false,
            });
        }
    }
    pub fn message_target(&self, i: usize, t: u64) -> Option<usize> {
        let m = self.message(i)?;
        if m.choice != Choice::Help
            || m.check.is_some()
            || t - m.note.tick >= 240
            || self.people[i].trust[m.note.source] < m.threshold
            || self.report(i).is_some_and(|r| {
                matches!(r.response, Response::Pending | Response::Declined)
                    && t - r.tick < LIFETIME
            })
            || self
                .harbors
                .as_ref()?
                .pharmacy
                .as_ref()
                .and_then(|s| s.route_stamp())
                .is_some_and(|(k, _)| k == m.note.port)
        {
            return None;
        }
        Some(m.note.port)
    }
    pub fn message_recall(&self, i: usize) -> String {
        let Some(m) = self.message(i) else {
            return String::new();
        };
        let n = m.note;
        let channel = if m.direct {
            "当面转告"
        } else if n.courier {
            "跨港邮笺"
        } else {
            "港口短笺"
        };
        let choice = match m.choice {
            Choice::Help => "愿意顺路送药",
            Choice::Doubt => "信任不足，先核实",
            Choice::Old => "消息太旧",
            Choice::Refuse => "个人禁令，不参与",
        };
        let mut text = format!(
            "第{}步在{}号港收到旅人{}的{}：第{}步见{}号港草药{}株，候诊{}人。{}。",
            m.read,
            n.via + 1,
            n.source + 1,
            channel,
            n.tick,
            n.port + 1,
            n.stock,
            n.queue,
            choice
        );
        if let Some(c) = m.check {
            text.push_str(&format!(
                "第{}步亲自核实，草药{}株，候诊{}人，信任增加{}。",
                c.tick, c.stock, c.queue, c.delta
            ));
        } else if m.expired {
            text.push_str("转述已过期。")
        } else if m.stale {
            text.push_str("消息已久，不再据此改道。")
        }
        text
    }
}
fn can_share(a: &Agent) -> bool {
    Mind::allowed_goals(&a.persona).contains(&"助人")
}

#[cfg(test)]
#[path = "../tests/internal/relay.rs"]
mod tests;
