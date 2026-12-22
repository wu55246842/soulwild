//! Shared island economy, government and households. Day boundaries run once in
//! Villages::dawn. Explorers and ships use the world clock between dawns.
use super::*;
use crate::{
    feelings::Cause,
    sim::{Agent, Persona, AIMS, TRAITS},
    world::distance,
};
#[cfg(test)]
use serde_json::json;
#[path = "waybills.rs"]
mod waybills;
#[path="envoys.rs"]
mod envoys;
#[path="pupils.rs"]
mod pupils;
#[path="rangers.rs"]
mod rangers;
#[path = "forum.rs"]
mod forum;
#[path = "hazards.rs"]
mod hazards;
#[path = "reserves.rs"]
mod reserves;
#[path = "trades.rs"]
mod trades;
#[path = "neighbors.rs"]
mod neighbors;
#[path = "memorial.rs"]
mod memorial;
#[path = "household.rs"]
mod household;
#[path = "community.rs"]
mod community;
#[path = "industry.rs"]
mod industry;
#[path = "solvency.rs"]
mod solvency;
#[path = "drydock.rs"]
mod drydock;
#[path = "islanders.rs"]
mod islanders;

#[path = "dispatch.rs"]
mod dispatch;
#[path = "requests.rs"]
mod requests;
#[path = "charters.rs"]
mod charters;
#[path = "era.rs"]
mod era;
#[path = "quest.rs"]
mod quest;
use era::{Era, Resolve};
const DAY: u64 = 360;
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Office {
    town: bool,
    leader: usize,
    governor: Option<usize>,
    votes: [u32; 3],
    policy: usize, // 0 clinic, 1 trade, 2 housing
    mandate: Option<(usize, u64)>,
    ballot: u64,
    treasury: u32,
    taxes: u32,
    grants: u32,
    spent: u32,
    intermediate: u32,
    imported: u32,
    made: u32,
    processed: u32,
    exported: u32,
    received: u32,
    used: u32,
    goods: u32,
    stalled: u32,
    closed_days: u32,
    repairs: u32,
}
impl Office {
    fn new(k: usize) -> Self {
        Self {
            town: false,
            governor: None,
            leader: k % 3,
            votes: [0; 3],
            policy: k % 3,
            mandate: None,
            ballot: 0,
            treasury: 0,
            taxes: 0,
            grants: 0,
            spent: 0,
            intermediate: 0,
            imported: 0,
            made: 0,
            processed: 0,
            exported: 0,
            received: 0,
            used: 0,
            goods: 0,
            stalled: 0,
            closed_days: 0,
            repairs: 0,
        }
    }
    fn rate(&self) -> u32 {
        if !self.town {
            0
        } else {
            [20, 10, 30][self.policy]
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Company {
    funds: u32,
    wins: u32,
    losses: u32,
    purchases: u32,
    sales: u32,
    taxes: u32,
    reputation: [u8; 5],
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Freight {
    from: usize,
    firm: usize,
    ask: u32,
    bid: u32,
    start: u64,
    eta: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Chronicle {
    tick: u64,
    kind: u8,
    k: usize,
    a: usize,
    b: usize,
    value: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Adventurer {
    #[serde(skip)]
    advice: Option<(usize, u64)>,
    #[serde(default)]
    brain: Resolve,
    agent: Agent,
    party: usize,
    home: usize,
    purpose: usize,
    motive: usize,
    earnings: u32,
    donated: u32,
    aid: u32,
    service: [u32; 5],
    bonds: [i16; 12],
    diary: Vec<(u64, usize, usize, u32)>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Citizen {
    #[serde(default)]
    book: household::FamilyBook,
    #[serde(default)]
    purse: u32,
    #[serde(default)]
    received: u32,
    #[serde(default)]
    legacy: Option<(Option<usize>, u32, u32)>,
    #[serde(default)]
    milestones: Vec<(u32, usize, usize)>,
    party: usize,
    willing: bool,
    parenting: bool,
    partner: Option<usize>,
    married: bool,
    days: u32,
    parents: Option<[usize; 2]>,
    dependents: u32,
    care: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Tie {
    a: usize,
    b: usize,
    trust: [i16; 2],
    meetings: u32,
    last: u64,
    peace: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Society {
    #[serde(default)]
    requests:requests::Requests,
    #[serde(default,skip_serializing_if="dispatch::Mail::empty")]
    mail:dispatch::Mail,
    #[serde(default, skip_serializing_if="Vec::is_empty")]
    circle:Vec<neighbors::Volunteer>,
    #[serde(default,skip_serializing_if="neighbors::questions::Questions::empty")]
    questions:neighbors::questions::Questions,
    #[serde(default,skip_serializing_if="envoys::Missions::empty")]
    missions:envoys::Missions,
    #[serde(default,skip_serializing_if="pupils::Schoolhouse::empty")]
    schoolhouse:pupils::Schoolhouse,
    #[serde(default,skip_serializing_if="rangers::Rangers::empty")]
    rangers:rangers::Rangers,
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    guild:Vec<trades::Shop>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    stores:Vec<reserves::Depot>,
    #[serde(default,skip_serializing_if="hazards::Register::empty")]
    incidents:hazards::Register,
    #[serde(default,skip_serializing_if="forum::Forum::empty")]
    forum:forum::Forum,
    #[serde(default,skip_serializing_if="waybills::Board::empty")]
    bills:waybills::Board,
    #[serde(default,skip_serializing_if="memorial::Memorial::empty")]
    memorial:memorial::Memorial,
    #[serde(default)]
    era: Era,
    born: u64,
    parties: [u32; 3],
    offices: [Office; 5],
    companies: [Company; 3],
    #[serde(default)]
    mutual: solvency::Mutual,
    fleet: Vec<Freight>,
    heroes: Vec<Adventurer>,
    citizens: Vec<Citizen>,
    ties: Vec<Tie>,
    history: Vec<Chronicle>,
    delivered: u32,
    escrow: u32,
    births: u32,
    debates: u32,
    mediations: u32,
}
impl Society {
    // Divert one worker output from a well-stocked industry after a poor dawn.
    pub(super) fn rotate(&mut self, k: usize, p: &Port, output: &mut [u32; 4]) {
        let markets = &mut self.era.market[k];
        let Some(n) = (0..4)
            .filter(|&n| markets[n].streak > 0 && p.stock[n] < [9, 5, 5, 4][n])
            .max_by_key(|&n| (markets[n].streak, 4 - n))
        else {
            return;
        };
        let Some(spare) = (0..4)
            .filter(|&i| output[i] > 0 && p.stock[i] > [24, 15, 14, 12][i])
            .max_by_key(|&i| p.stock[i])
        else {
            return;
        };
        output[spare] -= 1;
        output[n] += 1;
        markets[n].relief += 1;
    }
    fn new(c: &Villages, g: &Game) -> Self {
        let mut s = Self {
            era: Default::default(),
            born: g.tick,
            parties: [0; 3],
            offices: std::array::from_fn(Office::new),
            requests: Default::default(),
            mail: Default::default(),
            circle:vec![],
            questions:Default::default(),
            missions:Default::default(),
            schoolhouse:Default::default(),
            rangers:Default::default(),
            guild:vec![],
            stores:vec![],
            incidents:Default::default(),
            forum:Default::default(),
            bills:Default::default(),
            memorial:Default::default(),
            mutual: Default::default(),
            companies: std::array::from_fn(|_| Company {
                funds: 60,
                wins: 0,
                losses: 0,
                purchases: 0,
                sales: 0,
                taxes: 0,
                reputation: [0; 5],
            }),
            fleet: vec![],
            heroes: vec![],
            citizens: vec![],
            ties: vec![],
            history: vec![],
            delivered: 0,
            escrow: 0,
            births: 0,
            debates: 0,
            mediations: 0,
        };
        s.enroll(c, g.map.seed);
        s
    }
    fn note(&mut self, tick: u64, kind: u8, k: usize, a: usize, b: usize, value: u32) {
        if self.history.len() >= 72 {
            self.history.remove(0);
        }
        self.history.push(Chronicle {
            tick,
            kind,
            k,
            a,
            b,
            value,
        });
    }
    pub(super) fn inherit(&mut self, g: &Game) {
        // The survey belongs to the archived season. Escrow is still company
        // money. Return it once on the new copy, without completing the survey.
        if let Some(dock) = self.mutual.dock.take() {
            for (i, held) in dock.held.into_iter().enumerate() {
                self.companies[i].funds += held;
                self.mutual.accounts[i].last_fee = 0;
            }
        }
        self.born = 0;
        self.memorial.moves=0;
        self.history.clear();
        self.era.quest.end_season(self.era.day);
        self.incidents.clear_routes();
        self.rangers.end_season();
        self.era.market = Default::default();
        for o in &mut self.offices {
            o.mandate = None;
            o.policy = o.leader;
            o.ballot = 0;
            o.closed_days = 0;
        }
        for f in &mut self.fleet {
            f.eta = (120 + 24 * f.from as u64).min(f.eta.saturating_sub(f.start));
            f.start = 0;
        }
        for tie in &mut self.ties {
            tie.last = 0;
            tie.peace = 0;
        }
        for h in &mut self.heroes {
            let a = &mut h.agent;
            a.cancel();
            a.pos = g.map.landmark(h.home as u8 + 1, "village").pos;
            a.history = vec![a.pos];
            a.visited.clear();
            a.log.clear();
            a.feelings = Default::default();
            a.last_action = None;
            a.queued = None;
            a.priority = None;
            a.next_thought = 0;
            a.hp = 100;
            a.energy = 100;
            h.diary.clear();
        }
    }
    pub(super) fn dawn(
        &mut self,
        c: &mut Villages,
        towns: &mut [Town; 5],
        v: &mut Voyage,
        t: u64,
        seed: u32,
        aftermath: [u8;5],
        habitats:&mut [ecology::Habitat;5],
    ) {
        self.enroll(c, seed);
        self.generation(c, towns, &mut v.ports, seed);
        self.community(c, towns, &mut v.ports, t, seed);
        if v.event == 25 {
            self.restore_routes(&mut v.ports);
            for (k, p) in v.ports.iter_mut().enumerate() {
                let o = &mut self.offices[k];
                if p.route {
                    o.closed_days = 0;
                    continue;
                }
                o.closed_days += 1;
                // A blockaded port cannot import building materials. After
                // a week a local salvage crew can use rations to recover the pier.
                let salvage = p.stock[1] < 3 || p.stock[3] < 1;
                let ready = if salvage {
                    o.closed_days >= 7 && p.stock[0] >= 14 && c.workers(k, 1) > 0
                } else {
                    o.closed_days >= 3
                };
                if ready && p.cash >= 8 {
                    if salvage {
                        p.stock[0] -= 6;
                        p.spent[0] += 6;
                    } else {
                        p.stock[1] -= 3;
                        p.stock[3] -= 1;
                        p.spent[1] += 3;
                        p.spent[3] += 1;
                    }
                    p.cash -= 8;
                    let i = self
                        .heroes
                        .iter()
                        .enumerate()
                        .max_by_key(|(_, h)| h.service[k] + u32::from(h.home == k) * 5)
                        .unwrap()
                        .0;
                    let h = &mut self.heroes[i];
                    h.agent.bag.gold += 8;
                    h.earnings += 8;
                    h.service[k] += 3;
                    p.route = true;
                    o.closed_days = 0;
                    o.repairs += 1;
                    self.note(t, 15, k, i, usize::from(salvage), 8);
                }
            }
        }
        self.checkups(towns,&mut v.ports);
        self.mail_dawn(seed,c,towns,&mut v.ports,aftermath);
        self.shifts(c,towns,&mut v.ports);
        self.volunteer(c,towns,&mut v.ports,t,seed);
        self.ask_neighbors(c,seed);
        self.govern(c, towns, &mut v.ports, t);
        self.fair(&mut v.ports, towns);
        let at_war = std::array::from_fn(|i| self.era.relations[i].war > 0);
        self.council(&mut v.ports, seed);
        self.think(&v.ports, t);
        self.dock_dawn();
        self.mutual.settle(&mut self.companies, &self.fleet, self.era.day);
        self.survey_report(&mut v.ports,&mut v.ledger);
        self.produce(c, towns, &mut v.ports, t);
        if v.event==25{self.incident_dawn(towns,&mut v.ports,habitats,t,at_war);}
        self.forum_dawn(seed,t,v.event==25,c,towns,&mut v.ports,habitats);
        self.reserves(c,towns,&mut v.ports,habitats,t);
        self.post_work(seed,&mut v.ports);
        self.post_bills(seed,&v.ports,towns);
        self.envoys(seed,&v.ports);
        self.school_dawn(c,seed);
        self.survey(habitats,seed,t);
    }
    pub(super) fn valid(&self, c: &Villages, g: &Game) -> bool {
        self.born >= c.born
            && self.born <= g.tick
            && self.history.len() <= 72
            && self.history.windows(2).all(|w| w[0].tick <= w[1].tick)
            && self.history.iter().all(|e| {
                e.tick >= self.born
                    && e.tick <= g.tick
                    && e.k < 5
                    && match e.kind {
                        0..=2 => e.a < 3 && e.b < 5,
                        3..=9 => {
                            e.a < self.citizens.len()
                                && e.b < self.citizens.len()
                                && (e.kind != 7 || (e.value as usize) < self.citizens.len())
                        }
                        10..=12 => e.a < 3 && e.b < 3,
                        13..=14 => e.a < self.heroes.len() && e.b < 10 && e.value < 5,
                        15 => e.a < self.heroes.len(),
                        _ => false,
                    }
            })
            && self.memorial.valid(c.residents.len(),self.era.day,g.schema)
            && self.valid_people(c, g.tick)
            && self.valid_circle(c,g.schema)
            && self.rangers.valid(self.era.day,g.tick,g.schema)
            && self.valid_schoolhouse(c,g.schema)
            && self.missions.valid(&self.era,g.schema)
            && self.questions.valid(self.era.day,self.memorial.count+c.residents.len() as u32,g.schema,&self.circle)
            && self.valid_shops(c,g.schema)
            && self.valid_reserves(g.schema)
            && self.incidents.valid(self.era.day,g.schema) && self.valid_deployments()
            && self.offices.iter().enumerate().all(|(k,o)|o.votes.iter().map(|&n|u64::from(n)).sum::<u64>()<=u64::from(c.districts[k].beds()))
            && self.forum.valid(self.era.day,g.schema)
            && self.valid_bills(g.schema)
            && self.valid_requests()
            && self.mail.valid(self.era.day,g.schema) && self.valid_receipts()
            && self.valid_trade(g.tick)
            && self.valid_dock(g)
            && self.valid_heroes(g)
            && self.validate_era(c, g)
    }
}
impl Voyage {
    pub fn achievements(&self) -> Vec<&'static str> {
        let mut ids = Vec::new();
        if !self.history.is_empty() {
            ids.push("FIRST_CHOICE");
        }
        if self.ending.is_some() {
            ids.push("LANDFALL");
        }
        for (ok,id) in [
                (self.dives.iter().any(|d|d.outcome==Some(crate::grotto::End::Won)), "DEEP_LIGHT"),
                (self.dives.iter().any(|d|d.craft.is_some()), "CAVE_SMITH"),
                (self.dives.iter().any(|d|d.prize.as_ref().is_some_and(|p|p.split==crate::grotto::Split::Gift)), "CAVE_GIFT"),
                ((0..3).all(|i|self.dives.iter().any(|d|d.site==i&&d.outcome==Some(crate::grotto::End::Won))), "THREE_DEPTHS"),
                (self.frontier.survey_awards()[0], "CHARTERED"),
                (self.frontier.survey_awards()[1], "NINE_BEACONS"),
                (self.journal.as_ref().is_some_and(|j|j.missions.iter().any(|m|m.rubbing.as_ref().is_some_and(|r|r.solved&&r.hints==0))), "RUBBING"),
                (self.rescues.as_ref().is_some_and(|rr|rr.iter().any(|r|r.helper.is_some()&&r.reached.is_some())), "LIFELINE"),
                (self.letters.iter().any(|x|x.fulfilled), "KEEP_WORD"),
                (self.works.iter().any(|w|w.buildings.iter().flatten().count()>=2), "BUILDER"),
                (self.ending.is_some()&&self.difficulty==2, "UNDERTOW"),
                (self.legacy.is_some(), "NEW_SEASON"),
        ] {if ok {ids.push(id)}}
        let Some(l)=self.living.as_ref() else{return ids};
        for (ok,id) in [
                (l.people.iter().all(|p|p.trips>0), "PORT_CALL"),
                (l.people.iter().any(|p|p.closures>0&&p.openings>1), "REOPEN"),
                (l.people.iter().any(|p|p.storm_trips>0), "STORM_RUN"),
                (l.habitats.iter().all(|h|h.refuges>0), "REFUGE"),
                (l.journals.iter().any(|j|j.changed>0), "LESSON"),
        ] {if ok {ids.push(id)}}
        let Some(c)=l.villages.as_ref() else{return ids};
        if let Some(s)=c.society.as_ref() {
            let q = &s.era.quest;
            let family=s.family_awards();
            for (ok, id) in [
                (s.heroes.len() == 9, "TWELVE"),
                (s.births > 0, "NEW_LIFE"),
                (s.delivered >= 100, "TRADE_WINDS"),
                (s.offices.iter().all(|o| o.town), "FIVE_TOWNS"),
                (q.cleared.iter().any(|&n| n > 0), "DELVER"),
                (q.bosses.iter().all(|&n| n > 0), "FIVE_CROWNS"),
                (s.era.day >= 180, "LONG_TIDE"),
                (family[0], "THREE_GENERATIONS"),
                (family[1], "GRADUATE"),
                (family[2], "HEIR"),
                (s.mediations>0, "MEDIATOR"),
                (s.era.charters.shared_goods(), "EMBASSY"),
                (s.era.charters.founded_all(), "COMMONWEALTH"),
                (c.districts.iter().all(|d|d.wards==8), "METROPOLIS"),
                (q.school_awards()[0], "FIELD_MEDIC"),
                (q.school_awards()[1], "MASTERWORK"),
                (s.heroes.iter().any(|h|h.brain.gear==6), "VETERAN"),
                (s.requests.awards()[0], "SUPPLY_ORDER"),
                (s.requests.awards()[1], "PUBLIC_WORK"),
                (s.requests.awards()[2], "ALL_CAUSES"),
                (s.requests.awards()[3], "TWO_WAYS"),
            ] {
                if ok {
                    ids.push(id);
                }
            }
        }
        ids
    }
    pub fn briefing(&self) -> String {
        let mut out = String::from("\n岛号:通航/粮木药铜/病患/连续短缺日。");
        let society = self
            .living
            .as_ref()
            .and_then(|l| l.villages.as_ref())
            .and_then(|c| c.society.as_ref());
        for (k, p) in self.ports.iter().enumerate() {
            let low = society
                .map(|s| std::array::from_fn::<_, 4, _>(|n| s.era.market[k][n].streak))
                .unwrap_or_default();
            out.push_str(&format!(
                "{}:{}/{:?}/{}/{:?} ",
                k + 1,
                p.route as u8,
                &p.stock[..4],
                p.patients,
                low
            ));
        }
        if let Some(s) = society {
            out.push_str("可协作编号/职业/关注岛:");
            for (i, h) in s.heroes.iter().enumerate().filter(|(i, h)| {
                !s.era.quest.on_team(*i) && h.agent.hp >= 70 && h.agent.energy >= 25
            }) {
                out.push_str(&format!(
                    "{}/{}/{} ",
                    i + 4,
                    AIMS[h.purpose],
                    h.brain.focus + 1
                ));
            }
        }
        out
    }
    pub fn advice_blocked(&self, k: usize, tick: u64) -> bool {
        self.passage(k, tick)
            || self.risk(k, tick)
            || self
                .living
                .as_ref()
                .and_then(|l| l.villages.as_ref())
                .and_then(|c| c.society.as_ref())
                .is_some_and(|s| s.era.blockaded(k))
    }
    pub fn clear_advice(&mut self) {
        if let Some(s) = self
            .living
            .as_mut()
            .and_then(|l| l.villages.as_mut())
            .and_then(|c| c.society.as_mut())
        {
            for h in &mut s.heroes {
                h.advice = None;
            }
        }
    }
    pub fn advise(&mut self, id: usize, k: usize, tick: u64) -> bool {
        if !(4..=12).contains(&id) || k >= 5 || !self.ports[k].route || self.advice_blocked(k, tick)
        {
            return false;
        }
        let Some(s) = self
            .living
            .as_mut()
            .and_then(|l| l.villages.as_mut())
            .and_then(|c| c.society.as_mut())
        else {
            return false;
        };
        if s.era.quest.on_team(id - 4) {
            return false;
        }
        let Some(h) = s.heroes.get_mut(id - 4) else {
            return false;
        };
        if h.agent.hp < 70 || h.agent.energy < 25 || h.agent.feelings.remaining > 0 {
            return false;
        }
        h.advice = Some((k, tick + 180));
        true
    }
    pub fn start_society(&mut self, g: &Game) -> bool {
        let Some(c) = self.living.as_mut().and_then(|l| l.villages.as_mut()) else {
            return false;
        };
        if c.society.is_some() {
            return false;
        }
        let mut s = Society::new(c, g);
        s.recruit(g);
        s.initialize_ages(c, g.map.seed);
        c.society = Some(s);
        true
    }
    pub fn society_step(&mut self, g: &mut Game, storm: bool) {
        let hazards = std::array::from_fn::<_, 5, _>(|k| self.risk(k, g.tick));
        let Some(l) = self.living.as_mut() else { return };
        let Some(s) = l.villages.as_mut().and_then(|c| c.society.as_mut()) else { return };
        for (i, h) in s.heroes.iter_mut().enumerate() {
            if let Some((k, until)) = h.advice {
                if g.tick > until
                    || storm
                    || !self.ports[k].route
                    || hazards[0]
                    || hazards[k]
                    || s.era.blockaded(k)
                    || s.era.quest.on_team(i)
                {
                    h.advice = None;
                }
            }
        }
        s.recruit(g);
        for o in &mut s.offices {
            if o.mandate.is_some_and(|(_, end)| end <= g.tick) {
                o.mandate = None;
                o.policy = o.leader;
            }
        }
        s.arrive(&mut self.ports, g.tick, storm);
        s.expedition(g, &mut self.ports, storm, self.difficulty);
        s.explore(g, &mut self.ports, storm, &mut l.habitats);
    }
    pub(super) fn society_order(&mut self, g: &Game, order: Order) -> bool {
        let t = g.tick;
        if let Order::CharterSociety { tick } = order {
            return tick == t && self.start_society(g);
        }
        let Some(l)=self.living.as_mut()else{return false};
        let Some(c)=l.villages.as_mut()else{return false};
        let Some(s) = c.society.as_mut() else {
            return false;
        };
        match order {
            Order::RaidPlan { .. } | Order::Train { .. } | Order::Temper { .. } | Order::AidTeam { .. } =>
                s.manage_raid(t, order, &mut self.ledger),
            Order::Reserve {tick,port,site,revision,mode} if tick==t && port<5 && g.schema>=32 => {
                let ok=s.reserve_order(port,site,revision,mode,&mut self.ports[port]);
                if ok {self.living.as_mut().unwrap().towns[port].quote(&mut self.ports[port]);}
                ok
            }
            Order::Fit {tick,port,craft,revision,batches} if tick==t && g.schema>=38 && port<5 => {
                let ok=s.fit_order(port,craft,revision,batches,&mut self.ports[port]);
                if ok {self.living.as_mut().unwrap().towns[port].quote(&mut self.ports[port]);}
                ok
            }
            Order::Guild {tick,port,craft,revision,open} if tick==t && g.schema>=28 && port<5 => {
                let ok=s.guild_order(port,craft,revision,open,&mut self.ports[port]);
                if ok {self.living.as_mut().unwrap().towns[port].quote(&mut self.ports[port]);}
                ok
            }
            Order::Counter{tick,serial,choice,expected} if tick==t && g.schema>=45 =>
                s.era.quest.counter(serial,choice,expected),
            Order::Tend{tick,serial,choice} if tick==t && g.schema>=44 =>{
                let Some(k)=s.tend(serial,choice,&mut l.habitats,&mut self.ports,&mut self.ledger,t)else{return false};
                l.towns[k].quote(&mut self.ports[k]);
                true
            }
            Order::Scholarship{tick,serial,choice} if tick==t && g.schema>=43 =>
                s.scholarship(&c.residents,&mut self.ports,&mut self.ledger,serial,choice,tick),
            Order::Negotiate{tick,serial,source} if tick==t && g.schema>=42 && source<=5 =>{
                let donor=(source<5).then_some(source);
                let Some(k)=s.negotiate(serial,donor,&mut self.ports,&mut self.ledger) else{return false};
                let towns=&mut self.living.as_mut().unwrap().towns;
                towns[k].quote(&mut self.ports[k]);
                if let Some(h)=donor{towns[h].quote(&mut self.ports[h]);}
                true
            }
            Order::Counsel{tick,serial,choice} if tick==t && g.schema>=41 =>s.questions.reply(s.era.day,serial,choice),
            Order::Suggest {tick,number,task} if tick==t=>s.suggest(number,task),
            Order::Drydock {tick, revision, plan, firm} if tick==t && g.schema>=48 && self.event==25 =>
                s.dock_order(revision,plan,firm,&mut self.ledger),
            Order::Restructure { tick, firm } if tick == t => {
                s.mutual.aid(&mut s.companies, &mut self.ledger, firm, s.era.day)
            }
            Order::Equip{tick,hero,item,revision,craft} if tick==t && g.schema>=31 && hero<s.heroes.len() =>
                s.era.quest.equip(hero,item,revision,craft),
            Order::Pack{tick,item,revision,craft} if tick==t && g.schema>=35 =>
                s.era.quest.prepare_item(item,revision,craft),
            Order::Waybill{tick,item,revision,choice} if tick==t && g.schema>=40 =>
                s.book_bill(item,revision,choice,&mut self.ledger),
            Order::Vote{tick,serial,choice} if tick==t && g.schema>=34 =>
                s.forum.vote(s.era.day,serial,choice,&mut self.ports,&mut self.ledger),
            Order::Reply{tick,serial,choice} if tick==t && g.schema>=30 =>
                {
                    let ok=s.answer(serial,choice,&mut self.ports,&mut self.ledger);
                    if ok {s.missions.refresh(&s.era);}
                    ok
                },
            Order::PublicWork{tick,serial,route} if tick==t=>s.resolve_work(serial,route,&mut self.ports,&mut self.ledger),
            Order::School { .. } | Order::Will { .. } =>
                s.family_order(order,t,&c.residents,&mut self.ports,&mut self.ledger),
            Order::Compact { tick, pair } if tick == t && pair < 3 => {
                let r = &s.era.relations[pair];
                r.truce == 0 && r.war == 0 && r.standing >= 0 &&
                    s.era.charters.sign(s.era.day,pair,&mut self.ports,&mut self.ledger)
            }
            Order::Muster { tick, pair, party } if tick == t && pair < 3 => {
                let r = &s.era.relations[pair];
                r.war > 0 && s.era.charters.muster(s.era.day,pair,party,r.zone,&mut self.ledger)
            }
            Order::Summit { tick, pair } if tick == t && pair < 3 && self.ledger.gold >= 4 => {
                let rel = &mut s.era.relations[pair];
                if rel.truce > 0 || (rel.war == 0 && rel.standing >= 0) {
                    return false;
                }
                self.ledger.gold -= 4;
                self.ports[rel.zone].cash += 4;
                s.era.charters.conclude(s.era.day,pair,rel.zone,None,None);
                rel.peace();
                s.missions.refresh(&s.era);
                true
            }
            Order::Strategy { tick, stance }
                if tick == t
                    && stance < 3
                    && stance != s.era.quest.stance
                    && s.era.quest.party.is_none() =>
            {
                s.era.quest.stance = stance;
                true
            }
            Order::Mandate { tick, port, policy } if tick == t && port < 5 && policy < 3 => {
                let o = &mut s.offices[port];
                if !o.town || o.mandate.is_some() || self.ledger.gold < 3 || o.policy == policy {
                    return false;
                }
                self.ledger.gold -= 3;
                o.treasury += 3;
                o.grants += 3;
                o.policy = policy;
                o.mandate = Some((policy, t + 5 * DAY));
                let leader = o.leader;
                s.note(t, 12, port, leader, policy, 3);
                true
            }
            Order::Wish {
                tick,
                agent,
                aim,
                nature,
            } if tick == t
                && !s.era.quest.on_team(agent)
                && aim < AIMS.len()
                && nature < TRAITS.len() =>
            {
                let Some(h) = s.heroes.get_mut(agent) else {
                    return false;
                };
                if h.purpose == aim && h.agent.persona.soul == TRAITS[nature] {
                    return false;
                }
                h.purpose = aim;
                h.brain.reconsider();
                h.motive = 0;
                h.agent.change(
                    Persona {
                        name: h.agent.persona.name.clone(),
                        soul: TRAITS[nature].into(),
                        prompt: AIMS[aim].into(),
                    },
                    t,
                );
                let home = h.home;
                s.note(t, 14, home, agent, aim, nature as u32);
                true
            }
            Order::Mediate { tick, a, b } if tick == t && a < b && b < c.residents.len() => {
                let Some(tie) = s.ties.iter_mut().find(|e| e.a == a && e.b == b) else {
                    return false;
                };
                if tie.trust.iter().all(|&n| n > -4) || self.ledger.gold < 2 || tie.peace > t {
                    return false;
                }
                self.ledger.gold -= 2;
                let k = c.residents[a].home;
                self.ports[k].cash += 2;
                tie.trust = [1, 1];
                tie.peace = t + 7 * DAY;
                s.mediations += 1;
                s.note(t, 9, k, a, b, 2);
                true
            }
            _ => false,
        }
    }
}
#[cfg(test)]
#[path = "../tests/internal/society.rs"]
mod tests;

impl Society {
    pub(super) fn provision_scout(&mut self,k:usize)->bool{
        let q=&mut self.era.quest;
        if q.party.is_some()||q.scouting[k]>=3{return false}
        q.scouting[k]+=1;
        true
    }
}
