//! Each distress signal owns the scout and, once accepted, one available escort.
//! The two travelers walk the route together after meeting. The village service
//! works on credit, including when all three travelers are unavailable.
use crate::{
    sim::{Agent, Game, Mind},
    voyage::Voyage,
    world::{distance, Map},
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const INCIDENTS: [u8; 3] = [8, 15, 22];

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Approach,
    Signal,
    Inbound,
    Triage,
    Carry,
    Ward,
    Done,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Rescue {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consultation: Option<crate::care::Consultation>,
    pub event: u8,
    pub stage: Stage,
    pub scout: usize,
    pub site: u32,
    pub helper: Option<usize>,
    pub started: u64,
    pub signal: Option<u64>,
    pub deadline: Option<u64>,
    pub reached: Option<u64>,
    pub finished: Option<u64>,
    pub injury: i32,
    pub treatment: Option<u8>,
    pub port: Option<usize>,
    pub bill: u32,
    pub herbs: u32,
    pub food: u32,
    pub repaid: bool,
    pub late: bool,
    pub ward_until: Option<u64>,
    pub hp_after: Option<i32>,
}

impl Rescue {
    pub fn waiting(&self) -> bool {
        matches!(self.stage, Stage::Signal | Stage::Triage)
    }
    pub fn involved(&self, i: usize) -> bool {
        self.scout == i || self.helper == Some(i)
    }
    fn valid(&self, g: &Game, v: &Voyage) -> bool {
        let t = g.tick;
        if self.scout >= 3
            || self.helper.is_some_and(|h| h >= 3 || h == self.scout)
            || self.port.is_some_and(|p| p >= 5)
            || self.started > t
            || self.injury < 0
            || self.injury > 100
            || self.food > 1
            || self.herbs > 1
            || self.bill > 15
            || self.treatment.is_some_and(|c| c > 2)
            || self.hp_after.is_some_and(|hp| !(1..=100).contains(&hp))
        {
            return false;
        }
        let Some(site) = g.map.sites.iter().find(|s| s.id == self.site) else {
            return false;
        };
        let (scout, island, kind) = match self.event {
            8 => {
                let Some(f) = &v.fleet else { return false };
                if f.winner > 1 {
                    return false;
                }
                (
                    if f.on_time == Some([true, true]) {
                        0
                    } else {
                        2 - f.winner
                    },
                    if v.history[7].choice == 0 { 4 } else { 1 },
                    "tower",
                )
            }
            15 => (2, 3, "ruin"),
            22 => (v.heir.unwrap_or(3), 5, "ruin"),
            _ => return false,
        };
        if self.scout != scout
            || self
                .consultation
                .as_ref()
                .is_some_and(|c| !c.valid(self, v, t))
            || site.island != island
            || site.kind != kind
            || self.bill
                != if self.treatment == Some(2) {
                    9 + 3 * u32::from(v.difficulty)
                } else {
                    0
                }
            || self.food > 0 && self.helper.is_none()
            || self.treatment == Some(0) && self.herbs != 1
            || self.stage != Stage::Done && self.stage != Stage::Ward && self.herbs != 0
            || self
                .reached
                .zip(self.deadline)
                .is_some_and(|(t, d)| self.late != (t > d))
        {
            return false;
        }
        let mut prev = self.started;
        for x in [self.signal, self.reached, self.finished]
            .into_iter()
            .flatten()
        {
            if x < prev || x > t {
                return false;
            }
            prev = x
        }
        if self.signal.is_some() != self.deadline.is_some()
            || self
                .signal
                .zip(self.deadline)
                .is_some_and(|(s, d)| d <= s || d > s + 240)
            || self.stage == Stage::Approach && self.signal.is_some()
            || self.stage != Stage::Approach && self.signal.is_none()
            || self.finished.is_some() != (self.stage == Stage::Done)
            || self.finished.is_some() != self.hp_after.is_some()
            || self.treatment.is_some()
                != matches!(self.stage, Stage::Carry | Stage::Ward | Stage::Done)
            || self.reached.is_some()
                != (self.helper.is_some() && !matches!(self.stage, Stage::Inbound))
            || self.port.is_some() != matches!(self.treatment, Some(1 | 2))
            || self.ward_until.is_some()
                != (self.port.is_some() && matches!(self.stage, Stage::Done | Stage::Ward))
            || self.ward_until.is_some_and(|end| end > t + 120)
            || self.helper.is_some()
                != (matches!(self.stage, Stage::Inbound | Stage::Triage)
                    || matches!(self.treatment, Some(0 | 1)))
            || self.repaid && (self.helper.is_none() || self.finished.is_none())
        {
            return false;
        }
        if self.stage == Stage::Done {
            return true;
        }
        if v.event != self.event + 1
            || v.waiting
            || v.field().is_some()
            || v.contracts
                .current
                .as_ref()
                .is_some_and(|d| self.involved(d.agent))
        {
            return false;
        }
        let a = &g.agents[self.scout];
        let at = |a: &Agent, pos| a.pos == pos && a.path.is_empty() && a.dest.is_none();
        let moving = |a: &Agent, id| a.dest.is_some_and(|j| g.map.sites[j].id == id);
        let b = self.helper.map(|h| &g.agents[h]);
        match self.stage {
            Stage::Approach => moving(a, self.site),
            Stage::Signal => at(a, site.pos),
            Stage::Inbound => at(a, site.pos) && b.is_some_and(|h| moving(h, self.site)),
            Stage::Triage => at(a, site.pos) && b.is_some_and(|h| at(h, site.pos)),
            Stage::Carry | Stage::Ward => {
                let Some(port) = self.port else { return false };
                let village = g.map.landmark(port as u8 + 1, "village");
                if self.stage == Stage::Carry {
                    moving(a, village.id)
                        && b.map_or(true, |h| {
                            h.pos == a.pos && h.path == a.path && h.dest == a.dest
                        })
                } else {
                    at(a, village.pos) && b.map_or(true, |h| at(h, village.pos))
                }
            }
            _ => false,
        }
    }
}

fn head_to(g: &mut Game, i: usize, id: u32, reason: &str) {
    let a = &mut g.agents[i];
    let j = g.map.sites.iter().position(|s| s.id == id).unwrap();
    let site = &g.map.sites[j];
    a.cancel();
    a.dest = Some(j);
    a.path = g.map.path(a.pos, site.pos);
    a.reason = format!("{} · {}", reason, site.name);
    a.note(g.tick, a.reason.clone());
    a.revision += 1;
}

fn move_one(map: &Map, a: &mut Agent, delay: u32, slow: bool) -> bool {
    if a.tired > 0 {
        a.tired -= 1;
        return false;
    }
    if let Some(pos) = a.path.pop() {
        a.pos = pos;
        a.history.push(pos);
        if a.history.len() > 90 {
            a.history.remove(0);
        }
        a.energy = (a.energy - 1).max(0);
        if map.tiles[pos] < 2 {
            a.tired = delay
        }
        if slow {
            a.tired += 1
        }
        if a.energy == 0 {
            a.tired += 10;
            a.energy = 45
        }
        false
    } else {
        a.dest = None;
        true
    }
}

impl Voyage {
    pub fn distress(&self) -> Option<&Rescue> {
        self.rescues
            .as_ref()?
            .last()
            .filter(|r| r.stage != Stage::Done)
    }
    pub fn rescue_wait(&self) -> bool {
        self.distress().is_some_and(Rescue::waiting)
    }
    pub fn rescue_valid(&self, g: &Game) -> bool {
        self.rescues.as_ref().map_or(true, |rs| {
            rs.len() == INCIDENTS.iter().filter(|&&e| e < self.event).count()
                && rs.iter().enumerate().all(|(n, r)| {
                    r.event == INCIDENTS[n]
                        && self
                            .history
                            .get(r.event as usize - 1)
                            .is_some_and(|e| e.tick == r.started)
                        && r.valid(g, self)
                })
        })
    }
    pub fn start_rescue(&mut self, g: &mut Game, e: u8) {
        if self.rescues.is_none() || !INCIDENTS.contains(&e) {
            return;
        }
        let (i, island, kind) = match e {
            8 => {
                let f = self.fleet.as_ref().unwrap();
                let i = if f.on_time == Some([true, true]) {
                    0
                } else {
                    2 - f.winner
                };
                (i, if self.saved_crew { 4 } else { 1 }, "tower")
            }
            15 => (2, 3, "ruin"),
            _ => (self.heir.unwrap(), 5, "ruin"),
        };
        if self.contracts.locked(i) {
            self.recall_delivery(g, self.contracts.serial);
        }
        let site = g.map.landmark(island, kind).id;
        head_to(g, i, site, "前往险区");
        self.rescues.as_mut().unwrap().push(Rescue {
            consultation: None,
            event: e,
            stage: Stage::Approach,
            scout: i,
            site,
            helper: None,
            started: g.tick,
            signal: None,
            deadline: None,
            reached: None,
            finished: None,
            injury: 0,
            treatment: None,
            port: None,
            bill: 0,
            herbs: 0,
            food: 0,
            repaid: false,
            late: false,
            ward_until: None,
            hp_after: None,
        });
    }
    fn rescue_delay(&self, g: &Game, site: usize, t: u64) -> u32 {
        let k = usize::from(g.map.sites[site].island) - 1;
        let rain = crate::climate::storm(g.map.seed, t);
        Self::sea_delay(&g.map, k, t, rain, self.passage(k, t))
    }
    fn rescue_eta(&self, g: &Game, i: usize, site: usize) -> u64 {
        let a = &g.agents[i];
        let mut energy = a.energy;
        let mut t = g.tick;
        for p in g.map.path(a.pos, g.map.sites[site].pos).into_iter().rev() {
            t += 1;
            if g.map.tiles[p] < 2 {
                t += u64::from(self.rescue_delay(g, site, t))
            }
            energy -= 1;
            if energy <= 0 {
                t += 10;
                energy = 45
            }
        }
        t + 1
    }
    fn triage_port(&self, g: &Game, r: &Rescue) -> usize {
        let pos = g.agents[r.scout].pos;
        (0..5)
            .min_by_key(|&k| {
                let p = &self.ports[k];
                distance(pos, g.map.landmark(k as u8 + 1, "village").pos)
                    + if p.clinic && p.stock[2] > 0 { 0 } else { 48 }
                    + p.patients as usize * 3
            })
            .unwrap()
    }
    pub fn terms(&self, g: &Game, r: &Rescue, i: usize) -> &'static str {
        let a = &g.agents[i];
        if r.scout == i || self.busy(i) {
            return "busy";
        }
        if a.hp < 35 {
            return "injured";
        }
        if !Mind::allowed_goals(&a.persona).contains(&"助人") {
            return "belief";
        }
        if self.people[i].favor[r.scout] > 0 {
            return "favor";
        }
        if r.event == 8 {
            if let Some(w) = &self.word {
                if self.kept_word() == Some(false) && r.scout == w.courier && i == 0 {
                    return "amends";
                }
                if self.kept_word() == Some(true) && w.courier == i {
                    return "grateful";
                }
            }
        }
        if a.mind.nature == "仁慈" || self.people[i].trust[r.scout] >= 6 {
            return "volunteer";
        }
        if a.mind.nature == "谨慎" && a.hp < 65 {
            return "risk";
        }
        if self.ledger.food == 0 {
            return "empty";
        }
        "ration"
    }
    pub fn rescue_info(&self, g: &Game) -> Option<Value> {
        let r = self.distress()?;
        let site = g.map.sites.iter().position(|s| s.id == r.site).unwrap();
        let port = r.port.unwrap_or_else(|| self.triage_port(g, r));
        let mut best = (i64::MIN, 3);
        let mut choices = vec![];
        if r.stage == Stage::Signal {
            for i in 0..3 {
                if i == r.scout {
                    continue;
                }
                let term = self.terms(g, r, i);
                let allowed = matches!(
                    term,
                    "ration" | "volunteer" | "favor" | "amends" | "grateful"
                );
                let eta = self.rescue_eta(g, i, site);
                let score = match term {
                    "favor" => 85,
                    "amends" | "grateful" => 50,
                    "volunteer" => 30,
                    _ => 0,
                } + i64::from(self.people[i].trust[r.scout])
                    - i64::try_from(eta - g.tick).unwrap();
                if allowed && score > best.0 {
                    best = (score, i)
                }
                choices.push(json!({"agent":i,"term":term,"enabled":allowed,"eta":eta}));
            }
        }
        let consultation = self.consultation(g, r, port);
        let escort = self.ledger.herb == 0
            || r.late
            || (g.agents[r.scout].hp < 45
                && self.ports[port].clinic
                && self.ports[port].stock[2] > 0);
        Some(
            json!({"site":g.map.sites[site].name,"port":port,"village":g.map.landmark(port as u8+1,"village").name,
  "consultation":consultation,
  "offered":choices,"suggested":if r.stage==Stage::Triage {consultation.as_ref().map_or(usize::from(escort), |c| c.plan(r).0)}else{best.1},"medicine":self.ledger.herb>0,
  "clinic":self.ports[port].clinic,"stock":self.ports[port].stock[2]}),
        )
    }
    // Phase number is part of the command so stale clicks cannot authorize treatment.
    pub fn assist(&mut self, g: &mut Game, event: u8, stage: Stage, choice: usize) -> bool {
        let Some(r) = self
            .distress()
            .filter(|r| r.event == event && r.stage == stage && r.waiting())
        else {
            return false;
        };
        let i = r.scout;
        let id = r.site;
        if stage == Stage::Signal && choice < 3 {
            let fee = match self.terms(g, r, choice) {
                "volunteer" | "favor" | "amends" | "grateful" => 0,
                "ration" => 1,
                _ => return false,
            };
            self.ledger.food -= fee;
            let r = self.rescues.as_mut().unwrap().last_mut().unwrap();
            r.helper = Some(choice);
            r.food = fee;
            r.stage = Stage::Inbound;
            head_to(g, choice, id, "携带救援物资");
        } else if stage == Stage::Triage && choice == 0 && self.ledger.herb > 0 {
            let note = self.consultation(g, r, self.triage_port(g, r));
            self.ledger.herb -= 1;
            let r = self.rescues.as_mut().unwrap().last_mut().unwrap();
            r.consultation = note;
            r.treatment = Some(0);
            r.herbs = 1;
            let hp = if r.late { 65 } else { 88 };
            self.finish_rescue(g, hp);
        } else if (stage == Stage::Signal && choice == 3) || (stage == Stage::Triage && choice == 1)
        {
            let public = stage == Stage::Signal;
            let k = self.triage_port(g, r);
            let helper = r.helper;
            let note = self.consultation(g, r, k);
            let r = self.rescues.as_mut().unwrap().last_mut().unwrap();
            r.consultation = note;
            r.port = Some(k);
            r.treatment = Some(if public { 2 } else { 1 });
            if public {
                r.bill = 9 + u32::from(self.difficulty) * 3;
                self.debt += r.bill;
            }
            r.stage = Stage::Carry;
            let site = g.map.landmark(k as u8 + 1, "village").id;
            head_to(
                g,
                i,
                site,
                if public {
                    "村民接应"
                } else {
                    "结伴撤离"
                },
            );
            if let Some(h) = helper {
                head_to(g, h, site, "结伴撤离")
            }
        } else {
            return false;
        }
        if g.speed == 0 {
            g.speed = self.speed
        }
        true
    }
    fn finish_rescue(&mut self, g: &mut Game, hp: i32) {
        let r = self.rescues.as_mut().unwrap().last_mut().unwrap();
        let i = r.scout;
        if let Some(h) = r.helper {
            if self.people[h].favor[i] > 0 {
                self.people[h].favor[i] -= 1;
                r.repaid = true;
            }
            self.people[i].trust[h] = (self.people[i].trust[h] + if r.late { 5 } else { 8 })
                .min(100)
                .max(self.people[i].trust[h]);
            self.people[h].rescues += 1;
            self.people[h].xp += 1;
            g.agents[h].bag.renown += if r.late { 2 } else { 5 };
        }
        let a = &mut g.agents[i];
        a.hp = a.hp.max(hp);
        if !r.late && r.helper.is_some() {
            a.feelings.update(crate::feelings::Cause::Help, g.tick);
        }
        r.hp_after = Some(a.hp);
        for j in [Some(i), r.helper].into_iter().flatten() {
            let a = &mut g.agents[j];
            a.cancel();
            a.decisions += 1;
            a.revision += 1;
            a.reason = if r.repaid {
                "救援完成，已还人情"
            } else {
                "救援完成"
            }
            .into();
            a.note(g.tick, a.reason.clone());
        }
        r.stage = Stage::Done;
        r.finished = Some(g.tick);
        self.due = self.due.max(g.tick + 12);
    }
    pub fn advance_rescue(&mut self, g: &mut Game) {
        let r = self.distress().unwrap();
        let t = g.tick;
        if r.waiting() {
            if self.auto && t >= r.reached.or(r.signal).unwrap() + 20 {
                let choice = self.rescue_info(g).unwrap()["suggested"].as_u64().unwrap() as usize;
                self.assist(g, r.event, r.stage, choice);
            }
            return;
        }
        if r.stage == Stage::Ward {
            if t >= r.ward_until.unwrap() {
                let hp = if r.herbs > 0 {
                    100
                } else if r.late {
                    65
                } else {
                    76
                };
                self.finish_rescue(g, hp);
            }
            return;
        }
        let i = r.scout;
        let j = if r.stage == Stage::Inbound {
            r.helper.unwrap()
        } else {
            i
        };
        let dest = g.agents[j].dest.unwrap();
        let delay = self.rescue_delay(g, dest, t);
        let carry = r.stage == Stage::Carry;
        let arrived = move_one(&g.map, &mut g.agents[j], delay, carry);
        if carry {
            if let Some(h) = r.helper {
                let target = g.agents[j].pos;
                let other = &mut g.agents[h];
                if other.pos != target {
                    other.pos = other.path.pop().unwrap();
                    other.energy = (other.energy - 1).max(0);
                    other.history.push(other.pos);
                    if other.history.len() > 90 {
                        other.history.remove(0);
                    }
                }
                if arrived {
                    other.dest = None
                }
            }
        }
        if !arrived {
            return;
        }
        let r = self.rescues.as_mut().unwrap().last_mut().unwrap();
        let phase = r.stage;
        match phase {
            Stage::Approach => {
                let shield = match r.event {
                    8 => self.fleet.as_ref().unwrap().on_time == Some([true, true]),
                    15 => self.history[14].choice == 0,
                    _ => self.charts >= 3 || self.dock,
                };
                let a = &mut g.agents[i];
                let dmg =
                    (24 + 6 * i32::from(self.difficulty) - i32::from(shield) * 10).min(a.hp - 1);
                r.injury = dmg;
                a.hp -= dmg;
                if dmg > 0 {
                    a.feelings.update(crate::feelings::Cause::Injury, t);
                }
                a.reason = "发出求援信号".into();
                a.note(t, a.reason.clone());
                r.stage = Stage::Signal;
                r.signal = Some(t);
                let window = if self.callings.is_some() {
                    [160, 103, 84]
                } else {
                    [160, 116, 84]
                };
                r.deadline = Some(t + window[self.difficulty as usize]);
            }
            Stage::Inbound => {
                r.stage = Stage::Triage;
                r.reached = Some(t);
                r.late = t > r.deadline.unwrap();
                let a = &mut g.agents[j];
                a.reason = "已会合，等待救护决定".into();
                a.note(t, a.reason.clone());
            }
            Stage::Carry => {
                let p = &mut self.ports[r.port.unwrap()];
                if r.helper.is_none() {
                    r.late = t > r.deadline.unwrap();
                }
                let care = p.clinic && p.stock[2] > 0;
                if care {
                    p.stock[2] -= 1;
                    p.spent[2] += 1;
                    p.served = p.served.saturating_add(1);
                    r.herbs = 1
                }
                let duration = if care { 12 } else { 42 } + p.patients.min(10) * 2;
                r.ward_until =
                    Some(t + u64::from(duration) / if self.difficulty == 0 { 2 } else { 1 });
                r.stage = Stage::Ward;
                g.agents[i].reason = "留院休养".into();
            }
            _ => unreachable!(),
        }
        if r.waiting() && !self.auto {
            self.speed = g.speed.max(1);
            g.speed = 0
        }
    }
}
