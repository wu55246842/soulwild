//! A sealed message is addressed to one of two safe havens. The courier
//! walks the real map. A single signal lets them revise the destination.
use crate::{
    sim::{Game, Mind},
    voyage::Voyage,
    world::{Map, N},
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
#[cfg(test)]
#[path = "../tests/internal/mail.rs"]
mod tests;

fn ports(event: u8) -> Option<[usize; 2]> {
    match event {
        1 => Some([1, 2]),
        11 => Some([3, 1]),
        18 => Some([4, 3]),
        _ => None,
    }
}
fn reply(event: u8) -> u8 {
    match event {
        1 => 10,
        _ => 19,
    }
}
fn window(event: u8, level: u8) -> u64 {
    (match event {
        1 => 65,
        11 => 90,
        _ => 100,
    }) + [42, 17, 0][level as usize]
        - 17
}
fn route(map: &Map, from: usize, port: usize) -> Vec<usize> {
    map.path(from, map.landmark(port as u8 + 1, "village").pos)
}
// Stop before the first crossing or a third of the way to a local destination.
fn fork(map: &Map, path: &[usize]) -> usize {
    let third = (path.len() / 3).max(1);
    path.iter()
        .rev()
        .position(|&p| map.tiles[p] < 2)
        .unwrap_or(third)
        .clamp(1, third)
        .min(path.len())
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct Offer {
    pub event: u8,
    pub tick: u64,
    pub agent: usize,
    pub revision: u64,
    pub port: usize,
    pub phase: u8,
    pub light: bool,
    pub eta: u64,
    pub sea: u32,
    pub storms: u32,
    pub detours: u32,
    pub camps: u32,
    pub distance: usize,
    pub deadline: u64,
    pub focus: bool,
    pub repeat: bool,
    pub pick: bool,
    pub reason: u8,
}
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Mail {
    pub event: u8,
    pub agent: usize,
    pub from: usize,
    pub turn_at: usize,
    pub first: Offer,
    pub reached: Option<u64>,
    pub order: Option<u64>,
    pub second: Option<Offer>,
    pub arrived: Option<u64>,
    pub answered: Option<u64>,
    pub automatic: bool,
}
impl Mail {
    pub fn target(&self) -> usize {
        self.second.as_ref().unwrap_or(&self.first).port
    }
    pub fn signal(&self) -> bool {
        self.reached.is_some() && self.order.is_none()
    }
    pub fn on_time(&self) -> bool {
        self.arrived.is_some_and(|t| t <= self.first.deadline)
    }
}
impl Voyage {
    pub fn mail_run(&self) -> Option<&Mail> {
        self.mail.last().filter(|m| m.arrived.is_none())
    }
    fn mail_available(&self, g: &Game) -> bool {
        self.journal.is_some()
            && g.schema >= 13
            && self.waiting
            && !self.auto
            && g.speed == 0
            && ports(self.event).is_some()
            && self.mail.last().map_or(true, |m| m.event < self.event)
            && self.field().is_none()
            && self.watch().is_none()
            && self.distress().is_none()
    }
    fn past_mail(&self, i: usize, k: usize, e: u8) -> bool {
        self.mail
            .iter()
            .any(|m| m.event < e && m.agent == i && m.target() == k && m.on_time())
    }
    fn mail_options(&self, g: &Game) -> Vec<Offer> {
        let Some(destinations) = ports(self.event) else {
            return vec![];
        };
        let run = self.mail_run();
        if !self.mail_available(g) && !run.is_some_and(Mail::signal) {
            return vec![];
        }
        let mut offers = vec![];
        for (i, a) in g.agents.iter().enumerate() {
            if let Some(m) = run {
                if m.agent != i {
                    continue;
                }
            } else if self.busy(i)
                || a.hp < 40
                || !Mind::allowed_goals(&a.persona).contains(&"助人")
            {
                continue;
            }
            let own = &a.mind.nature;
            let start = offers.len();
            for port in destinations {
                let path = if run.is_some_and(|m| m.first.port == port) {
                    a.path.clone()
                } else {
                    route(&g.map, a.pos, port)
                };
                let signal = if run.is_none() {
                    Some(fork(&g.map, &path))
                } else {
                    None
                };
                let focus = a
                    .focus(&g.map)
                    .is_some_and(|p| usize::from(p.island) == port + 1);
                let repeat = self.past_mail(i, port, self.event);
                for light in [false, true] {
                    if light
                        && (run.is_none()
                            || self.ledger.ore == 0
                            || !path.iter().any(|&p| g.map.tiles[p] < 2))
                    {
                        continue;
                    }
                    let mut o = Offer {
                        event: self.event,
                        tick: g.tick,
                        agent: i,
                        revision: a.revision,
                        port,
                        phase: u8::from(run.is_some()),
                        light,
                        eta: g.tick,
                        sea: 0,
                        storms: 0,
                        detours: 0,
                        camps: 0,
                        distance: path.len(),
                        deadline: run.map_or(g.tick + window(self.event, self.difficulty), |m| {
                            m.first.deadline
                        }),
                        focus,
                        repeat,
                        pick: false,
                        reason: 0,
                    };
                    let mut energy = a.energy;
                    for (j, &p) in path.iter().rev().enumerate() {
                        if signal == Some(j) {
                            o.eta += 1
                        }
                        o.eta += 1;
                        if g.map.tiles[p] < 2 {
                            o.sea += 1;
                            let rain = crate::climate::storm(g.map.seed, o.eta);
                            let detour = self.passage(port, o.eta);
                            o.storms += u32::from(rain);
                            o.detours += u32::from(detour);
                            if !light {
                                o.eta +=
                                    u64::from(Self::sea_delay(&g.map, port, o.eta, rain, detour))
                            }
                        }
                        energy -= 1;
                        if energy <= 0 {
                            energy = 45;
                            o.camps += 1;
                            o.eta += 10
                        }
                    }
                    if signal == Some(path.len()) {
                        o.eta += 1
                    }
                    o.eta += 1;
                    offers.push(o);
                }
            }
            // Only personal traits, prior deliveries and public port conditions enter the decision.
            let score = |o: &Offer| {
                let k = o.port;
                let style = match own.as_str() {
                    "仁慈" => {
                        self.ports[k].patients.min(8) as i64 * 12 + if k == 1 { 24 } else { 0 }
                    }
                    "谨慎" => -i64::from(o.sea + o.storms * 2 + o.detours * 2 + o.camps * 5),
                    "好奇" => {
                        if k == 4 || k == 2 {
                            35
                        } else {
                            0
                        }
                    }
                    "勇敢" => {
                        if !self.ports[k].route || k == 3 {
                            38
                        } else {
                            0
                        }
                    }
                    _ => {
                        if k == 2 || k == 3 {
                            30
                        } else {
                            0
                        }
                    }
                };
                let loyal = run.is_some_and(|m| m.first.port == k);
                (
                    i64::from(o.eta <= o.deadline) * 95
                        + i64::from(o.focus) * 55
                        + i64::from(o.repeat) * 35
                        + i64::from(loyal) * 18
                        + style
                        - (o.eta - o.tick) as i64 / 2,
                    std::cmp::Reverse(o.eta),
                    std::cmp::Reverse(k),
                )
            };
            // An automatic courier may suggest a free detour, never spend shared ore.
            let only_timely = offers[start..]
                .iter()
                .filter(|o| !o.light && o.eta <= o.deadline)
                .count()
                == 1;
            if let Some(best) = offers[start..]
                .iter_mut()
                .filter(|o| !o.light)
                .max_by_key(|o| score(o))
            {
                best.pick = true;
                best.reason = if only_timely && best.eta <= best.deadline {
                    8
                } else if best.focus {
                    1
                } else if best.repeat {
                    2
                } else {
                    match own.as_str() {
                        "谨慎" => 3,
                        "仁慈" => 4,
                        "好奇" => 5,
                        "勇敢" => 6,
                        _ => 7,
                    }
                };
            }
        }
        offers
    }
    pub fn post_info(&self, g: &Game) -> Option<Value> {
        let m = self.mail_run();
        if m.is_none() && !self.mail_available(g) {
            return None;
        }
        let offers = self.mail_options(g);
        let refused: Vec<_> = g
            .agents
            .iter()
            .enumerate()
            .map(|(i, a)| {
                if self.busy(i) {
                    1
                } else if a.hp < 40 {
                    2
                } else if !Mind::allowed_goals(&a.persona).contains(&"助人") {
                    3
                } else {
                    0
                }
            })
            .collect();
        Some(
            json!({"offers":offers,"refused":refused,"ports":ports(self.event),
        "signal":m.is_some_and(Mail::signal),"active":m.is_some(),"reply":reply(self.event)}),
        )
    }
    pub fn post(&mut self, g: &mut Game, offer: Offer) -> bool {
        if self.auto || g.speed != 0 || !self.mail_options(g).contains(&offer) {
            return false;
        }
        self.commit_mail(g, offer, false);
        true
    }
    fn commit_mail(&mut self, g: &mut Game, o: Offer, automatic: bool) {
        let a = &mut g.agents[o.agent];
        let dest = g.map.landmark(o.port as u8 + 1, "village");
        let path = if self.mail_run().is_some_and(|m| m.first.port == o.port) {
            a.path.clone()
        } else {
            route(&g.map, a.pos, o.port)
        };
        a.cancel();
        a.dest = g.map.sites.iter().position(|s| s.id == dest.id);
        a.path = path;
        a.revision += 1;
        a.reason = format!("传送密信 · {}", dest.name);
        if o.phase == 0 {
            self.waiting = false;
            self.mail.push(Mail {
                event: o.event,
                agent: o.agent,
                from: a.pos,
                turn_at: fork(&g.map, &a.path),
                first: o,
                reached: None,
                order: None,
                second: None,
                arrived: None,
                answered: None,
                automatic: false,
            });
        } else {
            let m = self.mail.last_mut().unwrap();
            self.ledger.ore -= u32::from(o.light);
            if o.port != m.first.port {
                a.reason = format!("密信转投 · {}", dest.name)
            }
            m.order = Some(g.tick);
            m.second = Some(o);
            m.automatic = automatic;
        }
        a.note(g.tick, a.reason.clone());
        if g.speed == 0 {
            g.speed = self.speed
        }
    }
    pub fn advance_mail(&mut self, g: &mut Game) {
        let Some(m) = self.mail_run() else { return };
        if m.signal() {
            if self.auto {
                if let Some(o) = self.mail_options(g).into_iter().find(|o| o.pick) {
                    self.commit_mail(g, o, true)
                }
            }
            return;
        }
        let k = m.target();
        let light = m.second.as_ref().is_some_and(|o| o.light);
        let a = &mut g.agents[m.agent];
        if a.tired > 0 {
            a.tired -= 1;
            return;
        }
        if m.reached.is_none() && m.first.distance - a.path.len() == m.turn_at {
            self.mail.last_mut().unwrap().reached = Some(g.tick);
            a.reason = "等待岸边信号".into();
            if !self.auto {
                self.speed = g.speed.max(1);
                g.speed = 0
            }
            return;
        }
        if let Some(p) = a.path.pop() {
            a.pos = p;
            a.history.push(p);
            if a.history.len() > 90 {
                a.history.remove(0);
            }
            a.energy = (a.energy - 1).max(0);
            if !light && g.map.tiles[p] < 2 {
                let rain = crate::climate::storm(g.map.seed, g.tick);
                a.tired = Self::sea_delay(&g.map, k, g.tick, rain, self.passage(k, g.tick));
            }
            if a.energy == 0 {
                a.energy = 45;
                a.tired += 10
            }
            return;
        }
        let dest = g.map.landmark(k as u8 + 1, "village");
        debug_assert_eq!(a.pos, dest.pos);
        let m = self.mail.last_mut().unwrap();
        m.arrived = Some(g.tick);
        let prompt = if m.on_time() {
            "密信准时送达"
        } else {
            "密信错过潮窗"
        };
        self.ports[k].trust = (self.ports[k].trust + if m.on_time() { 3 } else { 1 }).min(999_999);
        a.cancel();
        a.revision += 1;
        a.reason = format!("{prompt} · {}", dest.name);
        a.note(g.tick, a.reason.clone());
        // The intended port may have changed at the signal. Only the final stop was seen.
        let courier = m.agent;
        self.check_message(courier,k,g.tick);
        self.observe_herbs(courier, a, k, g.tick, 0);
        self.waiting = true;
        self.opened = g.tick;
        if !self.auto {
            self.speed = g.speed.max(1);
            g.speed = 0
        }
    }
    pub fn mail_reply(&mut self, e: u8, t: u64) {
        for m in self
            .mail
            .iter_mut()
            .filter(|m| reply(m.event) == e && m.answered.is_none())
        {
            m.answered = Some(t);
            if m.on_time() {
                match m.target() {
                    1 => self.ledger.herb += 2,
                    2 => self.ledger.ore += 2,
                    3 => self.ledger.wood += 3,
                    _ => self.charts += 1,
                }
            }
        }
    }
    pub fn mail_valid(&self, g: &Game) -> bool {
        if self.mail.is_empty() {
            return true;
        }
        if self.mail.len() > 3 || self.journal.is_none() || g.schema < 13 || self.difficulty > 2 {
            return false;
        }
        for (index, m) in self.mail.iter().enumerate() {
            let Some(targets) = ports(m.event) else {
                return false;
            };
            if m.agent >= 3
                || m.from >= N
                || m.event > self.event
                || index > 0 && self.mail[index - 1].event >= m.event
                || m.first.tick > g.tick
                || m.first.deadline != m.first.tick + window(m.event, self.difficulty)
                || m.first.light
                || m.first.phase != 0
                || m.first.revision > u64::MAX - 10000
                || m.answered
                    != self
                        .history
                        .get(reply(m.event) as usize - 1)
                        .map(|h| h.tick)
                || m.order != m.second.as_ref().map(|o| o.tick)
                || m.event > 1
                    && self
                        .history
                        .get(usize::from(m.event) - 2)
                        .map_or(true, |h| h.tick > m.first.tick)
                || m.reached.is_some_and(|t| t <= m.first.tick || t > g.tick)
                || m.order
                    .is_some_and(|t| t > g.tick || m.reached.map_or(true, |r| t < r))
                || m.automatic && m.second.as_ref().map_or(true, |o| !o.pick || o.light)
                || m.second
                    .as_ref()
                    .is_some_and(|o| o.phase != 1 || o.revision != m.first.revision + 1)
                || m.arrived.is_some_and(|t| {
                    t > g.tick
                        || m.order.map_or(true, |at| at >= t)
                        || self
                            .history
                            .get(m.event as usize - 1)
                            .is_some_and(|h| t > h.tick)
                })
            {
                return false;
            }
            for o in std::iter::once(&m.first).chain(m.second.iter()) {
                if o.event != m.event
                    || o.agent != m.agent
                    || !targets.contains(&o.port)
                    || o.distance > N
                    || o.deadline != m.first.deadline
                    || o.eta <= o.tick
                    || o.eta > o.tick + 60000
                    || o.sea as usize > o.distance
                    || o.camps > 201
                    || o.storms > o.sea
                    || o.detours > o.sea
                    || o.pick != (o.reason > 0)
                    || o.reason > 8
                    || o.light && (o.pick || o.sea == 0)
                    || o.repeat != self.past_mail(m.agent, o.port, m.event)
                {
                    return false;
                }
            }
            let mut path = route(&g.map, m.from, m.first.port);
            if m.first.distance != path.len()
                || m.turn_at != fork(&g.map, &path)
                || m.reached
                    .is_some_and(|at| at < m.first.tick + m.turn_at as u64 + 1)
            {
                return false;
            }
            let mut from = m.from;
            if m.reached.is_some() {
                for _ in 0..m.turn_at {
                    from = path.pop().unwrap()
                }
            }
            if let Some(o) = &m.second {
                if o.port != m.first.port {
                    path = route(&g.map, from, o.port)
                }
                if o.distance != path.len()
                    || m.arrived
                        .is_some_and(|at| at < o.tick + o.distance as u64 + 1)
                {
                    return false;
                }
            }
            if m.arrived.is_none() {
                let a = &g.agents[m.agent];
                let k = m.target();
                let Some(d) = a.dest.and_then(|id| g.map.sites.get(id)) else {
                    return false;
                };
                if self.event != m.event
                    || self.waiting
                    || self.watch().is_some()
                    || self.distress().is_some()
                    || self.field().is_some()
                    || self.contracts.locked(m.agent)
                    || d.kind != "village"
                    || d.island as usize != k + 1
                    || a.tired > 13
                    || a.revision != m.first.revision + 1 + u64::from(m.order.is_some())
                    || !path.starts_with(&a.path)
                    || a.pos != path.get(a.path.len()).copied().unwrap_or(from)
                    || m.signal()
                        && (a.tired != 0
                            || a.path.len() != path.len()
                            || !self.auto && g.speed != 0)
                    || m.reached.is_none() && path.len() - a.path.len() > m.turn_at
                {
                    return false;
                }
            }
        }
        true
    }
    pub fn mail_recall(&self, i: usize) -> String {
        let mut facts = String::new();
        for m in self
            .mail
            .iter()
            .filter(|m| m.agent == i && m.arrived.is_some())
        {
            facts.push_str(&format!(
                " E{:02}密信原定第{}岛，实际第{}岛，准时{}，已回信{}。",
                m.event,
                m.first.port + 1,
                m.target() + 1,
                m.on_time(),
                m.answered.is_some()
            ));
        }
        facts
    }
}
