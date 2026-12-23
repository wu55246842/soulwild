//! Personal careers and five-port commerce. Every coin uses a real purse.
use crate::{
    sim::{Agent, Game, Mind},
    voyage::Voyage,
    world::{Map, Site, N},
};
use serde::{Deserialize, Serialize};
#[cfg(test)]
use serde_json::json;

#[path = "commerce.rs"]
mod commerce;
#[path = "reflection.rs"]
mod reflection;
#[path="echoes.rs"]
mod echoes;
#[path="pilotage.rs"]
mod pilotage;
#[path="lifeboat.rs"]
mod lifeboat;
#[path="sunletters.rs"]
mod sunletters;
#[path="tidewilds.rs"]
mod tidewilds;
#[path="legacy_ports.rs"]
mod legacy_ports;
#[path = "ecology.rs"]
mod ecology;
#[path = "village.rs"]
mod village;
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Goal {
    Scout,
    Heal,
    Build,
    Trade,
    Supply,
    Fish,
    Rest,
}
impl Goal {
    fn label(self) -> &'static str {
        ["寻访遗迹", "供药", "修塔", "经商", "采运", "捕鱼", "休养"][self as usize]
    }
    fn target(self) -> u32 {
        [2, 3, 1, 2, 4, 4, 0][self as usize]
    }
    fn allowed(self, allowed: &[&str]) -> bool {
        match self {
            Self::Supply => ["采果", "采矿", "伐木"].iter().any(|k| allowed.contains(k)),
            Self::Rest => true,
            _ => allowed
                .contains(&["探险", "采药", "修灯塔", "赚钱", "采果", "钓鱼", ""][self as usize]),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Life {
    goal: Goal,
    ambition: Goal,
    decided: u64,
    milestones: u32,
    honors: [u32; 6],
    since: u64,
    progress: u32,
    mastered: [u32; 6],
    motive: u8,
    earned: u64,
    spent: u64,
    wages: u64,
    paid: u64,
    rent: u64,
    sales: u64,
    purchases: u64,
    stall: Option<usize>,
    openings: u32,
    closures: u32,
    last: i32,
    reason: u8,
    trips: u32,
    delayed: u32,
    storm_trips: u32,
    losses: u32,
}
impl Life {
    fn new() -> Self {
        Self {
            goal: Goal::Rest,
            ambition: Goal::Rest,
            decided: 0,
            milestones: 0,
            honors: [0; 6],
            since: 0,
            progress: 0,
            mastered: [0; 6],
            motive: 0,
            earned: 0,
            spent: 0,
            wages: 0,
            paid: 0,
            rent: 0,
            sales: 0,
            purchases: 0,
            stall: None,
            openings: 0,
            closures: 0,
            last: 0,
            reason: 0,
            trips: 0,
            delayed: 0,
            storm_trips: 0,
            losses: 0,
        }
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Town {
    residents: u32,
    nursery: bool,
    health: i32,
    output: [u32; 4],
    consumed: [u32; 4],
    hungry: u32,
    thriving: u32,
    bids: [u32; 4],
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Convoy {
    #[serde(default)]
    reserved: u32,
    owner: usize,
    helper: Option<usize>,
    from: usize,
    to: usize,
    good: usize,
    qty: u32,
    paid: u32,
    fee: u32,
    pos: usize,
    path: Vec<usize>,
    start: u64,
    wait: u8,
    delay: u32,
    storms: u32,
    pledge: Option<usize>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Pact {
    owner: usize,
    partner: usize,
    port: usize,
    shared: bool,
    event: u8,
    tick: u64,
    returned: u32,
    deliveries: u32,
    household: Option<u64>,
    aid: u32,
    contests: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Entry {
    tick: u64,
    actor: usize,
    kind: u8,
    other: Option<usize>,
    port: usize,
    value: i32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Living {
    #[serde(default,skip_serializing_if="pilotage::Logbook::empty")]
    pilotage:pilotage::Logbook,
    #[serde(default,skip_serializing_if="lifeboat::Missions::empty")]
    lifeboat:lifeboat::Missions,
    #[serde(default,skip_serializing_if="sunletters::Album::empty")]
    sunletters:sunletters::Album,
    #[serde(default,skip_serializing_if="tidewilds::Atlas::empty")]
    tidewilds:tidewilds::Atlas,
    #[serde(default,skip_serializing_if="echoes::Echoes::empty")]
    echoes:echoes::Echoes,
    #[serde(default,skip_serializing_if="legacy_ports::Network::empty")]
    network:legacy_ports::Network,
    #[serde(default)]
    journals: [reflection::Journal; 3],
    #[serde(default)]
    habitats: [ecology::Habitat; 5],
    born: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    villages: Option<village::Villages>,
    people: [Life; 3],
    towns: [Town; 5],
    convoys: Vec<Convoy>,
    pacts: Vec<Pact>,
    journal: Vec<Entry>,
    inherited: Option<(usize, usize, usize, bool)>,
}
impl Living {
    fn record(
        &mut self,
        t: u64,
        actor: usize,
        kind: u8,
        other: Option<usize>,
        port: usize,
        value: i32,
    ) {
        if self.journal.len() == 36 {
            self.journal.remove(0);
        }
        self.journal.push(Entry {
            tick: t,
            actor,
            kind,
            other,
            port,
            value,
        });
    }
    fn choose(&mut self, v: &Voyage, g: &Game, i: usize) {
        let a = &g.agents[i];
        let role = v.callings.as_ref().unwrap()[i].role;
        let allowed = Mind::allowed_goals(&a.persona);
        let old = &self.people[i];
        let aims = ["探险", "助人", "修灯塔", "赚钱", "采果", "钓鱼"];
        let mut scores = [0i32; 6];
        if old.ambition != Goal::Rest && old.milestones < 3 {
            scores[old.ambition as usize] += 4;
        }
        scores[role] += 5;
        if a.mind.stated_aim(&a.persona, a.decisions) {
            for (k, aim) in aims.iter().enumerate() {
                if a.mind.aim == *aim {
                    scores[k] += 7;
                }
            }
            if a.mind.aim == "采药" {
                scores[1] += 7;
            }
            if matches!(a.mind.aim.as_str(), "伐木" | "采矿") {
                scores[4] += 7;
            }
        }
        let trait_goal = match a.mind.nature.as_str() {
            "精明" => 3,
            "仁慈" => 1,
            "谨慎" => 5,
            "勇敢" => 4,
            _ => 0,
        };
        scores[trait_goal] += 6;
        let need = v.ports.iter().any(|p| p.patients >= 3 && p.stock[2] < 5);
        if need {
            scores[1] += 6;
        }
        if v.ports.iter().any(|p| !p.route) {
            scores[2] += 4;
        }
        if a.bag.gold < 6 {
            scores[3] += 5;
        }
        if let Some(p) = self.pacts.iter().rev().find(|p| p.owner == i) {
            if p.shared {
                scores[if need { 1 } else { 4 }] += 7;
            } else {
                scores[3] += 8;
            }
        }
        if old.goal != Goal::Rest && g.tick > old.since {
            scores[old.goal as usize] -= 10;
        }
        let goal = [
            Goal::Scout,
            Goal::Heal,
            Goal::Build,
            Goal::Trade,
            Goal::Supply,
            Goal::Fish,
        ]
        .into_iter()
        .filter(|x| x.allowed(&allowed))
        .max_by_key(|x| scores[*x as usize])
        .unwrap_or(Goal::Rest);
        let motive = if goal == Goal::Rest {
            0
        } else if goal == Goal::Heal && need {
            1
        } else if goal == Goal::Trade && a.bag.gold < 6 {
            2
        } else if goal == Goal::Build && v.ports.iter().any(|p| !p.route) {
            3
        } else if goal as usize == role {
            4
        } else if goal as usize == trait_goal {
            5
        } else if self.pacts.iter().any(|p| p.owner == i) {
            6
        } else {
            7
        };
        let life = &mut self.people[i];
        if life.ambition == Goal::Rest
            || !life.ambition.allowed(&allowed)
            || (life.milestones >= 3 && g.tick >= life.decided + 1080)
            || g.tick >= life.decided + 2880
        {
            life.ambition = goal;
            life.decided = g.tick;
            life.milestones = 0;
        }
        life.goal = goal;
        life.motive = motive;
        life.since = g.tick;
        life.progress = 0;
    }
    fn reflect(&mut self, v: &mut Voyage, g: &Game, i: usize) {
        let a = &g.agents[i];
        let l = &mut self.people[i];
        let goal = l.goal;
        let finished = goal != Goal::Rest && l.progress >= goal.target() && g.tick >= l.since + 180;
        if finished {
            let rank = &mut l.mastered[goal as usize];
            *rank = rank.saturating_add(1);
            if goal == l.ambition && l.milestones < 3 {
                l.milestones += 1;
                if l.milestones == 3 {
                    l.honors[goal as usize] = l.honors[goal as usize].saturating_add(1);
                    let home = v.callings.as_ref().unwrap()[i].home();
                    v.ports[home].goodwill(3);
                    v.people[i].xp = (v.people[i].xp + 3).min(59999);
                    self.record(g.tick, i, 8, None, home, goal as i32);
                }
            }
            v.people[i].xp = (v.people[i].xp + 1).min(59999);
            self.record(
                g.tick,
                i,
                0,
                None,
                v.callings.as_ref().unwrap()[i].home(),
                goal as i32,
            );
        }
        if finished
            || !goal.allowed(&Mind::allowed_goals(&a.persona))
            || !self.people[i]
                .ambition
                .allowed(&Mind::allowed_goals(&a.persona))
            || g.tick >= self.people[i].since + 1440
            || goal == Goal::Rest
        {
            self.choose(v, g, i);
        }
    }
}
impl Voyage {
    pub fn start_living(&mut self, g: &Game) {
        if self.harbors.is_none() || self.callings.is_none() || self.living.is_some() {
            return;
        }
        let mut l = Living {
            pilotage:Default::default(),
            lifeboat:Default::default(),
            sunletters:Default::default(),
            tidewilds:Default::default(),
            echoes:Default::default(),
            network:Default::default(),
            journals: Default::default(),
            habitats: Default::default(),
            born: g.tick,
            villages: None,
            people: std::array::from_fn(|_| Life::new()),
            towns: std::array::from_fn(|k| Town {
                residents: 12,
                health: 50,
                bids: std::array::from_fn(|n| self.ports[k].quote[n].min(16)),
                ..Default::default()
            }),
            convoys: vec![],
            pacts: vec![],
            journal: vec![],
            inherited: None,
        };
        for i in 0..3 {
            l.choose(self, g, i);
        }
        self.living = Some(l);
    }
    pub fn vocation(&self, a: &Agent, t: u64) -> Option<&'static str> {
        let l = self.living.as_ref()?;
        let i = a.id.checked_sub(1)? as usize;
        let life = l.people.get(i)?;
        let allowed = Mind::allowed_goals(&a.persona);
        if !life.goal.allowed(&allowed)
            || a.wary()
            || a.hp < 75
            || a.energy < 40
            || a.decisions % 3 != 1
        {
            return None;
        }
        let b = &a.bag;
        let kind = match life.goal {
            Goal::Scout => {
                if b.relic > 0 {
                    "village"
                } else {
                    "ruin"
                }
            }
            Goal::Heal => {
                if b.herb > 0 {
                    "village"
                } else {
                    "herb"
                }
            }
            Goal::Build => {
                if b.wood < 2 {
                    "wood"
                } else if b.ore < 1 {
                    "ore"
                } else {
                    "tower"
                }
            }
            Goal::Fish => {
                if b.food > 5 {
                    "village"
                } else {
                    "fish"
                }
            }
            Goal::Trade | Goal::Supply => {
                if b.wood + b.herb + b.ore + b.relic > 0 || b.food > 3 {
                    "village"
                } else {
                    let mut goods = [("采果", "food", 0), ("伐木", "wood", 1), ("采矿", "ore", 3)];
                    goods.rotate_left((t as usize / 360 + i) % 3);
                    goods
                        .into_iter()
                        .filter(|(k, _, _)| allowed.contains(k))
                        .max_by_key(|(_, _, k)| l.towns.iter().map(|t| t.bids[*k]).max())
                        .map(|x| x.1)?
                }
            }
            Goal::Rest => return None,
        };
        Some(kind)
    }
    pub fn life_action(&mut self, i: usize, site: &Site, a: &Agent, before: &crate::sim::Bag) {
        let Some(l) = self.living.as_mut() else {
            return;
        };
        let person = &mut l.people[i];
        let income = a.bag.gold.saturating_sub(before.gold);
        person.earned += u64::from(income);
        person.spent += u64::from(before.gold.saturating_sub(a.bag.gold));
        let success = match person.goal {
            Goal::Scout => site.kind == "ruin",
            Goal::Heal => site.kind == "village" && before.herb > a.bag.herb,
            Goal::Build => site.kind == "tower" && before.ore > a.bag.ore,
            Goal::Fish => site.kind == "fish",
            Goal::Trade => site.kind == "village" && income > 0,
            Goal::Supply => matches!(site.kind.as_str(), "food" | "ore" | "wood"),
            Goal::Rest => false,
        };
        if success {
            person.progress = (person.progress + 1).min(person.goal.target());
        }
    }
    pub fn life_memory(&self, i: usize) -> String {
        let Some(l) = &self.living else {
            return String::new();
        };
        let p = &l.people[i];
        let mut s = format!(
            "志向是{}，完成{}/3次，当前目标{}，进度{}/{}，{}。",
            p.ambition.label(),
            p.milestones,
            p.goal.label(),
            p.progress,
            p.goal.target(),
            p.stall
                .map_or_else(|| "未开店".to_string(), |k| format!("在第{}港开店", k + 1))
        );
        s.push_str(&l.echoes.recall(i));
        s.push_str(&l.sunletters.recall(i));
        s.push_str(&l.tidewilds.recall(i,self.difficulty));
        if let Some((owner, other, port, shared)) = l.inherited {
            if i == owner || i == other {
                s.push_str(&format!(
                    "上季第{}港的{}影响了我与旅人{}的关系。",
                    port + 1,
                    if shared { "互助" } else { "独家经营" },
                    if i == owner { other + 1 } else { owner + 1 }
                ));
            }
        }
        for e in l.pacts.iter().filter(|x| x.owner == i || x.partner == i) {
            if e.household.is_some() {
                s.push_str(&format!("我们结为家人，互相接济了{}金。", e.aid));
            }
            s.push_str(&format!(
                "第{}步，旅人{}在第{}港获得{}资助，旅人{}是{}。已履行{}次。",
                e.tick,
                e.owner + 1,
                e.port + 1,
                if e.shared { "互助" } else { "独家" },
                e.partner + 1,
                if e.shared { "搭档" } else { "竞争者" },
                e.deliveries
            ));
        }
        s
    }
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Order {
    Pack {tick:u64,item:usize,revision:u32,craft:bool},
    Waybill {tick:u64,item:usize,revision:u32,choice:u8},
    Vote { tick:u64, serial:u32, choice:usize },
    Reserve {tick:u64,port:usize,site:usize,revision:u32,mode:u8},
    Fit { tick:u64, port:usize, craft:usize, revision:u32, batches:u32 },
    Guild { tick:u64, port:usize, craft:usize, revision:u32, open:bool },
    Station {tick:u64,port:usize,kind_id:usize,revision:u32},
    Revisit {tick:u64, topic:usize,choice:usize,expected:usize},
    Counter {tick:u64, serial:u32, choice:usize, expected:usize},
    Tend {tick:u64,serial:u32,choice:usize},
    Scholarship {tick:u64,serial:u32,choice:usize},
    Negotiate {tick:u64,serial:u32,source:usize},
    Counsel {tick:u64,serial:u32,choice:usize},
    Suggest { tick:u64, number:u32, task:usize },
    Equip { tick:u64, hero:usize, item:usize, revision:u32, craft:bool },
    Reply { tick:u64, serial:u32, choice:u8 },
    PublicWork { tick:u64, serial:u32, route:u8 },
    Govern { tick:u64, mode:u8 },
    Expand { tick:u64, active:bool },
    Protect { tick:u64, port:usize },
    Tidewild {tick:u64, revision:usize, action:u8, leader:u8},
    Sunletter {tick:u64, revision:usize, choice:u8},
    Lifeboat {tick:u64, site:usize, revision:u32, action:u8},
    Pilot {tick:u64, chart:usize, revision:u32, action:u8},
    Drydock { tick:u64, revision:u32, plan:u8, firm:usize },
    Restructure { tick:u64, firm:usize },
    School { tick:u64, student:usize, trade:usize },
    Will { tick:u64, person:usize, heir:Option<usize> },
    Compact { tick:u64, pair:usize },
    Muster { tick:u64, pair:usize, party:usize },
    RaidPlan { tick:u64, active:bool },
    Train { tick:u64, hero:usize, role:u8 },
    Temper { tick:u64, hero:usize, grade:u8 },
    AidTeam { tick:u64, started:u64, round:u32, retreat:bool },
    Enable,
    Summit {
        tick: u64,
        pair: usize,
    },
    Strategy {
        tick: u64,
        stance: usize,
    },
    CharterSociety {
        tick: u64,
    },
    Mandate {
        tick: u64,
        port: usize,
        policy: usize,
    },
    Wish {
        tick: u64,
        agent: usize,
        aim: usize,
        nature: usize,
    },
    Mediate {
        tick: u64,
        a: usize,
        b: usize,
    },
    Organize {
        tick: u64,
    },
    Construct {
        tick: u64,
        port: usize,
        plan: usize,
    },
    Invite {
        tick: u64,
        port: usize,
        resident: usize,
    },
    Back {
        event: u8,
        tick: u64,
        owner: usize,
        partner: usize,
        port: usize,
        shared: bool,
    },
}
impl Voyage {
    pub fn enterprise(&mut self, g: &mut Game, order: Order) -> bool {
        if g.schema < 19
            || g.speed != 0
            || self.diving()
            || self.callings.is_none()
            || self.harbors.is_none()
        {
            return false;
        }
        if self.living.as_ref().and_then(|l|l.villages.as_ref()).is_some_and(|c|!c.permits(&order)) {return false}
        if let Order::Tidewild{tick,revision,action,leader}=order{
            return tick==g.tick && g.schema>=52 && self.may_settle() && self.order_wilds(g,revision,action,leader)
        }
        if let Order::Sunletter{tick,revision,choice}=order{
            return tick==g.tick && g.schema>=51 && self.may_settle() && self.answer_sun(g,revision,choice)
        }
        if let Order::Lifeboat{tick,site,revision,action}=order{
            return tick==g.tick&&g.schema>=50&&self.may_settle()&&self.send_crew(g,site,revision,action)
        }
        if let Order::Pilot{tick,chart,revision,action}=order{
            return tick==g.tick&&g.schema>=49&&self.may_settle()&&self.steer_chart(chart,revision,action)
        }
        if let Order::Station{tick,port,kind_id,revision}=order{
            return tick==g.tick&&g.schema>=47&&self.station_order(tick,port,kind_id,revision)
        }
        if let Order::Revisit{tick,topic,choice,expected}=order{
            return tick==g.tick&&g.schema>=46&&self.accept_echo(g,topic,choice,expected)
        }
        if let Order::Protect { tick, port } = order {
            return tick == g.tick && self.sanctuary(port,tick);
        }
        if !matches!(order, Order::Back { .. } | Order::Enable) {
            if g.schema < 20 {
                return false;
            }
            return self.village_order(g, order);
        }
        let Order::Back {
            event,
            tick,
            owner,
            partner,
            port,
            shared,
        } = order
        else {
            if self.living.is_some() {
                return false;
            }
            self.start_living(g);
            return true;
        };
        let Some(l) = &mut self.living else {
            return false;
        };
        if self.event != event
            || tick != g.tick
            || event > 24
            || owner >= 3
            || partner >= 3
            || partner == owner
            || port >= 5
            || self.ledger.gold < 6
            || l.pacts.iter().any(|p| (p.event - 1) / 8 == (event - 1) / 8)
            || !Mind::allowed_goals(&g.agents[owner].persona).contains(&"赚钱")
            || (shared
                && (self.people[partner].trust[owner] < -5
                    || !Mind::allowed_goals(&g.agents[partner].persona).contains(&"赚钱")))
            || g.agents[owner].bag.gold > 99999990
        {
            return false;
        }
        self.ledger.gold -= 6;
        g.agents[owner].bag.gold += 6;
        l.people[owner].earned += 6;
        for (i, j) in [(owner, partner), (partner, owner)] {
            let trust = &mut self.people[i].trust[j];
            *trust = (*trust + if shared { 5 } else { -6 }).clamp(-1000, 1000);
        }
        l.pacts.push(Pact {
            event,
            tick,
            owner,
            partner,
            port,
            shared,
            returned: 0,
            deliveries: 0,
            household: None,
            aid: 0,
            contests: 0,
        });
        l.record(
            tick,
            owner,
            if shared { 6 } else { 7 },
            Some(partner),
            port,
            6,
        );
        true
    }
    pub(crate) fn migrate_era(&mut self, seed: u32) {
        if let Some(c) = self.living.as_mut().and_then(|l| l.villages.as_mut()) {
            c.upgrade_era(seed)
        }
    }
    pub fn living_legacy(&mut self, old: &Voyage, g: &Game) {
        let Some(prior) = old.living.as_ref() else {
            return;
        };
        self.start_living(g);
        let Some(l) = self.living.as_mut() else {
            return;
        };
        l.inherit_journals(prior);
        l.sunletters.inherit(&prior.sunletters);
        l.tidewilds.inherit(&prior.tidewilds,old.difficulty,g.map.seed);
        l.network.inherit(&prior.network);
        if let Some(villages) = &prior.villages {
            l.villages = Some(villages.next_season(&mut l.towns, g));
            // Resolve sealed orders before the seasonal map and personal purses reset.
            for convoy in prior.convoys.iter().filter(|c| c.reserved > 0) {
                self.ports[convoy.to].stock[convoy.good] += convoy.qty;
                self.ports[convoy.to].reprice();
                self.ledger.gold += convoy.reserved;
            }
        }
        if let Some(p) = prior.pacts.iter().rev().find(|p| p.deliveries > 0) {
            let (i, j, k) = (p.owner, p.partner, p.port);
            l.inherited = Some((i, j, k, p.shared));
            self.people[i].trust[j] += if p.shared { 4 } else { -4 };
            self.people[j].trust[i] += if p.shared { 4 } else { -4 };
            if p.shared {
                self.ports[k].goodwill(4);
                self.ports[k].stock[2] += 2;
            } else {
                l.people[i].stall = Some(k);
                l.people[i].openings = 1;
            }
        }
        self.sun_opening();
    }
}
impl Living {
    pub fn valid(&self, v: &Voyage, g: &Game) -> bool {
        let valid_pair = |i: usize, j: usize, k: usize| i < 3 && j < 3 && i != j && k < 5;
        if !self.tidewilds.valid(v,g)||!self.sunletters.valid(v,g)||!self.lifeboat.valid(v,g)||!self.pilotage.valid(v,g)||!self.network.valid(v,g)||!self.echoes.valid(v,g)||!self.journals_valid(g.tick)
            || !self.habitats.iter().all(|h| h.valid(g.tick)&&h.care_valid(g))
            || g.schema < 19
            || v.harbors.is_none()
            || v.callings.is_none()
            || self.born > g.tick
            || self
                .villages
                .as_ref()
                .is_some_and(|c| g.schema < 20 || !c.valid(self, g))
            || self.pacts.len() > 3
            || self.pacts.iter().filter(|p| p.household.is_some()).count() > 1
            || self.journal.len() > 36
            || self.convoys.len() > 3
            || self
                .inherited
                .is_some_and(|(i, j, k, _)| v.legacy.is_none() || !valid_pair(i, j, k))
            || self.journal.windows(2).any(|e| e[0].tick > e[1].tick)
            || self.journal.iter().any(|e| {
                e.actor >= 3
                    || e.port >= 5
                    || e.other.is_some_and(|j| j >= 3 || j == e.actor)
                    || e.tick < self.born
                    || e.tick > g.tick
                    || e.kind > 11
                    || (matches!(e.kind, 0 | 8) && !(0..6).contains(&e.value))
                    || e.value.unsigned_abs() > 200
            })
            || self.towns.iter().any(|t| {
                !(6..=if self.villages.as_ref().is_some_and(|c|c.growing()) {120} else {24}).contains(&t.residents)
                    || !(0..=100).contains(&t.health)
                    || t.bids.iter().any(|b| !(1..=16).contains(b))
                    || t.output
                        .iter()
                        .any(|x| *x > if self.villages.as_ref().is_some_and(|c|c.growing()) { 40 } else if self.villages.is_some() { 18 } else { 8 })
                    || t.consumed
                        .iter()
                        .any(|x| *x > if self.villages.as_ref().is_some_and(|c|c.growing()) { 28 } else if self.villages.is_some() { 16 } else { 6 })
            })
        {
            return false;
        }
        let mut paid = 0;
        let mut wages = 0;
        for life in &self.people {
            if life.decided < self.born
                || life.decided > life.since
                || life.milestones > 3
                || life.since < self.born
                || life.since > g.tick
                || life.progress > life.goal.target()
                || life.motive > 7
                || life.reason > 6
                || life.losses > life.trips
                || life.storm_trips > life.trips
                || life.stall.is_some_and(|k| k >= 5)
                || life.openings.checked_sub(life.closures) != Some(u32::from(life.stall.is_some()))
                || life.last.unsigned_abs() > 200
                || life.openings >= u32::MAX - 1
                || life.trips >= u32::MAX - 1
                || life.delayed > u32::MAX - 100000
                || [
                    life.earned,
                    life.spent,
                    life.sales,
                    life.wages,
                    life.rent,
                    life.paid,
                    life.purchases,
                ]
                .iter()
                .any(|n| *n > u64::MAX / 8)
                || life.sales + life.wages > life.earned
                || life.purchases + life.paid + life.rent > life.spent
            {
                return false;
            }
            paid += life.paid;
            wages += life.wages;
        }
        if paid != wages {
            return false;
        }
        let mut chapter = 0;
        for p in &self.pacts {
            if !valid_pair(p.owner, p.partner, p.port)
                || p.deliveries > self.people[p.owner].trips
                || !(1..=24).contains(&p.event)
                || p.event > v.event
                || p.tick < self.born
                || p.tick > g.tick
                || (!p.shared && p.aid != 0)
                || (p.contests > 0 && p.deliveries == 0)
                || p.event <= chapter * 8
                || p.returned > p.deliveries.saturating_mul(if p.shared { 1 } else { 2 })
                || p.deliveries > 100_000_000
                || p.contests > 100_000_000
                || (p.shared && p.contests != 0)
                || (p.household.is_none() && p.aid != 0)
                || p.aid as u64 > 2 * (g.tick / 360)
                || p.household.is_some_and(|t| {
                    !p.shared || p.deliveries < 3 || t < p.tick + 720 || t > g.tick || t % 360 != 0
                })
                || (p.event > 1
                    && !v
                        .history
                        .get(p.event as usize - 2)
                        .is_some_and(|r| r.tick <= p.tick))
                || (p.event < v.event
                    && !v
                        .history
                        .get(p.event as usize - 1)
                        .is_some_and(|r| r.tick >= p.tick))
            {
                return false;
            }
            chapter = (p.event - 1) / 8 + 1;
        }
        let mut busy = [false; 3];
        for c in &self.convoys {
            if c.owner >= 3
                || c.reserved > 85
                || (c.reserved > 0
                    && (g.schema < 22
                        || !self.villages.as_ref().is_some_and(|c| c.autonomous())
                        || c.qty == 0
                        || c.reserved % c.qty != 0
                        || c.reserved / c.qty > 17))
                || c.from >= 5
                || c.to >= 5
                || c.from == c.to
                || c.good >= 4
                || !(1..=5).contains(&c.qty)
                || c.paid < c.qty
                || c.paid > c.qty * 11
                || c.fee != 2 * u32::from(c.helper.is_some())
                || c.wait > 4
                || c.start <= self.born
                || c.start > g.tick
                || c.start % 60 != 0
                || c.owner != (c.start / 60 % 3) as usize
                || u64::from(c.delay) > g.tick - c.start
                || c.delay > 50000
                || c.storms > 9000
                || c.path.is_empty()
                || c.path.len() > N
                || c.pos >= N
                || c.pledge.is_some_and(|n| {
                    !self
                        .pacts
                        .get(n)
                        .is_some_and(|p| p.owner == c.owner && p.port == c.to && p.tick < c.start)
                })
            {
                return false;
            }
            for i in [Some(c.owner), c.helper].into_iter().flatten() {
                if i >= 3 || busy[i] {
                    return false;
                }
                busy[i] = true;
            }
            let Some(src) = village(&g.map, c.from) else {
                return false;
            };
            let Some(dst) = village(&g.map, c.to) else {
                return false;
            };
            let route = g.map.path(src, dst);
            let moved = (g.tick - c.start - u64::from(c.delay)) as usize;
            if moved >= route.len()
                || c.path != route[..route.len() - moved]
                || c.pos
                    != if moved == 0 {
                        src
                    } else {
                        route[route.len() - moved]
                    }
            {
                return false;
            }
        }
        true
    }
}
fn village(map: &Map, k: usize) -> Option<usize> {
    map.sites
        .iter()
        .find(|s| s.kind == "village" && s.island == k as u8 + 1)
        .map(|s| s.pos)
}
#[cfg(test)]
#[path = "../tests/internal/living.rs"]
mod tests;
