//! Optional promises in a full voyage. Only the simulation can supply delivery evidence.
use crate::{bonds::THREADS, contracts::Delivery, sim::Game, voyage::Voyage};
use serde::{Deserialize, Serialize};

pub const RETURN: [u8; 6] = [21, 20, 19, 18, 15, 22];
pub const FEE: [u32; 6] = [4, 7, 6, 8, 5, 10];

#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Promise {
    pub signed: Option<u8>,
    pub event: u8,
    pub notice: Option<u64>,
    pub missed: Option<u64>,
    pub arrived: Option<u64>,
    pub order: Option<u32>,
    pub via_agent: bool,
    pub benefit: Option<u64>,
}
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Pledges {
    pub delegate: bool,
    #[serde(default)]
    pub mandate_revision: u32,
    pub version: u32,
    pub entries: [Promise; 6],
}
impl Promise {
    pub fn status(&self) -> &'static str {
        match (self.signed, self.missed, self.notice, self.arrived) {
            (None, ..) => "open",
            (Some(1), ..) => "hired",
            (_, Some(_), _, Some(_)) => "repaired",
            (_, Some(_), _, None) => "missed",
            (_, _, Some(_), Some(_)) => "extended",
            (_, _, _, Some(_)) => "kept",
            (_, _, Some(_), _) => "notice",
            _ => "pledged",
        }
    }
}
impl Pledges {
    pub fn valid(&self, v: &Voyage, t: u64) -> bool {
        if v.guild.is_none() || v.history.len() > 24 {
            return false;
        }
        if let Some(d) = &v.contracts.current {
            if d.agent >= 3
                || d.island >= 5
                || d.canceled
                || d.delivered.is_some()
                || d.serial != v.contracts.serial
                || d.deposit > 0 && v.collateral(d.island, d.agent) != d.deposit
            {
                return false;
            }
        }
        let mut changes = 0;
        let mut orders = vec![];
        for d in v.contracts.current.iter().chain(&v.contracts.past) {
            let breach = THREADS.iter().enumerate().find_map(|(id, &(_, _, k, i))| {
                (k == d.island && i == d.agent).then_some(&self.entries[id])
            });
            let due = breach
                .filter(|r| r.order.map_or(true, |serial| serial >= d.serial))
                .and_then(|r| r.missed);
            if (d.deposit != 0 && !due.is_some_and(|t| t <= d.origin))
                || (d.deposit == 0 && due.is_some_and(|t| t < d.origin))
            {
                return false;
            }
        }
        for (id, r) in self.entries.iter().enumerate() {
            let (source, callback, port, agent) = THREADS[id];
            let letter = &v.letters[id];
            if r.signed != letter.choice || r.arrived.is_some() != r.order.is_some() {
                return false;
            }
            let Some(choice) = r.signed else {
                if r != &Promise::default() || letter.fulfilled || letter.tick != 0 {
                    return false;
                }
                continue;
            };
            let Some(begin) = v.history.get(source as usize - 1) else {
                return false;
            };
            if letter.tick < begin.tick
                || letter.tick > t
                || choice > 1
                || letter.source != source
                || letter.recipient != agent
                || r.event <= source
                || r.event > v.event
                || r.event > 25
                || v.history
                    .get(r.event as usize - 2)
                    .map_or(true, |h| h.tick > letter.tick)
                || v.history
                    .get(r.event as usize - 1)
                    .is_some_and(|h| h.tick < letter.tick)
                || r.via_agent
                    && ((!self.delegate && self.mandate_revision == 0) || r.event >= callback)
            {
                return false;
            }
            changes += 1;
            if choice == 1 {
                if !letter.fulfilled
                    || r != &(Promise {
                        signed: Some(1),
                        event: r.event,
                        via_agent: r.via_agent,
                        ..Default::default()
                    })
                {
                    return false;
                }
                continue;
            }
            let follow = v.history.get(callback as usize - 1).map(|x| x.tick);
            if letter.fulfilled != r.arrived.is_some() {
                return false;
            }
            if let Some(at) = r.notice {
                if r.event > callback
                    || at < letter.tick
                    || at > t
                    || follow.is_some_and(|f| at > f)
                {
                    return false;
                }
                changes += 1;
            }
            if let Some(at) = r.arrived {
                let serial = r.order.unwrap();
                if at <= letter.tick
                    || at > t
                    || r.notice.is_some_and(|n| at <= n)
                    || serial == 0
                    || serial > v.contracts.serial
                    || orders.contains(&serial)
                    || v.contracts.completed[port] == 0
                {
                    return false;
                }
                if v.contracts
                    .current
                    .as_ref()
                    .is_some_and(|d| d.serial == serial)
                {
                    return false;
                }
                if let Some(d) = v.contracts.past.iter().find(|d| d.serial == serial) {
                    if d.agent != agent
                        || d.island != port
                        || d.delivered != Some(at)
                        || d.canceled
                        || d.origin < letter.tick
                    {
                        return false;
                    }
                } else if v.contracts.serial - serial < 16 {
                    return false;
                }
                orders.push(serial);
                changes += 1;
            }
            let last = v.history.get(RETURN[id] as usize - 1).map(|x| x.tick);
            let deadline = if r.event > callback {
                None
            } else if r.notice.is_some() {
                last
            } else {
                follow
            };
            if r.missed.is_some_and(|m| {
                Some(m) != deadline || m < letter.tick || r.arrived.is_some_and(|a| a <= m)
            }) {
                return false;
            }
            if let Some(limit) = deadline {
                if r.arrived.map_or(true, |a| a > limit) && r.missed.is_none() {
                    return false;
                }
            }
            if r.missed.is_some() {
                changes += 1;
            }
            let benefit = last.filter(|&e| {
                r.event <= callback && r.arrived.is_some_and(|a| a <= e) && r.missed.is_none()
            });
            if benefit != r.benefit {
                return false;
            }
            if benefit.is_some() {
                changes += 1;
            }
        }
        self.version == changes
    }
}
impl Voyage {
    pub fn promise_version(&self) -> Option<u32> {
        self.pledges.as_ref().map(|p| p.version)
    }
    pub fn set_mandate(&mut self, version: u32, revision: u32, value: bool) -> bool {
        let Some(p) = self.pledges.as_mut() else {
            return false;
        };
        if p.version != version
            || p.mandate_revision != revision
            || revision == u32::MAX
            || p.delegate == value
        {
            return false;
        }
        p.delegate = value;
        p.mandate_revision += 1;
        true
    }
    pub fn pledge_ready(&self, id: usize) -> bool {
        self.pledges.as_ref().is_some_and(|p| {
            let r = &p.entries[id];
            r.event <= THREADS[id].1
                && r.arrived.is_some()
                && r.missed.is_none()
                && r.benefit.is_none()
        })
    }
    pub fn collateral(&self, port: usize, i: usize) -> u32 {
        if self.pledges.as_ref().is_some_and(|p| {
            p.entries.iter().enumerate().any(|(id, r)| {
                THREADS[id].2 == port && THREADS[id].3 == i && r.status() == "missed"
            })
        }) {
            4
        } else {
            0
        }
    }
    pub fn give_notice(&mut self, t: u64, id: usize, version: u32) -> bool {
        let Some(&(_, callback, k, i)) = THREADS.get(id) else {
            return false;
        };
        let Some(p) = self.pledges.as_mut() else {
            return false;
        };
        let r = &mut p.entries[id];
        if p.version != version || self.event > callback || r.status() != "pledged" {
            return false;
        }
        r.notice = Some(t);
        p.version += 1;
        self.adjust_trust(id, k, i, -2);
        true
    }
    fn adjust_trust(&mut self, id: usize, k: usize, i: usize, delta: i16) {
        self.ports[k].goodwill(i32::from(delta));
        if id == 0 {
            let old = self.people[2].trust[i];
            self.people[2].trust[i] = (old + delta).clamp(old.min(-100), old.max(100));
        }
    }
    pub fn record_arrival(&mut self, d: &Delivery) {
        let Some(t) = d.delivered else {
            return;
        };
        for (id, &(_, _, k, i)) in THREADS.iter().enumerate() {
            if d.agent != i
                || d.island != k
                || d.canceled
                || self.letters[id].choice != Some(0)
                || self.letters[id].fulfilled
            {
                continue;
            }
            if let Some(book) = self.pledges.as_mut() {
                if d.origin < self.letters[id].tick || self.letters[id].tick >= t {
                    continue;
                }
                let r = &mut book.entries[id];
                r.arrived = Some(t);
                r.order = Some(d.serial);
                book.version += 1;
                if r.missed.is_some() {
                    self.letters[id].fulfilled = true;
                    self.adjust_trust(id, k, i, 5);
                    self.people[i].xp += 1;
                    continue;
                }
            }
            self.on_delivery(i, k);
        }
    }
    pub fn pledge_callbacks(&mut self, e: u8, t: u64) {
        if self.pledges.is_none() {
            return;
        }
        for (id, &(_, callback, k, i)) in THREADS.iter().enumerate() {
            let p = self.pledges.as_mut().unwrap();
            let r = &mut p.entries[id];
            if r.event > callback
                || r.signed != Some(0)
                || r.benefit.is_some()
                || r.missed.is_some()
            {
                continue;
            }
            if r.arrived.is_none() {
                if e == if r.notice.is_some() {
                    RETURN[id]
                } else {
                    callback
                } {
                    r.missed = Some(t);
                    p.version += 1;
                    self.adjust_trust(id, k, i, -10);
                }
            } else if e == RETURN[id] {
                r.benefit = Some(t);
                p.version += 1;
                match id {
                    0 => {
                        self.people[1].rope += 1;
                        self.people[2].rope += 1;
                    }
                    1 => {
                        self.charts += 1;
                        self.ports[4].route = true;
                    }
                    2 => {
                        self.ports[1].clinic = true;
                        self.ports[1].treat(u32::MAX);
                        self.ledger.herb += 2;
                    }
                    3 => self.boats += 1,
                    4 => self.ledger.ore += 2,
                    _ => {
                        let heir = self.heir.unwrap();
                        self.people[heir].xp += 2;
                        self.people[heir].rope += 1;
                    }
                }
            }
        }
    }
    // An unaccepted offer never produces a breach. A late voluntary job stays
    // available, but cannot change the outcome of a meeting that already happened.
    pub fn advice(&self, g: &Game, id: usize) -> usize {
        let (_, _, k, i) = THREADS[id];
        let a = &g.agents[i];
        if a.hp < 40 || self.busy(i) {
            return 2;
        }
        if a.mind.nature == "精明"
            && self.ledger.gold >= FEE[id] + if self.debt > 0 { 0 } else { 10 }
        {
            return 1;
        }
        if a.mind.nature == "谨慎" && (!self.ports[k].route || g.storm()) {
            return 2;
        }
        if id == 2 && self.ledger.herb < 2 {
            return 2;
        }
        if self.ports[k].patients >= 3
            || a.mind.nature == "仁慈"
            || id == 0 && self.people[1].favor[2] > 0
        {
            return 0;
        }
        if self.callings.as_ref().is_some_and(|c| c[i].home() == k)
            || a.mind.nature == "好奇" && k == 4
            || a.mind.nature == "勇敢"
        {
            return 0;
        }
        2
    }
    pub fn agent_letters(&mut self, g: &mut Game) {
        if !self.pledges.as_ref().is_some_and(|p| p.delegate)
            || !self.auto
            || self.event >= 24
            || self.waiting
            || self.watch().is_some()
            || self.distress().is_some()
            || self.field().is_some()
            || matches!(self.event, 6..=8 | 17 | 23)
            || g.tick % 10 != 0
        {
            return;
        }
        let mut ids = [0, 1, 2, 3, 4, 5];
        ids.sort_by_key(|&id| THREADS[id].1);
        for id in ids {
            let (source, callback, k, i) = THREADS[id];
            if self.event <= source || self.event >= RETURN[id] || self.letters[id].fulfilled {
                continue;
            }
            if self.letters[id].choice.is_none() {
                if self.event >= callback {
                    continue;
                }
                let opinion = self.advice(g, id);
                if opinion == 2 || !self.correspond(g, id, opinion as u8) {
                    continue;
                }
                self.pledges.as_mut().unwrap().entries[id].via_agent = true;
                if opinion == 1 {
                    continue;
                }
            }
            if self.event + 1 >= callback && self.event <= callback && !self.contracts.locked(i) {
                self.give_notice(g.tick, id, self.promise_version().unwrap());
            }
            if self.contracts.current.is_some()
                || self.busy(i)
                || self.event >= callback
                    && self.pledges.as_ref().unwrap().entries[id].notice.is_none()
            {
                continue;
            }
            if self.dispatch(g, self.contracts.serial, k, i) {
                break;
            }
        }
    }
}
