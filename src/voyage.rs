//! Campaign simulation. Decisions are versioned. The UI cannot grant inventory.
use crate::{
    sim::{Agent, Bag, Game},
    world::Map,
};
use serde::{Deserialize, Serialize};

// Display-only record, captured inside market settlement before port services
// consume supplies. Never used to charge the account or grant cargo.
#[derive(Serialize, Clone, Debug)]
pub struct Settlement {
    sold: [u32; 5],
    unsold: [u32; 5],
    gifts: u32,
    sale: u32,
    grant: u32,
    ration: u32,
    dues: u32,
    public: u32,
    personal: u32,
    stock_before: [u32; 5],
    stock_after: [u32; 5],
    treated: u32,
    trust: i32,
}

#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq, Eq)]
pub struct Cargo {
    pub wood: u32,
    pub ore: u32,
    pub herb: u32,
    pub food: u32,
    pub gold: u32,
}
impl Cargo {
    pub fn enough(&self, c: &Self) -> bool {
        self.wood >= c.wood
            && self.ore >= c.ore
            && self.herb >= c.herb
            && self.food >= c.food
            && self.gold >= c.gold
    }
    pub(crate) fn pay(&mut self, c: &Self) {
        self.wood -= c.wood;
        self.ore -= c.ore;
        self.herb -= c.herb;
        self.food -= c.food;
        self.gold -= c.gold;
    }
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Port {
    #[serde(default = "base_prices")]
    pub quote: [u32; 5],
    #[serde(default)]
    pub spent: [u64; 5],
    pub stock: [u32; 5],
    pub cash: u32,
    pub trust: i32,
    pub clinic: bool,
    pub route: bool,
    pub patients: u32,
    pub served: u32,
    pub tower: u32,
}
fn base_prices() -> [u32; 5] {
    [2, 3, 4, 6, 20]
}
impl Port {
    fn new() -> Self {
        Self {
            stock: [30, 16, 12, 10, 3],
            quote: base_prices(),
            spent: [0; 5],
            cash: 140,
            trust: 0,
            clinic: false,
            route: true,
            patients: 1,
            served: 0,
            tower: 0,
        }
    }
    pub fn prices(&self) -> [u32; 5] {
        self.quote
    }
    pub(crate) fn reprice(&mut self) {
        let base = [2., 3., 4., 6., 20.];
        let target = [30., 16., 12., 10., 3.];
        self.quote = std::array::from_fn(|k| {
            (base[k] * ((target[k] + 2.0) / (self.stock[k] as f64 + 2.)).clamp(0.6, 1.8))
                .round()
                .max(1.) as u32
        });
    }
    // Legacy story gains may already exceed the repeatable-task cap.
    pub fn goodwill(&mut self, change: i32) {
        self.trust = (self.trust + change).clamp(self.trust.min(-100), self.trust.max(100));
    }
    pub fn treat(&mut self, capacity: u32) -> u32 {
        let n = self.patients.min(capacity);
        self.patients -= n;
        self.served = self.served.saturating_add(n);
        n
    }
    fn daily(&mut self, i: usize, tick: u64) {
        for (k, v) in self.stock.iter_mut().enumerate() {
            let produced = if i == 0 && k == 0 {
                crate::climate::at(tick).grain
            } else if [0, 2, 3, 1, 4][i] == k {
                5
            } else {
                1
            };
            let total = *v + produced;
            *v = total.saturating_sub(if k == 4 { 1 } else { 2 }).min(60);
            self.spent[k] += u64::from(total - *v);
        }
        self.cash = (self.cash + 18).min(360);
        self.patients = (self.patients + 1).min(10);
        if self.stock[2] >= 2 {
            self.stock[2] -= 2;
            self.spent[2] += 2;
            self.treat(if self.clinic { 3 } else { 1 });
        }
        self.reprice();
    }
}
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
pub struct Bond {
    pub trust: [i16; 3],
    pub favor: [u8; 3],
    pub facts: Vec<u8>,
    pub xp: u16,
    pub armor: u8,
    pub rope: u8,
    pub lamp: u8,
    pub rescues: u32,
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Receipt {
    pub event: u8,
    pub choice: u8,
    pub tick: u64,
    pub command: String,
    pub cost: Cargo,
    pub witnesses: Vec<u32>,
}
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Fleet {
    #[serde(default)]
    pub lengths: [usize; 2],
    pub depart: u64,
    pub eta: [u64; 2],
    pub delivered: [bool; 2],
    pub cargo: Cargo,
    pub on_time: Option<[bool; 2]>,
    pub winner: usize,
    pub yielded: bool,
    pub scores: [u8; 2],
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Voyage {
    #[serde(default)]
    pub frontier: crate::frontier::Chart,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub living:Option<crate::living::Living>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    pub dives:Vec<crate::grotto::Dive>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recovery: Option<crate::recovery::Project>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storm_log: Option<crate::storm::Storm>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub word: Option<crate::crossing::Word>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minutes: Option<crate::council::Snapshot>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surplus: Option<crate::surplus::Surplus>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fair: Option<crate::fair::Fair>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mail: Vec<crate::mail::Mail>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rounds: Vec<crate::rounds::Roster>,
    #[serde(default)]
    pub pledges: Option<crate::pledges::Pledges>,
    #[serde(default)]
    pub guild: Option<crate::guild::Guild>,
    #[serde(default)]
    pub alerts: Option<Vec<crate::watch::Watch>>,
    #[serde(default)]
    pub harbors: Option<crate::harbors::Harbors>,
    #[serde(default)]
    pub callings: Option<[crate::calling::Calling; 3]>,
    #[serde(default)]
    pub rescues: Option<Vec<crate::rescue::Rescue>>,
    #[serde(default)]
    pub journal: Option<crate::field::Journal>,
    #[serde(default)]
    pub works: [crate::works::Works; 5],
    #[serde(default)]
    pub letters: [crate::bonds::Letter; 6],
    #[serde(default)]
    pub contracts: crate::contracts::Contracts,
    #[serde(default)]
    pub encounters: Vec<crate::challenge::Encounter>,
    #[serde(default)]
    pub legacy: Option<crate::challenge::Legacy>,
    pub id: String,
    pub event: u8,
    pub revision: u32,
    pub opened: u64,
    pub due: u64,
    pub waiting: bool,
    pub auto: bool,
    pub difficulty: u8,
    pub speed: u32,
    pub ledger: Cargo,
    pub ports: [Port; 5],
    pub people: [Bond; 3],
    pub history: Vec<Receipt>,
    pub debt: u32,
    pub aid: u8,
    pub charts: u8,
    pub boats: u8,
    pub warehouse: bool,
    pub garden: bool,
    pub dock: bool,
    pub safe_woods: bool,
    pub treaty: bool,
    pub saved_crew: bool,
    pub mentor: bool,
    pub relic_intact: bool,
    pub fleet: Option<Fleet>,
    pub ending: Option<u8>,
    pub heir: Option<usize>,
    pub repairs: u32,
    pub supplies: u32,
    pub ship_ready: u64,
    pub greeted: bool,
    pub jobs: u32,
}
impl Voyage {
    pub fn new(id: String, auto: bool, difficulty: u8) -> Self {
        Self {
            frontier:Default::default(),
            living:None,
            dives:vec![],
            minutes: None,
            storm_log: None,
            recovery: None,
            word: None,
            mail: Vec::new(),
            surplus: None,
            fair: None,
            rounds: Vec::new(),
            harbors: None,
            alerts: None,
            guild: None,
            pledges: None,
            callings: None,
            rescues: None,
            journal: None,
            works: Default::default(),
            letters: Default::default(),
            contracts: Default::default(),
            encounters: vec![],
            legacy: None,
            id,
            event: 1,
            revision: 0,
            opened: 0,
            due: 0,
            waiting: true,
            auto,
            difficulty,
            speed: 1,
            ledger: Cargo {
                food: 8,
                wood: 6,
                ore: 2,
                herb: 2,
                gold: 15,
            },
            ports: std::array::from_fn(|_| Port::new()),
            people: Default::default(),
            history: vec![],
            debt: 0,
            aid: 0,
            charts: 0,
            boats: 0,
            warehouse: false,
            garden: false,
            dock: false,
            safe_woods: false,
            treaty: false,
            saved_crew: false,
            mentor: false,
            relic_intact: false,
            fleet: None,
            ending: None,
            heir: None,
            repairs: 0,
            supplies: 0,
            ship_ready: 0,
            greeted: false,
            jobs: 0,
        }
    }
    pub fn valid(&self, g: &Game) -> bool {
        self.outer_valid(g) && self.history.len() <= 24 && self.dives_valid(g)
            && self.living.as_ref().map_or(true,|l|l.valid(self,g))
            && self.word.as_ref().map_or(true, |w| w.valid(self, g))
            && self.recovery.as_ref().map_or(true, |r| r.valid(self, g))
            && self.storm_log.as_ref().map_or(true, |s| s.valid(self, g))
            && self.minutes.as_ref().map_or(true, |m| m.valid(self))
            && self.surplus.as_ref().map_or(true, |s| s.valid(self, g))
            && self.fair.as_ref().map_or(true, |f| f.valid(self, g))
            && self.alerts_valid(g)
            && self
                .pledges
                .as_ref()
                .map_or(true, |p| p.valid(self, g.tick))
            && self.guild.as_ref().map_or(true, |h| h.valid(self, g.tick))
            && self.harbors.as_ref().map_or(true, |h| h.valid(self, g))
            && self
                .callings
                .as_ref()
                .map_or(true, |list| list.iter().all(|c| c.valid(self, g)))
            && self.rescue_valid(g)
            && self.field_valid(g)
            && self.works.iter().all(|w| w.valid(g.tick))
            && self.letters.iter().enumerate().all(|(i, l)| {
                l.choice.map_or(true, |c| {
                    c < 2
                        && l.tick <= g.tick
                        && l.source == crate::bonds::THREADS[i].0
                        && l.recipient == crate::bonds::THREADS[i].3
                        && l.source < self.event
                })
            })
            && self.contracts.valid(g.tick)
            && (self.pledges.is_some()
                || self
                    .contracts
                    .current
                    .iter()
                    .chain(&self.contracts.past)
                    .all(|d| d.deposit == 0))
            && self.contracts.current.as_ref().map_or(true, |d| {
                !self.at_sea(d.agent)
                    && g.agents[d.agent].dest.is_some_and(|p| {
                        g.map.sites[p].island as usize == d.island + 1
                            && g.map.sites[p].kind == "village"
                    })
            })
            && self.encounters.len() <= 2
            && self
                .encounters
                .windows(2)
                .all(|pair| pair[0].event < pair[1].event)
            && (!self.tactical_active() || (self.waiting && !self.auto))
            && self.heir.is_some() == (self.event > 22)
            && self.history.iter().enumerate().all(|(i, r)| {
                r.witnesses.iter().all(|w| {
                    (1..=3).contains(w)
                        && self.people[*w as usize - 1].facts.contains(&(i as u8 + 1))
                })
            })
            && self.encounters.iter().all(|c| {
                matches!(c.event, 17 | 23)
                    && c.event <= self.event
                    && c.plays.len() <= 4
                    && (c.plays.len() < 4 || c.cleared || c.retreat)
                    && c.pattern.iter().all(|n| *n < 3)
                    && (c.tactics.is_none()
                        || (g.schema >= 11
                            && (c.event == self.event || c.cleared || c.retreat)
                            && c.tactical_valid(g.map.seed, self.difficulty)))
            })
            && self.legacy.as_ref().map_or(true, |l| {
                l.season < 1000000
                    && l.witness < 3
                    && l.ending < 3
                    && l.patron.map_or(true, |i| i < 5 && self.guild.is_some())
                    && l.fair
                        .map_or(true, |i| i < 5 && g.schema >= 14 && self.guild.is_some())
                    && l.clinic
                        .map_or(true, |i| i < 5 && g.schema >= 12 && self.journal.is_some())
                    && (1..=23).contains(&l.memory)
                    && l.repairs.iter().all(|i| *i < 5)
            })
            && self.revision as usize == self.history.len()
            && self.history.iter().enumerate().all(|(i, r)| {
                r.event as usize == i + 1
                    && r.choice
                        < match i {
                            6 => 4,
                            23 => 3,
                            _ => 2,
                        }
                    && r.tick <= g.tick
                    && r.witnesses.iter().all(|id| (1..=3).contains(id))
            })
            && self.people.iter().all(|b| {
                b.xp < 60000
                    && b.armor < 100
                    && b.lamp < 100
                    && b.rope < 100
                    && b.favor.iter().all(|n| *n < 100)
                    && b.facts.iter().all(|e| *e > 0 && *e < self.event)
                    && b.trust.iter().all(|n| (-1000..=1000).contains(n))
            })
            && [
                self.ledger.wood,
                self.ledger.ore,
                self.ledger.food,
                self.ledger.herb,
                self.ledger.gold,
                self.debt,
                self.jobs,
                self.supplies,
            ]
            .iter()
            .all(|n| *n < 100_000_000)
            && (1..=25).contains(&self.event)
            && self.difficulty <= 2
            && self.opened <= g.tick
            && self.history.len() + 1 == self.event as usize
            && self.rounds_valid(g)
            && self.mail_valid(g)
            && [1, 3, 8].contains(&self.speed)
            && self.id.len() <= 96
            && !self.id.is_empty()
            && (self.event <= 7) == self.fleet.is_none()
            && self.fleet.as_ref().map_or(true, |f| {
                f.winner <= 1
                    && f.depart <= g.tick
                    && f.eta.iter().all(|t| *t > f.depart && *t - f.depart <= 115)
            })
            && self.ending.is_some() == (self.event == 25)
            && self.ending.map_or(true, |c| c <= 2 && !self.waiting)
            && self.heir.map_or(true, |n| n < 3)
            && self.ports.iter().all(|p| {
                p.stock.iter().all(|n| *n < 1_000_000)
                    && p.cash < 1_000_000
                    && p.quote.iter().all(|n| (1..=36).contains(n))
                    && p.spent.iter().all(|n| *n < u64::MAX / 2)
                    && p.patients < 1000
                    && p.trust.abs_diff(0) < 1_000_000
            })
    }
    pub fn recall(&self, i: usize) -> String {
        let person = &self.people[i];
        let mut facts = format!(
            "\n亲历事件编号 {:?}。对同伴的信任 {:?}。所欠人情 {:?}。",
            person.facts, person.trust, person.favor
        );
        facts.push_str(&self.life_memory(i));
        facts.push_str(&self.word_recall(i));
        facts.push_str(&self.storm_memory(i));
        facts.push_str(&self.recovery_memory(i));
        facts.push_str(&self.cave_memory(i));
        facts.push_str(&self.report_recall(i));
        facts.push_str(&self.message_recall(i));
        if let Some(f) = &self.fleet {
            if f.yielded
                && person.facts.contains(&7)
                && self.history[6].witnesses.contains(&(i as u32 + 1))
            {
                let beneficiary = f.winner + 1;
                let other = 3 - beneficiary;
                facts.push_str(&format!(
                    "E07：旅人{}主动让船给旅人{}。",
                    other + 1,
                    beneficiary + 1
                ));
                if beneficiary == i && person.favor[other] > 0 {
                    facts.push_str("优先支援让船的同伴。");
                }
            }
        }
        for (id, l) in self.letters.iter().enumerate() {
            if l.recipient == i && l.choice == Some(0) {
                facts.push_str(&format!("私信 E{:02}，已履约 {}。", l.source, l.fulfilled));
                if let Some(p) = &self.pledges {
                    let r = &p.entries[id];
                    facts.push_str(&format!(
                        "约定状态 {}，提前说明 {}，曾失约 {}，兑现回访 {}。",
                        r.status(),
                        r.notice.is_some(),
                        r.missed.is_some(),
                        r.benefit.is_some()
                    ));
                }
            }
        }
        if let Some(book) = &self.journal {
            for m in book.missions.iter().filter(|m| m.agent == Some(i)) {
                if let Some(answer) = m.answer {
                    if m.rubbing.as_ref().is_some_and(|r| r.solved) {
                        facts.push_str(&format!("修复了调查 S{:02} 的拓印。", m.id + 1));
                    }
                    facts.push_str(&format!(
                        "调查 S{:02}，绕行 {}，选择 {}。",
                        m.id + 1,
                        m.detour,
                        answer
                    ));
                }
            }
        }
        if let Some(list) = &self.rescues {
            for r in list
                .iter()
                .filter(|r| r.involved(i) && r.finished.is_some())
            {
                facts.push_str(&format!(
                    " E{:02}后救援，伤员{}，救援者{}，迟到{}，已还人情{}。",
                    r.event,
                    r.scout + 1,
                    r.helper.map_or(0, |h| h + 1),
                    r.late,
                    r.repaid
                ));
                if let Some(c) = &r.consultation {
                    facts.push_str(&format!(
                        "会诊时第{}岛候诊{}人，有诊所{}，港口药草{}，队伍药草{}，伤员生命{}，建议{}，最终{}。",
                        c.port+1,c.queue,c.clinic,c.stock,c.party,c.hp,
                        if c.plan(r).0==0 {"包扎"} else {"护送"},
                        if r.treatment==Some(0) {"包扎"} else {"护送"}
                    ));
                }
            }
        }
        if let Some(list) = &self.callings {
            facts.push_str(&list[i].recall());
        }
        if let Some(list) = &self.alerts {
            for r in list.iter().filter(|r| r.advisor == Some(i)) {
                facts.push_str(&format!(
                    " 为第{}岛值守队指路，保住设施{}，救出居民{}。",
                    r.id + 1,
                    r.secured & 1 != 0,
                    r.secured & 4 != 0
                ));
            }
        }
        for r in self
            .rounds
            .iter()
            .flat_map(|row| &row.visits)
            .filter(|r| r.agent == i)
        {
            facts.push_str(&format!(
                " E{:02}协调第{}岛的巡诊，照护{}人，搭棚{}。",
                r.event,
                r.port + 1,
                r.served,
                r.opened
            ));
        }
        facts.push_str(&self.mail_recall(i));
        if let Some(f) = &self.fair {
            facts.push_str(&f.recall(i));
        }
        facts
    }
    pub fn blocked(&self) -> bool {
        if self.diving(){return true;}
        if let Some(m) = self.mail_run() {
            return !self.auto && m.signal();
        }
        (self.waiting || self.field_wait() || self.rescue_wait() || self.watch().is_some())
            && !self.auto
    }
    fn sailing(&self) -> bool {
        self.event == 8 && !self.waiting && self.fleet.is_some()
    }
    pub fn at_sea(&self, i: usize) -> bool {
        i > 0 && (self.sailing() || self.event == 7)
    }
    pub fn weather(&self) -> Option<bool> {
        if self.sailing() {
            Some(self.fleet.as_ref().unwrap().on_time.is_some())
        } else if self.event == 7 {
            Some(false)
        } else {
            None
        }
    }
    pub fn choice(&self, n: u8) -> Option<u8> {
        self.history.get(n as usize - 1).map(|r| r.choice)
    }
    pub fn cost(&self, event: u8, choice: u8) -> Cargo {
        let mut c = Cargo::default();
        match (event, choice) {
            (3, 0) => {
                c.wood = 4;
                c.ore = 1
            }
            (3, 1) => {
                c.wood = 4;
            }
            (5, 0) => c.food = 2,
            (6, 0) => c.gold = self.debt,
            (7, _) => {
                c.wood = 2;
                c.ore = 1;
                c.herb = 2
            }
            (10, 1) => {
                c.wood = 3;
                c.herb = 2
            }
            (11, 0) => c.wood = 2,
            (15, 0) => c.gold = self.debt,
            (17, 0) => c.food = 3,
            (18, 0) => {
                c.wood = 8;
                c.ore = 4
            }
            (18, 1) => {
                c.wood = 4;
                c.ore = 3
            }
            (21, 0) => c.gold = self.debt,
            _ => {}
        }
        if event == 18 && self.pledge_ready(3) {
            c.wood = c.wood.saturating_sub(2);
        }
        if event == 15 && choice == 0 && self.pledge_ready(4) {
            c.gold = c.gold.saturating_sub(5);
        }
        c
    }
    pub fn allowed(&self, c: u8, g: &Game) -> bool {
        if self.mail_run().is_some()
            || !self.waiting
            || self.challenging()
            || self.event > 24
            || c >= if self.event == 7 {
                4
            } else if self.event == 24 {
                3
            } else {
                2
            }
        {
            return false;
        }
        if !self.ledger.enough(&self.cost(self.event, c)) {
            return false;
        }
        match (self.event, c) {
            (7, 3) => self.boats > 0 && self.ship_ready <= g.tick,
            (17, 1) => {
                !g.agents[0].bans_hunting() && !self.encounters.last().is_some_and(|c| c.retreat)
            }
            (24, 0) => {
                self.ports.iter().filter(|p| p.route).count() >= 3
                    && self.ports.iter().any(|p| p.clinic)
            }
            (24, 1) => self.treaty && self.helped_ports() >= 3,
            _ => true,
        }
    }
    pub fn options(&self, g: &Game) -> Vec<serde_json::Value> {
        let n = if self.event == 7 {
            4
        } else if self.event == 24 {
            3
        } else if self.event == 25 {
            0
        } else {
            2
        };
        (0..n)
            .map(|c| {
                let mut option = serde_json::json!({"enabled":self.allowed(c,g),"cost":self.cost(self.event,c)});
                if self.event == 7 && self.waiting {
                    let f = self.boat_plan(c,g.tick);
                    let deadline = self.opened + 90;
                    option["crossing"] = serde_json::json!({"eta":f.eta,"scores":f.scores,"winner":f.winner,
                        "deadline":deadline,"on_time":f.eta.map(|t|t<=deadline),"yielded":f.yielded});
                }
                option
            })
            .collect()
    }
    fn remember(&mut self, event: u8, ids: &[usize]) {
        for &id in ids {
            let p = &mut self.people[id];
            if !p.facts.contains(&event) {
                p.facts.push(event);
                p.xp += 1;
            }
        }
    }
    pub fn resolve(&mut self, g: &mut Game, revision: u32, c: u8, command: String) -> bool {
        if command.is_empty()
            || command.len() > 96
            || !command
                .bytes()
                .all(|v| v.is_ascii_alphanumeric() || v == b'-')
        {
            return false;
        }
        if let Some(r) = self.history.iter().find(|r| r.command == command) {
            return r.choice == c && u32::from(r.event) - 1 == revision;
        }
        if command.starts_with("auto-") && (!self.auto || command != format!("auto-{}", self.event))
        {
            return false;
        }
        if revision != self.revision || !self.allowed(c, g) {
            return false;
        }
        let e = self.event;
        let t = g.tick;
        if e == 7 {
            self.storm_log = self.storm_preview(g);
        }
        if e == 24 {
            self.minutes = self.council_snapshot(g);
        }
        let cost = self.cost(e, c);
        self.ledger.pay(&cost);
        let witnesses = match e {
            2 | 10 => vec![1],
            3 | 11 | 18 => vec![2],
            4 | 14 | 20 => vec![0],
            7 | 12 => vec![1, 2],
            _ => vec![0, 1, 2],
        };
        self.remember(e, &witnesses);
        self.history.push(Receipt {
            event: e,
            choice: c,
            tick: t,
            command,
            cost: cost.clone(),
            witnesses: witnesses.iter().map(|i| *i as u32 + 1).collect(),
        });
        match (e, c) {
            (1, 0) => {
                self.debt += 6;
                self.ledger.food += 4
            }
            (1, 1) => {
                self.ledger.gold += 5;
                self.ports[0].trust += 4
            }
            (2, 0) => self.people[1].trust[0] += 4,
            (2, 1) => self.people[0].trust[1] += 4,
            (3, 0) => {
                self.boats = 1;
                self.ship_ready = t + 60
            }
            (3, 1) => self.warehouse = true,
            (4, 0) => self.charts += 1,
            (4, 1) => {
                self.ports[0].trust += 8;
                self.ledger.gold += 6
            }
            (5, 0) => self.safe_woods = true,
            (5, 1) => self.debt += 5,
            (6, 0) => {
                self.debt = 0;
                self.ports[0].trust += 8
            }
            (6, 1) => {
                self.ledger.ore += 2;
                self.debt += 6
            }
            (7, _) => self.depart(g, c, cost),
            (8, 0) => {
                self.saved_crew = true;
                self.aid += 1;
                self.ports[3].trust += 6
            }
            (8, 1) => {
                self.ports[0].patients = 0;
                self.ports[0].clinic = true;
                self.aid += 1
            }
            (9, 0) => {
                if !self.ports[0].route {
                    self.debt += 8;
                }
                self.ledger.wood += 4;
                self.ledger.ore += 2;
            }
            (9, 1) => {
                self.ledger.gold += if self.ports[0].route { 10 } else { 3 };
                self.ports[0].route = true
            }
            (10, 0) => {
                self.ports[1].clinic = true;
                self.ports[1].treat(u32::MAX);
                self.aid += 1
            }
            (10, 1) => self.garden = true,
            (11, 0) => {
                self.boats = 1;
                self.repairs += 1;
                self.ports[3].route = true
            }
            (11, 1) => {
                self.boats = 0;
                self.warehouse = true;
                self.ledger.wood += 4
            }
            (12, 0) => {
                let debtor = self.fleet.as_ref().unwrap().winner + 1;
                let other = 3 - debtor;
                let bond = &mut self.people[debtor];
                if bond.favor[other] > 0 {
                    bond.favor[other] -= 1;
                    self.ledger.ore += 2;
                }
                self.people[other].trust[debtor] += 8;
                self.aid += 1;
            }
            (12, 1) => {
                self.people[1].trust[2] -= 2;
                self.people[2].trust[1] -= 2;
                self.ledger.gold += 8
            }
            (13, 0) => {
                self.ledger.wood += if self.safe_woods { 8 } else { 5 };
                self.safe_woods = false
            }
            (13, 1) => {
                self.safe_woods = true;
                self.ports[3].trust += 8
            }
            (14, 0) => {
                self.charts += 2;
                self.ports[4].route = true;
                self.ports[4].trust += 8
            }
            (14, 1) => {
                self.charts += 1;
                self.people[0].lamp += 2
            }
            (15, 0) => {
                self.debt = 0;
                self.ledger.ore += 6;
                self.ports[2].trust += 8
            }
            (15, 1) => {
                self.ledger.ore += 3;
                self.people[2].armor = self.people[2].armor.saturating_sub(1)
            }
            (16, 0) => {
                self.aid += 1;
                self.ports[3].trust += if self.saved_crew { 12 } else { 5 }
            }
            (16, 1) => {
                self.mentor = true;
                self.people[0].xp += 2
            }
            (17, 0) => {
                self.safe_woods = true;
                self.aid += 1
            }
            (17, 1) => {
                let a = &mut g.agents[0];
                a.hp = (a.hp - if self.safe_woods { 10 } else { 26 }).max(1);
                self.ledger.gold += 18;
                self.safe_woods = true;
            }
            (18, 0) => {
                self.dock = true;
                self.boats += 1;
                self.repairs += 1
            }
            (18, 1) => {
                for p in &mut self.ports {
                    p.route = true;
                    p.tower += 1;
                }
                self.repairs += 1
            }
            (19, 0) => {
                self.aid += 1;
                for p in &mut self.ports {
                    p.trust += 5;
                    p.treat(1);
                }
            }
            (19, 1) => {
                let p = self.ports.iter_mut().max_by_key(|p| p.patients).unwrap();
                p.clinic = true;
                p.treat(u32::MAX);
                self.ledger.herb += 2;
            }
            (20, 0) => {
                self.charts += 2;
                self.people[0].xp += 1
            }
            (20, 1) => {
                self.ledger.gold += self.charts as u32 * 4;
                self.ports[4].route = self.charts >= 2
            }
            (21, 0) => {
                self.treaty = true;
                self.debt = 0
            }
            (21, 1) => {
                self.boats += 1;
                self.ports[0].route = true;
                self.ledger.gold += 12
            }
            (22, 0) => {
                self.heir = Some(0);
                self.people[0].xp += if self.mentor { 3 } else { 1 }
            }
            (22, 1) => {
                self.heir = Some(2);
                self.people[2].rope += 1
            }
            (23, 0) => {
                self.relic_intact = true;
                self.ports[4].route = true;
                if (self.charts >= 3 || self.dock)
                    && !self.encounters.last().is_some_and(|c| c.retreat)
                {
                    self.aid += 1;
                } else {
                    self.debt += 5;
                }
            }
            (23, 1) => {
                self.saved_crew = true;
                self.ports[4].route = false;
                self.aid += 1;
                self.ledger.wood += 3
            }
            (24, _) => {
                self.ending = Some(c);
                g.speed = 0;
            }
            _ => unreachable!(),
        }
        self.pledge_callbacks(e, t);
        self.mail_reply(e, t);
        self.event += 1;
        self.revision += 1;
        self.waiting = false;
        self.due = t + if e == 7 {
            150
        } else {
            [
                0, 95, 120, 160, 100, 100, 140, 0, 110, 110, 120, 130, 115, 150, 105, 105, 120,
                150, 130, 110, 140, 110, 120, 140, 0,
            ][e as usize]
        };
        if e == 6 {
            self.recall_delivery(g, self.contracts.serial);
            for a in g.agents.iter_mut().skip(1) {
                a.cancel();
                a.dest = g
                    .map
                    .sites
                    .iter()
                    .position(|s| s.island == 1 && s.kind == "village");
                a.path = g.map.path(a.pos, g.map.landmark(1, "village").pos);
                a.reason = "返回苇风镇装货".into();
            }
        }
        if e != 24 && g.speed == 0 {
            g.speed = self.speed;
        }
        self.begin_field(g, e);
        self.start_rescue(g, e);
        self.begin_watch(g, e);
        true
    }
    pub(crate) fn arrivals(depart: u64, choice: u8, winner: usize) -> [u64; 2] {
        let mut eta = [depart + if choice == 3 { 65 } else { 115 }; 2];
        eta[winner] = depart + 40;
        eta
    }
    pub(crate) fn boat_plan(&self, c: u8, depart: u64) -> Fleet {
        let scores = [
            3 + if self.choice(2) == Some(0) { 3 } else { 0 },
            3 + if self.choice(6) == Some(1) { 3 } else { 0 },
        ];
        let winner = match c {
            1 => 1,
            2 if scores[1] > scores[0] => 1,
            2 if scores[1] == scores[0] && self.people[1].favor[2] > 0 => 1,
            _ => 0,
        };
        let yielded = c == 2 && self.people[2 - winner].favor[winner + 1] == 0;
        let eta = Self::arrivals(depart, c, winner);
        Fleet {
            depart,
            eta,
            winner,
            yielded,
            scores,
            ..Default::default()
        }
    }
    fn depart(&mut self, g: &mut Game, c: u8, cargo: Cargo) {
        self.seal_word();
        let mut fleet = self.boat_plan(c, g.tick);
        if c == 2 {
            let a = fleet.winner + 1;
            let b = 3 - a;
            if fleet.yielded {
                self.people[a].trust[b] += 6;
                self.people[a].favor[b] += 1;
            } else {
                self.people[b].favor[a] -= 1;
            }
        }
        if c == 3 {
            self.boats -= 1;
        }
        fleet.cargo = cargo;
        self.fleet = Some(fleet);
        for i in 0..2 {
            let a = &mut g.agents[i + 1];
            a.cancel();
            let target = if i == 0 {
                g.map.landmark(2, "village")
            } else {
                g.map.landmark(1, "tower")
            };
            a.path = g.map.path(a.pos, target.pos);
            self.fleet.as_mut().unwrap().lengths[i] = a.path.len();
            a.dest = g.map.sites.iter().position(|s| s.id == target.id);
            a.reason = if i == 0 {
                "护送药箱"
            } else {
                "运送灯芯"
            }
            .into();
        }
    }
    fn sail(&mut self, g: &mut Game) {
        let f = self.fleet.as_mut().unwrap();
        for i in 0..2 {
            if f.delivered[i] {
                continue;
            }
            let a = &mut g.agents[i + 1];
            let left = f.eta[i].saturating_sub(g.tick);
            let duration = f.eta[i] - f.depart;
            let total = f.lengths[i].max(a.path.len()).min(crate::world::N);
            let target = (total as u64 * left).div_ceil(duration) as usize;
            let moves = a.path.len().saturating_sub(target);
            for _ in 0..moves {
                if let Some(p) = a.path.pop() {
                    a.pos = p;
                    a.history.push(p);
                    if a.history.len() > 90 {
                        a.history.remove(0);
                    }
                }
            }
            if f.eta[i] <= g.tick {
                f.delivered[i] = true;
                a.dest = None;
                let site = if i == 0 {
                    g.map.landmark(2, "village")
                } else {
                    g.map.landmark(1, "tower")
                };
                let id = site.id;
                let site = g.map.sites.iter_mut().find(|s| s.id == id).unwrap();
                if i == 0 {
                    site.level += f.cargo.herb;
                    f.cargo.herb = 0;
                    a.reason = "药箱送抵诊所".into();
                } else {
                    site.level += 1;
                    site.ready = g.tick + 620;
                    f.cargo.wood = 0;
                    f.cargo.ore = 0;
                    a.reason = "灯芯送抵归帆灯塔".into();
                }
                a.bag.renown += 8;
                a.note(g.tick, a.reason.clone());
                a.decisions += 1;
            }
        }
        if g.tick >= self.opened + 90 && f.on_time.is_none() {
            f.on_time = Some(f.delivered);
            if let Some(w) = &self.word {
                let trust = &mut self.people[w.courier].trust[0];
                let change = if f.delivered[w.courier - 1] { 6 } else { -6 };
                *trust = (*trust + change).clamp(-1000, 1000);
                let cause = if change > 0 {
                    crate::feelings::Cause::Promise
                } else {
                    crate::feelings::Cause::Breach
                };
                g.agents[w.courier].feelings.update(cause, g.tick);
            }
            self.ports[0].route = f.delivered[1];
            self.ports[1].clinic = f.delivered[0]
                || self.legacy.as_ref().is_some_and(|l| l.clinic == Some(1))
                || self
                    .rounds
                    .iter()
                    .flat_map(|row| &row.visits)
                    .any(|r| r.port == 1 && r.opened);
            if f.delivered[0] {
                self.ports[1].treat(u32::MAX);
                self.aid += 1;
            } else {
                self.ports[1].patients += 3;
            }
            if f.delivered[1] {
                self.aid += 1;
            }
            let delivered = f.delivered;
            self.settle_shore(delivered);
        }
    }
    pub fn recommendation(&self, g: &Game) -> u8 {
        if self.event == 24 {
            if let Some(council) = self.council(g) {
                return council.pick;
            }
        }
        if self.event == 7 {
            return self.crossing_pick(g);
        }
        let lead = g.agents[0].mind.nature.as_str();
        let cautious = lead == "谨慎";
        let kind = lead == "仁慈";
        let curious = lead == "好奇";
        let trader = lead == "精明";
        let choice = if self.journal.is_none() {
            0
        } else {
            match self.event {
                1 => u8::from(trader || cautious),
                2 => u8::from(g.agents[1].mind.nature != "仁慈" && !kind),
                3 => u8::from(trader || self.ledger.ore == 0),
                4 => u8::from(!curious && self.debt > 0),
                5 => u8::from(self.ledger.food < 4),
                6 => u8::from(self.ledger.ore == 0),
                8 => u8::from(cautious || self.ports[0].patients >= 3),
                9 => u8::from(trader || !self.ports[0].route),
                10 => u8::from(self.ports[1].clinic && !self.garden),
                11 => u8::from(self.boats > 0 && self.ledger.wood < 5),
                12 => u8::from(trader && !self.fleet.as_ref().is_some_and(|f| f.yielded)),
                13 => u8::from(kind || cautious || g.agents[0].bans()[1]),
                14 => u8::from(curious && self.charts >= 2),
                15 => u8::from(self.debt > self.ledger.gold / 2),
                16 => u8::from(curious || !self.saved_crew),
                17 => u8::from(lead == "勇敢" && g.agents[0].hp > 60),
                18 => u8::from(self.boats > 0 || self.ports.iter().any(|p| !p.route)),
                19 => u8::from(
                    self.ports.iter().any(|p| p.patients >= 4)
                        || self.rescues.is_some()
                            && self.ledger.herb == 0
                            && (kind || cautious || self.debt > 0),
                ),
                20 => u8::from(trader && self.charts >= 3),
                21 => u8::from(trader && self.debt > 0),
                22 => u8::from(!self.mentor && self.people[2].xp > self.people[0].xp),
                23 => u8::from(kind || self.charts < 3 && !self.dock),
                _ => 0,
            }
        };
        if self.allowed(choice, g) {
            choice
        } else {
            (0..=2).find(|&c| self.allowed(c, g)).unwrap_or(choice)
        }
    }
    pub fn advance(&mut self, g: &mut Game) {
        let t = g.tick;
        self.open_recovery(t);
        let before = (self.ledger.food, self.ledger.herb);
        let dawn = if t % 360 == 0 && self.harbors.is_some() {
            Some(std::array::from_fn::<_, 5, _>(|k| {
                (self.ports[k].stock[2], self.ports[k].spent[2])
            }))
        } else {
            None
        };
        self.harbor_step(g);
        self.industry(g);
        self.agent_letters(g);
        if self.auto && self.event < 25 && self.callings.is_some() {
            self.pursue(g);
        }
        if t % 360 == 0 {
            let risks = [self.risk(1, t), self.risk(2, t), self.risk(3, t)];
            for (i, (k, good)) in [(1, 2), (2, 3), (3, 1)].into_iter().enumerate() {
                if risks[i] {
                    let port = &mut self.ports[k];
                    let loss = port.stock[good].min(3);
                    port.stock[good] -= loss;
                    port.spent[good] += u64::from(loss);
                }
            }
            for (i, p) in self.ports.iter_mut().enumerate() {
                p.daily(i, t);
            }
            if self.garden {
                self.ports[1].stock[2] += 2;
                self.ledger.herb += 2;
            }
            if self.warehouse {
                self.ledger.food += 2;
            }
            self.fund_services(g, before.0, before.1);
            self.settle_guild(g);
            if let (Some(h), Some(start)) = (&mut self.harbors, dawn) {
                let opening = start.map(|x| x.0);
                let closing = std::array::from_fn(|k| self.ports[k].stock[2]);
                let used = std::array::from_fn(|k| (self.ports[k].spent[2] - start[k].1) as u32);
                let produced = std::array::from_fn(|k| closing[k] + used[k] - opening[k]);
                h.herbs_at_dawn = Some(crate::pharmacy::Dawn {
                    tick: t,
                    opening,
                    closing,
                    used,
                    produced,
                });
            }
        }
        if t % 180 == 0 {
            self.recovery_shift(g);
        }
        self.herb_step(g);
        self.economy_step(g);
        if self.mail_run().is_some() {
            self.advance_mail(g);
            return;
        }
        if self.event == 25 {
            return;
        }
        if self.watch().is_some() {
            self.auto_watch(g);
            return;
        }
        if self.distress().is_some() {
            self.advance_rescue(g);
            return;
        }
        if self.field().is_some() {
            self.progress_field(g);
            return;
        }
        if self.waiting {
            if self.auto && t >= self.opened + 20 {
                self.autopilot_challenge(g);
                let c = self.recommendation(g);
                if !self.allowed(c, g) {
                    self.borrow(c);
                }
                self.resolve(g, self.revision, c, format!("auto-{}", self.event));
            }
            return;
        }
        if self.sailing() {
            self.sail(g);
        }
        if self.event == 7 {
            for a in g.agents.iter_mut().skip(1) {
                if let Some(p) = a.path.pop() {
                    a.pos = p;
                }
            }
            if g.agents.iter().skip(1).any(|a| !a.path.is_empty()) {
                return;
            }
        }
        if t >= self.due {
            if matches!(self.event, 6 | 17 | 23) {
                self.recall_delivery(g, self.contracts.serial);
            }
            self.waiting = true;
            self.begin_encounter(g);
            self.opened = t;
            if !self.auto {
                self.speed = g.speed.max(1);
                g.speed = 0;
            }
        }
    }
    pub fn market_penalty(&self, a: &Agent, island: u8) -> usize {
        if a.mind.aim == "助人" && a.bag.herb > 0 {
            return 0;
        }
        let p = &self.ports[island as usize - 1];
        let b = &a.bag;
        let prices = p.prices();
        let mut cash = p.cash;
        let mut missing = 0;
        let mut volume = 0;
        for (k, n) in [b.food.saturating_sub(2), b.wood, b.herb, b.ore, b.relic]
            .into_iter()
            .enumerate()
        {
            let price = (prices[k] * 4 / 5).max(1);
            let can_sell = n.min(cash / price).min(80_u32.saturating_sub(p.stock[k]));
            cash -= can_sell * price;
            missing += n - can_sell;
            volume += n;
        }
        if volume == 0 {
            return 0;
        }
        let profit = if a.mind.nature == "精明" {
            (40 - (p.cash - cash).min(40)) * 2
        } else {
            0
        };
        (missing.min(50) * 140 + profit) as usize
    }
    pub fn after_action(
        &mut self,
        i: usize,
        a: &mut Agent,
        map: &Map,
        t: u64,
        before: (u64, Bag, i32),
    ) -> Option<Settlement> {
        if before.0 == a.decisions {
            return None;
        }
        let mut receipt = None;
        let shared_before = self.ledger.gold;
        let s = map.sites.iter().find(|s| s.pos == a.pos).unwrap();
        if s.kind == "village" {
            self.check_message(i, usize::from(s.island - 1), t);
        }
        let p = &mut self.ports[(s.island - 1) as usize];
        let gear = &mut self.people[i];
        self.jobs += 1;
        if s.kind == "fish" {
            // The catch is inventory. Only ports with a food shortage pay a landing bonus.
            let bonus = u32::from(p.stock[0] < 20 && p.cash > 0);
            p.cash -= bonus;
            a.bag.gold = before.1.gold + bonus;
            let catch = a.bag.food - before.1.food;
            a.reason = format!("捕到 {catch} 条鱼，获得 {bonus} 金");
            a.log[0].text = format!("{} · {}", s.name, a.reason);
        }
        if s.kind == "wolf" {
            let bounty = (4 + p.patients.min(3) + u32::from(!p.route) * 2).min(p.cash);
            p.cash -= bounty;
            a.bag.gold = before.1.gold + bounty;
            a.reason = format!("赶走荒原狼，赏金 +{bounty}");
        }
        if a.hp < before.2 {
            let dmg = before.2 - a.hp;
            if self.frontier.gear[i]==Some(0) {a.hp=(a.hp+2).min(before.2);}
            if gear.armor > 0 {
                a.hp = (a.hp + 5).min(before.2);
                gear.armor -= 1;
            }
            if self.difficulty == 0 {
                a.hp = (a.hp + dmg / 4).min(before.2);
            }
            if self.difficulty == 2 {
                a.hp = (a.hp - 3).max(1);
            }
            if a.hp < 30 && gear.rope > 0 {
                a.hp += 25;
                gear.rope -= 1;
                gear.rescues += 1;
            }
            if s.kind == "wolf" {
                a.reason.push_str(&format!("，生命 {:+}", a.hp - before.2));
                a.log[0].text = format!("{} · {}", s.name, a.reason);
            }
        }
        if s.kind == "village" {
            let stock_before = p.stock;
            let trust = p.trust;
            let patients = p.patients;
            let b = &before.1;
            let gifts = (a.bag.renown - b.renown) / 3;
            let goods = [
                b.food.saturating_sub(2),
                b.wood,
                b.herb.saturating_sub(gifts),
                b.ore,
                b.relic,
            ];
            let prices = p.prices();
            let mut unsold = goods;
            let prior = p.cash;
            for (n, q) in unsold.iter_mut().enumerate() {
                let price = (prices[n] * 4 / 5).max(1);
                let sold = (*q)
                    .min(p.cash / price)
                    .min(80_u32.saturating_sub(p.stock[n]));
                p.stock[n] += sold;
                p.cash -= price * sold;
                *q -= sold;
            }
            let sale = prior - p.cash;
            a.bag.food = b.food.min(2) + unsold[0];
            let ration = (2_u32.saturating_sub(a.bag.food)).min(p.stock[0]);
            p.stock[0] -= ration;
            a.bag.food += ration;
            a.bag.wood = unsold[1];
            a.bag.herb = unsold[2];
            a.bag.ore = unsold[3];
            a.bag.relic = unsold[4];
            p.stock[2] += gifts;
            if gifts > 0 {
                p.goodwill(2);
                p.treat(1);
            }
            let grant = (gifts * 2).min(p.cash);
            p.cash -= grant;
            let wage = sale + grant;
            let dues = wage / 4;
            receipt = Some(Settlement {
                sold: std::array::from_fn(|k| goods[k] - unsold[k]),
                unsold, gifts, sale, grant, ration, dues, public: 0, personal: 0,
                stock_before, stock_after: p.stock,
                treated: patients - p.patients, trust: p.trust - trust,
            });
            self.ledger.gold += dues;
            a.bag.gold = b.gold + wage - dues;
            a.reason = format!(
                "{} · 入袋 {} 金，入公账 {} 金，赠药 {} 株",
                s.name,
                wage - dues,
                dues,
                gifts
            );
            a.log[0].text = a.reason.clone();
            if sale == 0 && gifts == 0 && unsold.iter().any(|n| *n > 0) {
                a.tired += 30;
                a.reason = "货物未售出，等待港口补款".into();
                a.log[0].text = a.reason.clone();
            }
            if self.rescues.is_some() && before.2 < 100 && a.hp > before.2 {
                if p.clinic && p.stock[2] > 0 {
                    p.stock[2] -= 1;
                    p.spent[2] += 1;
                    p.served = p.served.saturating_add(1);
                    a.hp = 100;
                    a.reason.push_str(" · 诊所用药一株");
                } else {
                    a.hp = (before.2 + 45).min(100);
                    a.tired += 12;
                    a.reason.push_str(" · 留村休养");
                }
                a.log[0].text = a.reason.clone();
            }
            if !p.clinic && p.patients > 2 {
                a.tired += 10;
            }
            if !p.route {
                a.tired += 12;
            }
        }
        if s.kind == "tower" {
            p.tower += 1;
            if self.repairs > 0 {
                a.tired = 2;
            }
        }
        if s.kind == "ruin" && gear.lamp > 0 {
            gear.lamp -= 1;
            a.bag.gold += 6;
        }
        if s.kind == "ruin" {
            a.reason = format!("发现一件遗物，生命 {:+}", a.hp - before.2);
            if a.bag.gold > before.1.gold {
                a.reason.push_str("，探灯寻宝 +6 金");
            }
            a.log[0].text = format!("{} · {}", s.name, a.reason);
        }
        match (self.frontier.gear[i],s.kind.as_str()){
            (Some(3),"fish")=>a.energy=(a.energy+6).min(100),
            (Some(4),"wood"|"ore")=>a.energy=(a.energy+4).min(100),
            (Some(5),"herb")=>a.hp=(a.hp+3).min(100),
            (Some(6),"tower")=>{a.tired=a.tired.saturating_sub(4);p.goodwill(1);}
            _=>{}
        }
        if self.frontier.gear[i]==Some(1) && matches!(s.kind.as_str(),"wood"|"ore"|"herb"|"food") {
            a.tired=a.tired.saturating_sub(2);
        }
        if self.frontier.gear[i]==Some(2) && matches!(s.kind.as_str(),"tower"|"ruin"){
            a.energy=(a.energy+5).min(100);
        }
        if t >= self.ship_ready && self.boats > 0 && self.ships_available() {
            a.tired = a.tired.saturating_sub(1);
        }
        if let Some(list) = &mut self.callings {
            list[i].record(s, a, &before.1, t);
        }
        self.route_wages(i, a, before.1.gold, shared_before);
        if let Some(r) = &mut receipt {
            r.personal = a.bag.gold.saturating_sub(before.1.gold);
            r.public = self.ledger.gold.saturating_sub(shared_before);
        }
        self.life_action(i,s,a,&before.1);
        self.log_echo(i,s,a,t);
        if s.kind == "village" {
            self.observe_herbs(
                i,
                a,
                usize::from(s.island - 1),
                t,
                (a.bag.renown - before.1.renown) / 3,
            );
        }
        receipt
    }
    fn ships_available(&self) -> bool {
        !self.sailing()
    }

    pub fn trade(&mut self, port: usize, good: usize, person: usize, quote: u32) -> bool {
        if port >= 5 || good > 6 || person >= 3 || self.busy(person) {
            return false;
        }
        let p = &mut self.ports[port];
        let prices = p.prices();
        let (stock, qty, extra) = match good {
            4 => (3, 2, 3),
            5 => (1, 2, 2),
            6 => (2, 1, 4),
            n => (n, 1, 0),
        };
        let discount = u32::from(self.people[person].xp >= 5 && good >= 4) * 2;
        let charge = prices[stock] * qty + extra + u32::from(!p.route) * 3 - discount;
        if quote != charge || self.ledger.gold < charge || p.stock[stock] < qty {
            return false;
        }
        let gear = &mut self.people[person];
        let item = match good {
            0 => Some(&mut self.ledger.food),
            1 => Some(&mut self.ledger.wood),
            2 => Some(&mut self.ledger.herb),
            3 => Some(&mut self.ledger.ore),
            _ => None,
        };
        if let Some(n) = item {
            *n += 1;
        } else {
            let item = match good {
                4 => &mut gear.armor,
                5 => &mut gear.rope,
                _ => &mut gear.lamp,
            };
            if *item > 6 {
                return false;
            }
            *item += 3;
        }
        p.stock[stock] -= qty;
        p.cash += charge;
        self.ledger.gold -= charge;
        self.supplies += 1;
        true
    }
    // Co-op emergency reserves only cover an active contract's exact shortage.
    pub fn borrow(&mut self, choice: u8) -> bool {
        if !self.waiting
            || choice > if self.event == 7 { 3 } else { 1 }
            || !matches!(self.event, 3 | 5 | 7 | 10 | 11 | 17 | 18)
        {
            return false;
        }
        let c = self.cost(self.event, choice);
        let have = &mut self.ledger;
        let mut bill = 0;
        for (kind, amount, price) in [
            (&mut have.food, c.food, 3),
            (&mut have.wood, c.wood, 5),
            (&mut have.herb, c.herb, 7),
            (&mut have.ore, c.ore, 9),
        ] {
            let shortage = amount.saturating_sub(*kind);
            bill += shortage * price;
            *kind += shortage;
        }
        self.debt += bill;
        bill > 0
    }
}

#[cfg(test)]
#[test]
fn clinic_and_support() {
    let mut g = Game::new(741);
    g.schema = crate::storage::LATEST;
    let mut v = Voyage::new("pressure".into(), true, 1);
    v.alerts = Some(vec![]);
    v.harbors = Some(Default::default());
    v.callings = Some([0, 1, 2].map(crate::calling::Calling::new));
    v.rescues = Some(vec![]);
    v.journal = Some(Default::default());
    v.guild = Some(Default::default());
    g.voyage = Some(v);
    while g.voyage.as_ref().unwrap().ending.is_none() {
        g.step();
        assert!(g.tick < 8000);
    }
    let mut v = g.voyage.take().unwrap();
    let p = &mut v.ports[1];
    p.clinic = true;
    p.patients = 4;
    p.stock[2] = 8;
    let before = p.served;
    p.daily(1, g.tick);
    let queue = p.patients;
    let credited = p.served - before;
    p.trust = 117;
    v.ledger.food = 27;
    v.ledger.herb = 12;
    v.ledger.gold = 90;
    for a in &mut g.agents {
        a.bag.gold = 48;
    }
    assert!(v.subscribe(g.tick, g.tick / 360, 0, 1));
    g.tick = (g.tick / 360 + 1) * 360;
    v.settle_guild(&mut g);
    let record = serde_json::json!({"initialTrust":117,"finalTrust":v.ports[1].trust,"startQueue":4,"arrivals":1,
        "queueAfter":queue,"servedDelta":credited,"foodSpent":27-v.ledger.food});
    assert_eq!(record["finalTrust"], 117);
    assert_eq!(record["servedDelta"], 3);
    assert_eq!(record["queueAfter"], 2);
    assert_eq!(record["foodSpent"], 1);
    println!("{record}");
    let p = &mut v.ports[1];
    for (start, delta, expected) in [
        (117, 5, 117),
        (117, -2, 115),
        (99, 5, 100),
        (-112, 5, -107),
        (-112, -2, -112),
        (-99, -5, -100),
    ] {
        p.trust = start;
        p.goodwill(delta);
        assert_eq!(p.trust, expected);
    }
}
