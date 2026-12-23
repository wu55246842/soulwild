use crate::{brain, cloud, sim::*, storage, voyage::Voyage, world::*};
use hyper::{
    body::HttpBody,
    service::{make_service_fn, service_fn},
    Body, Method, Request, Response, Server,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::time::Instant;
use std::{convert::Infallible, fs, path::PathBuf, sync::Arc, time::Duration};
use tokio::sync::{Mutex, Notify};
#[path = "observation.rs"]
mod observation;

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
struct Progress {
    tracking: observation::Tracking,
    model_plans: u64,
    chosen: Option<String>,
    arrivals: u64,
    resolved: u64,
    deferred: u64,
    actions: u64,
    last: u64,
    max_gap: u64,
    special: u64,
    kinds: std::collections::BTreeMap<String, u64>,
}
struct State {
    // Browser refresh token only. It never becomes part of a save.
    session:u128,
    // One-shot tutorial pause, never persisted or sent to the model.
    lesson: Option<(usize,u64,usize,u64)>,
    changes:u64,
    cloud: cloud::Cloud,
    progress: Vec<Progress>,
    since: u64,
    game: Game,
    generation: u64,
    saving: bool,
    thinking: Option<usize>,
    file: PathBuf,
    base: PathBuf,
    slot: u8,
    model: bool,
    shutdown: Arc<Notify>,
    closing: bool,
}
type Shared = Arc<Mutex<State>>;
impl State {
    fn switch(&mut self) {
        self.generation += 1;
        if let Some(v) = &mut self.game.voyage {
            v.clear_advice();
        }
        for (i, a) in self.game.agents.iter_mut().enumerate() {
            self.progress[i].tracking.interrupt("switch");
            a.priority = None;
            a.queued = None;
            if self.game.voyage.as_ref().is_some_and(|v| v.busy(i)) {
                continue;
            }
            a.next_thought = 0;
            if a.mind.model {
                let mut fallback = Mind::fallback(&a.persona);
                fallback.align(&a.persona, a.decisions);
                if a.mind.aim != fallback.aim || a.mind.nature != fallback.nature {
                    a.cancel();
                }
                a.mind = fallback;
            }
        }
    }
    fn pause_lesson(&mut self) -> bool {
        let Some((i,revision,goal,until))=self.lesson else {return false};
        let a=&self.game.agents[i];
        if self.game.tick>until || a.revision!=revision || self.game.voyage.as_ref().map_or(true,|v|v.auto) {
            self.lesson=None;
            return false;
        }
        if let Some(r)=a.activities.front() {
            let hit=match goal {
                0=>r.kind=="food"&&r.change[1]>0,
                1=>r.kind=="fish"&&r.change[1]>0,
                2=>r.kind=="herb"&&r.change[4]>0,
                _=>r.market.is_some(),
            };
            if r.tick==self.game.tick && hit {
                self.game.speed=0;
                self.lesson=None;
                self.changes+=1;
                return true;
            }
        }
        false
    }
    fn step(&mut self) {
        let before = self
            .game
            .agents
            .iter()
            .map(|a| (a.decisions, a.priority, a.bag.renown))
            .collect::<Vec<_>>();
        self.game.step();
        for (i, a) in self.game.agents.iter().enumerate() {
            if before[i].0 != a.decisions {
                let p = &mut self.progress[i];
                if a.last_action.is_none() {
                    p.special += 1;
                    continue;
                }
                p.actions += 1;
                p.max_gap = p.max_gap.max(self.game.tick - p.last);
                p.last = self.game.tick;
                if let Some(site) = a.last_action.and_then(|id| self.game.map.sites.get(id)) {
                    let finished = before[i].1.is_some() && a.priority.is_none();
                    if let Some(n) = before[i].1.filter(|_| finished) {
                        p.resolved += 1;
                        p.arrivals += u64::from(site.island as usize == n + 1);
                    }
                    p.tracking
                        .action(site, self.game.tick, finished, a.bag.renown > before[i].2);
                    *p.kinds.entry(site.kind.clone()).or_default() += 1;
                }
            }
        }
        for i in 0..self.game.agents.len() {
            self.try_follow(i);
        }
    }
    fn cloud_request(&mut self, i:usize, obs:String)->Option<reqwest::RequestBuilder> {
        let request=self.cloud.request(i,obs);
        if self.cloud.router {
            self.save();
            if !self.saving || !self.cloud.active() {
                // The request builder is dropped without making an HTTP call.
                self.cloud.stats.calls-=1;
                self.cloud.stats.error="监控存档失败，已暂停请求".into();
                return None;
            }
        }
        Some(request)
    }
    // A failed write cannot be fixed by continuing the simulation. Keep the
    // in-memory world available and never restart a paid session on retry.
    fn hold_for_save(&mut self) {
        self.game.speed = 0;
        self.saving = false;
        self.changes += 1;
        if self.cloud.active() {
            self.cloud.stop();
            self.switch();
        }
    }
    fn save(&mut self) {
        let result = storage::save(&self.file, &self.game, true);
        if let Err(e) = &result {
            eprintln!("Save error: {e}")
        }
        let monitor = self.cloud.router && (self.cloud.active() || self.cloud.stats.calls > 0);
        self.saving = result.is_ok();
        if !self.saving {
            self.hold_for_save();
        }
        if monitor {
            if !self.saving {
                // Keep the checkpoint paired with the last committed world.
                self.cloud.stats.error = "监控存档失败，已暂停请求".into();
                return;
            }
            let snapshot = json!({"tick":self.game.tick,"since":self.since,"stats":self.cloud.checkpoint(),"limit":self.cloud.limit,"progress":self.progress});
            if storage::atomic(&self.file.with_extension("trial.json"),snapshot.to_string().as_bytes()).is_err()
            {
                self.cloud.stats.error = "监控存档失败，已暂停请求".into();
                self.hold_for_save();
            }
        }
    }
    fn enter(&mut self, slot: u8, mut game: Game) -> bool {
        self.save();
        if !self.saving {
            return false;
        }
        let path = storage::slot(&self.base, slot);
        if path.exists()
            && storage::read(&path).is_err()
            && (storage::newer(&path) || storage::preserve(&path).is_err())
        {
            return false;
        }
        for (i, a) in game.agents.iter_mut().enumerate() {
            a.activities.clear();
            if game.voyage.as_ref().is_some_and(|v| v.busy(i)) {
                continue;
            }
            a.next_thought = 0;
            if a.mind.model {
                a.mind = Mind::fallback(&a.persona);
                a.cancel();
            }
        }
        if storage::save(&path, &game, true).is_err() {
            return false;
        }
        self.since = game.tick;
        self.progress.fill(Progress {
            last: game.tick,
            ..Default::default()
        });
        self.cloud.due.fill(Instant::now());
        self.generation += 1;
        self.session=storage::stamp();
        self.lesson=None;
        self.game = game;
        self.file = path;
        self.slot = slot;
        if self.cloud.active() {
            self.cloud.stop();
        }
        true
    }
    fn locked(&self, i: usize) -> bool {
        self.game.voyage.as_ref().is_some_and(|v| v.busy(i))
    }
}
async fn simulate(state: Shared) {
    let fast = std::env::args().any(|a| a == "--test-world")
        && std::env::args().any(|a| a == "--fast")
        && std::env::var_os("SOULWILD_TEST_DIR").is_some();
    let mut timer = tokio::time::interval(Duration::from_millis(if fast { 10 } else { 420 }));
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        timer.tick().await;
        let mut s = state.lock().await;
        if s.closing {
            return;
        }
        for _ in 0..s.game.speed {
            let phase = |v: &Voyage| {
                (
                    v.event,
                    v.waiting,
                    v.watch().map(|w| w.id),
                    v.field().map(|m| (m.agent, m.via, m.arrived)),
                    v.distress().map(|r| r.stage),
                    v.promise_version(),
                    v.wild_revision(),
                    v.frontier.revision,
                    v.mail.last().map(|m| (m.reached, m.order, m.arrived)),
                )
            };
            let stage = s.game.voyage.as_ref().map(phase);
            s.step();
            let stopped=s.pause_lesson();
            if stopped || s.game.tick % 12 == 0 || stage != s.game.voyage.as_ref().map(phase) {
                s.save()
            }
            if s.game.speed == 0 {
                break;
            }
        }
    }
}
async fn plan_loop(state: Shared, port: Option<u16>) {
    loop {
        tokio::time::sleep(Duration::from_millis(320)).await;
        let mut s = state.lock().await;
        if s.closing {
            return;
        }
        let tick = s.game.tick;
        let online = s.cloud.active();
        let candidate = if online {
            if s.game.speed == 0 {
                continue;
            }
            s.cloud.next(Instant::now())
        } else if port.is_some() {
            s.game
                .agents
                .iter()
                .enumerate()
                .filter(|(i, a)| {
                    a.next_thought <= tick && !s.locked(*i) && a.feelings.remaining == 0
                })
                .min_by_key(|(_, a)| a.next_thought)
                .map(|(i, _)| i)
        } else {
            None
        };
        let Some(i) = candidate else { continue };
        let resting = s.game.agents[i].feelings.remaining > 0;
        if online && (s.locked(i) || resting) {
            s.cloud.due[i] = Instant::now() + Duration::from_secs(4);
        }
        if s.locked(i) || resting || s.game.speed == 0 {
            continue;
        }
        let view = crate::agents::View::build(&s.game, i, s.generation, online && s.cloud.router);
        let mut obs = view.observation;
        if online && s.cloud.router {
            obs.push_str(&s.progress[i].tracking.feedback());
        }
        s.changes+=1;
        s.thinking = Some(i);
        let origin = s.file.clone();
        if online {
            let Some(request)=s.cloud_request(i,obs) else {
                s.thinking = None;
                continue;
            };
            let start = Instant::now();
            drop(s);
            let response = cloud::send(request).await;
            s = state.lock().await;
            s.changes+=1;
            s.thinking = None;
            s.finish_request(i, &origin, &view.key, response, start);
            continue;
        }
        drop(s);
        let result = brain::think(port.unwrap(), obs).await;
        s = state.lock().await;
        s.changes+=1;
        s.thinking = None;
        if s.closing {
            return;
        }
        if !view.key.accepts(&s.game, i, s.generation) {
            continue;
        }
        if let Some(mind) = result {
            s.apply_plan(i, mind, None);
        } else {
            s.game.agents[i].mind.model = false;
            s.game.agents[i].next_thought = s.game.tick + 28;
        }
        s.save();
    }
}
#[cfg(test)]
#[path = "../tests/internal/departure.rs"]
mod departure_tests;

#[derive(Deserialize)]
struct Departure {
    #[serde(default)]
    livelihoods: bool,
    #[serde(default)]
    villages: bool,
    #[serde(default)]
    society: bool,
    roles: Option<[usize; 3]>,
    #[serde(default)]
    expeditions: bool,
    #[serde(default)]
    delegate_letters: bool,
    #[serde(default)]
    survey_priority: u8,
    slot: u8,
    seed: u32,
    auto: bool,
    difficulty: u8,
    #[serde(default)]
    personas: Vec<Persona>,
}

impl Departure {
    fn valid(&self) -> bool {
        (1..=3).contains(&self.slot)
            && self.survey_priority <= 2
            && self.roles.map_or(true, |list| list.iter().all(|&r| r < 6))
            && self.difficulty <= 2
            && (self.personas.is_empty()
                || self.personas.len() == 3 && self.personas.iter().all(Persona::valid))
    }

    fn build(self, id: String) -> Game {
        let Self {
            roles,
            livelihoods,
            villages,
            society,
            expeditions,
            delegate_letters,
            survey_priority,
            slot: _,
            seed,
            auto,
            difficulty,
            personas,
        } = self;
        let mut g = Game::new(seed);
        for (a, p) in g.agents.iter_mut().zip(personas) {
            a.mind = Mind::fallback(&p);
            a.persona = p;
        }
        let mut v = Voyage::new(id, auto, difficulty);
        if expeditions {
            v.alerts = Some(vec![]);
            v.guild = Some(Default::default());
            v.pledges = Some(crate::pledges::Pledges {
                delegate: delegate_letters,
                ..Default::default()
            });
            v.harbors = Some(Default::default());
            v.callings = Some(roles.unwrap_or([0, 1, 2]).map(crate::calling::Calling::new));
            v.journal = Some(crate::field::Journal {
                strategy: (survey_priority != 0).then_some(crate::field::Strategy {
                    priority: survey_priority,
                    ..Default::default()
                }),
                ..Default::default()
            });
            v.rescues = Some(vec![]);
            if livelihoods {
                v.start_living(&g);
                if villages {
                    v.start_villages(&g);
                }
                if villages && society {
                    v.start_society(&g);
                }
            }
        }
        g.voyage = Some(v);
        g.schema = storage::LATEST;
        g.speed = u32::from(auto);
        g
    }

    // Build a separate, unpersisted world. The running party is never edited.
    fn preview(self) -> serde_json::Value {
        let g = self.build("preview".into());
        let plans: Vec<_> = g
            .agents
            .iter()
            .map(|a| a.wish_preview(a.persona.clone(), &g))
            .collect();
        json!({"plans":plans, "seed":g.map.seed, "w":W, "h":H, "tiles":g.map.tiles,
            "ports":(1..=5).map(|i| &g.map.landmark(i,"village").name).collect::<Vec<_>>()})
    }
}

#[derive(Deserialize)]
#[serde(tag = "action")]
enum Command {
    Outer {
        instance:String, generation:u64, revision:u32,
        order:crate::frontier::Order,
    },
    Enterprise {
        instance: String,
        generation: u64,
        order: crate::living::Order,
    },
    Dive {
        instance: String,
        generation: u64,
        order: crate::grotto::Action,
    },
    Charter {
        instance: String,
        generation: u64,
        offer: crate::recovery::Charter,
    },
    Recovery {
        instance: String,
        generation: u64,
        revision: u32,
        plan: crate::recovery::Plan,
    },
    Pharmacy {
        instance: String,
        generation: u64,
        revision: u64,
        day: u64,
        order: crate::pharmacy::Order,
    },
    HarborService {
        instance: String,
        generation: u64,
        revision: u32,
        choice: usize,
    },
    Fair {
        instance: String,
        generation: u64,
        offer: crate::fair::Invitation,
    },
    Post {
        instance: String,
        generation: u64,
        offer: crate::mail::Offer,
    },
    RestorePrint {
        instance: String,
        generation: u64,
        id: usize,
        revision: u32,
        op: u8,
        cell: usize,
    },
    Milestone {
        quote: u32,
        instance: String,
        agent: usize,
        stage: usize,
        choice: u8,
        sponsor: bool,
    },
    Assist {
        instance: String,
        event: u8,
        stage: crate::rescue::Stage,
        choice: usize,
        term: Option<String>,
    },
    Scout {
        instance: String,
        id: usize,
        agent: usize,
        detour: bool,
        #[serde(default)]
        lamp: bool,
        revision: Option<u32>,
        generation: Option<u64>,
    },
    SurveyPolicy {
        instance: String,
        id: usize,
        generation: u64,
        revision: u32,
        priority: u8,
        lamps: bool,
    },
    Report {
        instance: String,
        id: usize,
        answer: u8,
    },
    Direct {
        instance: String,
        id: usize,
        turn: usize,
        order: u8,
    },
    Visit {
        instance: String,
        generation: u64,
        event: u8,
        turn: usize,
        agent: usize,
        port: usize,
        kit: u8,
    },
    Subscribe {
        instance: String,
        day: u64,
        revision: u32,
        choice: usize,
    },
    Priority {
        instance: String,
        day: u64,
        port: usize,
    },
    Build {
        instance: String,
        port: usize,
        kind: usize,
        revision: u32,
    },
    Ban {
        index: usize,
        kind: usize,
        enabled: bool,
        revision: u64,
        generation: u64,
    },
    Mandate {
        instance: String,
        version: u32,
        revision: u32,
        value: bool,
    },
    Notify {
        instance: String,
        id: usize,
        version: u32,
    },
    Letter {
        instance: String,
        id: usize,
        choice: u8,
    },
    Dispatch {
        instance: String,
        serial: u32,
        port: usize,
        agent: usize,
    },
    Recall {
        instance: String,
        serial: u32,
    },
    Maneuver {
        instance: String,
        generation: u64,
        event: u8,
        revision: usize,
        op: u8,
    },
    Respond {
        instance: String,
        revision: u32,
        round: usize,
        play: u8,
    },
    Inherit {
        instance: String,
    },
    Begin(Departure),
    PreviewCrew(Departure),
    Load {
        slot: u8,
        backup: u8,
        #[serde(default)]
        pause: bool,
    },
    ResumePending {
        slot: u8,
        generation: u64,
        token: String,
    },
    Rest {
        index: usize,
        generation: u64,
        revision: u64,
    },
    GiveWord {
        instance: String,
        generation: u64,
        revision: u32,
        courier: usize,
    },
    Decide {
        instance: String,
        revision: u32,
        choice: u8,
        command: String,
    },
    Auto {
        instance: String,
        value: bool,
    },
    Trade {
        instance: String,
        port: usize,
        good: usize,
        person: usize,
        order: u32,
        quote: u32,
    },
    Borrow {
        instance: String,
        revision: u32,
        choice: u8,
    },
    EndLesson { index: usize, revision: u64, generation: u64 },
    Edit {
        #[serde(default)]
        lesson: Option<usize>,
        index: usize,
        persona: Persona,
        revision: u64,
        generation: u64,
    },
    ReturnToPort {
        index: usize,
        port: usize,
        generation: u64,
        revision: u64,
        tick: u64,
        instance: String,
        harvest: u64,
        good: usize,
    },
    PreviewWish {
        index: usize,
        persona: Persona,
        revision: u64,
        generation: u64,
    },
    Speed {
        value: u32,
    },
    New {
        seed: u32,
    },
    Connect {
        key: String,
        limit: u32,
    },
    Disconnect,
    RetrySave { generation: u64, slot: u8 },
    Quit,
}
fn reply(code: u16, mime: &str, data: impl Into<Body>) -> Response<Body> {
    Response::builder()
        .status(code)
        .header("content-type", mime)
        .header("cache-control", "no-store")
        .header("x-frame-options", "DENY")
        .header("x-content-type-options", "nosniff")
        .header("content-security-policy","default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self'; form-action 'none'; frame-ancestors 'none'; base-uri 'none'")
        .body(data.into())
        .unwrap()
}
async fn handle(
    req: Request<Body>,
    state: Shared,
    host: String,
) -> Result<Response<Body>, Infallible> {
    let bad = || reply(400, "text/plain", "Invalid request");
    if req.headers().get("host").and_then(|h| h.to_str().ok()) != Some(&host) {
        return Ok(bad());
    }
    let json_reply = |j: serde_json::Value| reply(200, "application/json", j.to_string());
    Ok(match (req.method(), req.uri().path()) {
        (&Method::GET, "/") => reply(
            200,
            "text/html; charset=utf-8",
            include_str!("../ui/index.html")
                .replace("/* STORY */", include_str!("../ui/story.js"))
                .replace("/* VOYAGE */", include_str!("../ui/voyage.js"))
                .replace("/* LOCALE */", include_str!("../ui/locale.js"))
                .replace("/* STYLE */", include_str!("../ui/voyage.css")),
        ),
        (&Method::GET, "/slots") => json_reply(storage::summary(&state.lock().await.base)),
        (&Method::GET, "/map") => {
            let s = state.lock().await;
            json_reply(json!({"w":W,"h":H,"seed":s.game.map.seed,"tiles":s.game.map.tiles}))
        }
        (&Method::GET, "/achievements") => {
            let s = state.lock().await;
            if !s.saving {
                return Ok(json_reply(json!([])));
            }
            json_reply(json!(s
                .game
                .voyage
                .as_ref()
                .map(Voyage::achievements)
                .unwrap_or_default()))
        }
        (&Method::GET, "/state") => {
            let timing=std::time::Instant::now();
            let s = state.lock().await;
            let wait_us=timing.elapsed().as_micros();
            let g = &s.game;
            let token=format!("{:x}-{:x}-{:x}",s.session,s.changes,g.tick);
            if req.headers().get("x-soulwild-since").is_some_and(|h|h.as_bytes()==token.as_bytes()){
                return Ok(reply(204,"application/json",Body::empty()));
            }
            let mut state = json!({"tick":g.tick,"speed":g.speed,"agents":g.agents,"sites":g.map.sites,"storm":g.storm(),"seed":g.map.seed,"saved":s.saving,"thinking":s.thinking,"model":s.model,"generation":s.generation,
                "cloud":{"active":s.cloud.active(),"limit":s.cloud.limit,"stats":s.cloud.stats,"router":s.cloud.router,"exhausted":s.cloud.exhausted(),"pending":s.cloud.pending(),"budget":cloud::BUDGET},
                "saveFormat":storage::LATEST,"progress":s.progress,"since":s.since,"slot":s.slot,"desktop":std::env::args().any(|a|a=="--desktop"),
                "options":g.voyage.as_ref().map(|v|v.options(g)),
                "tactics":g.voyage.as_ref().and_then(|v|v.tactics_info(g)),
                "rounds":g.voyage.as_ref().and_then(|v|v.rounds_info(g)),
                "post":g.voyage.as_ref().and_then(|v|v.post_info(g)),
                "milestones":g.voyage.as_ref().and_then(Voyage::milestones),
                "recommended":g.voyage.as_ref().filter(|v|v.waiting&&!v.challenging()).map(|v|v.recommendation(g)),
                "council":g.voyage.as_ref().and_then(|v|v.council(g)),
                "crossingTalk":g.voyage.as_ref().and_then(|v|v.crossing_info(g)),
                "wellbeing":g.feelings_info(),
                "field":g.voyage.as_ref().and_then(|v|v.field_info(g)),
                "rescue":g.voyage.as_ref().and_then(|v|v.rescue_info(g)),
                "offers":g.voyage.as_ref().map(|v|v.offers(g)),
                "watch":g.voyage.as_ref().and_then(|v|v.watch_info(g)),
                "guild":g.voyage.as_ref().and_then(|v|v.guild_info(g)),
                "fair":g.voyage.as_ref().and_then(|v|v.fair_info(g)),
                "service":g.voyage.as_ref().and_then(|v|v.service_info(g)),
                "threads":g.voyage.as_ref().map(Voyage::threads),
                "advice":g.voyage.as_ref().filter(|v|v.pledges.is_some()).map(|v|(0..6).map(|id|v.advice(g,id)).collect::<Vec<_>>()),
                "recipes":crate::works::Works::catalog(),
                "climate":crate::climate::almanac(g.map.seed,g.tick,g.voyage.as_ref().and_then(Voyage::weather).is_some()),
                "harvestAllowed":g.agents.iter().map(|a| {
                    let allowed=Mind::allowed_goals(&a.persona);
                    [9,4,5].map(|i| allowed.contains(&AIMS[i]))
                }).collect::<Vec<_>>(),
                "activities":g.agents.iter().map(|a| &a.activities).collect::<Vec<_>>(),
                "onDuty":(0..g.agents.len()).map(|i| s.locked(i)).collect::<Vec<_>>(),
                "bans":g.agents.iter().map(Agent::bans).collect::<Vec<_>>(),
                "prices":g.voyage.as_ref().map(|v|v.ports.iter().map(|p|p.prices()).collect::<Vec<_>>())});
            state["lesson"]=json!(s.lesson);
            state["stormReview"]=json!(g.voyage.as_ref().and_then(Voyage::storm_review));
            state["playSession"]=json!(format!("{:x}",s.session));
            state["outer"]=g.voyage.as_ref().map(|v|v.frontier.info(g)).unwrap_or_default();
            state["saveHold"] = json!(!s.saving);
            state["achievements"] = json!(g
                .voyage
                .as_ref()
                .map(Voyage::achievements)
                .unwrap_or_default());
            state["steam"] = json!(
                crate::steam_account().is_some() && std::env::args().any(|a| a == "--desktop")
            );
            state["villageInfo"] = g
                .voyage
                .as_ref()
                .and_then(|v| v.village_info(g))
                .unwrap_or_default();
            state["merchantAllowed"] = json!(g
                .agents
                .iter()
                .map(|a| Mind::allowed_goals(&a.persona).contains(&"赚钱"))
                .collect::<Vec<_>>());
            state["recoveryOffers"] = g
                .voyage
                .as_ref()
                .and_then(|v| v.recovery_offers(g))
                .unwrap_or_default();
            state["grotto"] = g
                .voyage
                .as_ref()
                .and_then(|v| v.grotto_info(g))
                .unwrap_or_default();
            state["pharmacy"] =
                g.voyage
                    .as_ref()
                    .and_then(|v| {
                        let mut info = v.herb_info(g.tick)?;
                        info["charter"] = json!(v.charter_offer(g));
                        info["reviewable"] = json!([0, 1, 2]
                            .map(|i| v.report(i).and_then(|r| v.review_report(g, i, r.tick))));
                        Some(info)
                    })
                    .unwrap_or_default();
            // Serialize the largest part of the response directly. A Value tree
            // for hundreds of resident biographies dominated the simulation lock.
            #[derive(Serialize)]
            struct Snapshot<'a>{
                voyage: &'a Option<Voyage>,
                #[serde(flatten)]
                rest: serde_json::Value,
            }
            let prepared_us=timing.elapsed().as_micros();
            let body=serde_json::to_vec(&Snapshot{voyage:&g.voyage,rest:state}).expect("state JSON");
            drop(s);
            let mut response=reply(200,"application/json",body);
            let done_us=timing.elapsed().as_micros();
            response.headers_mut().insert("x-soulwild-state",token.parse().unwrap());
            if req.headers().get("x-soulwild-measure").is_some_and(|h|h.as_bytes()==b"1"){
                let steps=format!("{},{},{}",wait_us,prepared_us-wait_us,done_us-prepared_us);
                response.headers_mut().insert("x-soulwild-micros",steps.parse().unwrap());
            }
            response
        }
        (&Method::POST, "/command" | "/cave-study") => {
            let study = req.uri().path() == "/cave-study";
            if req.headers().get("origin").and_then(|h| h.to_str().ok())
                != Some(&format!("http://{host}"))
                || req
                    .headers()
                    .get("content-type")
                    .and_then(|h| h.to_str().ok())
                    != Some("application/json")
                || req.body().size_hint().upper().unwrap_or(u64::MAX) > 10000
            {
                return Ok(bad());
            }
            let Ok(data) = hyper::body::to_bytes(req.into_body()).await else {
                return Ok(bad());
            };
            if study {
                let Ok(q) = serde_json::from_slice::<crate::grotto::Study>(&data) else {
                    return Ok(bad());
                };
                let s = state.lock().await;
                if s.closing || q.generation != s.generation {
                    return Ok(bad());
                }
                return Ok(s
                    .game
                    .voyage
                    .as_ref()
                    .and_then(|v| v.study(&s.game, q))
                    .map(json_reply)
                    .unwrap_or_else(bad));
            }
            let mut s = state.lock().await;
            if s.closing {
                return Ok(bad());
            }
            // A command can change an order, a slot, or a setting without advancing time.
            s.changes+=1;
            let tick = s.game.tick;
            let request = serde_json::from_slice::<Command>(&data);
            // Multiple windows can still have enabled controls when one window
            // reports an I/O error. Reject new actions until a checkpoint succeeds.
            if !s.saving && !matches!(&request, Ok(Command::Quit | Command::RetrySave { .. })) {
                return Ok(bad());
            }
            if s.game.voyage.as_ref().is_some_and(|v| v.diving())
                && !matches!(
                    &request,
                    Ok(Command::Dive { .. }
                        | Command::RetrySave { .. }
                        | Command::Quit
                        | Command::Load { .. }
                        | Command::Disconnect
                        | Command::Speed { value: 0 })
                )
            {
                return Ok(bad());
            }
            match request {
                Ok(Command::Ban {
                    index,
                    kind,
                    enabled,
                    revision,
                    generation,
                }) if index < 3
                    && !s.locked(index)
                    && s.generation == generation
                    && s.game.agents[index].revision == revision =>
                {
                    let mut game = s.game.clone();
                    if !game.agents[index].set_ban(kind, enabled, tick) {
                        return Ok(bad());
                    }
                    if storage::save(&s.file, &game, true).is_err() {
                        s.hold_for_save();
                        return Ok(json_reply(json!({"saved":false})));
                    }
                    s.saving = true;
                    s.game = game;
                    s.progress[index].tracking.interrupt("edit");
                    s.cloud.due[index] = Instant::now();
                    return Ok(json_reply(json!({"saved":true})));
                }
                Ok(Command::Inherit { instance }) => {
                    let Some(v) = s.game.voyage.as_ref().filter(|v| v.id == instance) else {
                        return Ok(bad());
                    };
                    let Some(mut fresh) = v.carry_over(format!("{}-{}", s.slot, storage::stamp()))
                    else {
                        return Ok(bad());
                    };
                    let mut g = Game::new(hash(
                        s.game.map.seed ^ fresh.legacy.as_ref().unwrap().season,
                    ));
                    for (a, old) in g.agents.iter_mut().zip(&s.game.agents) {
                        a.persona = old.persona.clone();
                        a.mind = Mind::fallback(&a.persona);
                    }
                    fresh.living_legacy(v, &g);
                    g.speed = u32::from(fresh.auto);
                    g.schema = storage::LATEST;
                    g.voyage = Some(fresh);
                    let slot = s.slot;
                    let archive = s
                        .file
                        .with_extension(format!("season-{}.json", storage::stamp()));
                    if storage::save(&archive, &s.game, false).is_err() || !s.enter(slot, g) {
                        return Ok(bad());
                    }
                }
                Ok(Command::PreviewCrew(d)) if d.valid() => {
                    drop(s);
                    return Ok(json_reply(d.preview()));
                }
                Ok(Command::Begin(d)) if d.valid() && !storage::slot(&s.base, d.slot).exists() => {
                    let slot = d.slot;
                    let g = d.build(format!("{}-{}", slot, storage::stamp()));
                    if !s.enter(slot, g) {
                        return Ok(bad());
                    }
                }
                Ok(Command::ResumePending {
                    slot,
                    generation,
                    token,
                }) if (1..=3).contains(&slot) && slot != s.slot && generation == s.generation => {
                    let p = storage::slot(&s.base, slot);
                    let Ok((mut g, current)) = storage::candidate(&p) else {
                        return Ok(bad());
                    };
                    if current != token || (p.exists() && storage::preserve(&p).is_err()) {
                        return Ok(bad());
                    }
                    g.speed = 0;
                    if !s.enter(slot, g) {
                        return Ok(bad());
                    }
                }
                Ok(Command::Load { slot, backup, pause }) if slot <= 3 && backup <= 2 => {
                    let p = storage::slot(&s.base, slot);
                    let path = if backup == 0 {
                        p
                    } else {
                        storage::backup(&p, backup)
                    };
                    let Ok(mut g) = storage::read(&path) else {
                        return Ok(bad());
                    };
                    if pause && g.voyage.is_some() {
                        g.speed = 0;
                    }
                    if !s.enter(slot, g) {
                        return Ok(bad());
                    }
                }
                Ok(
                    action @ (Command::Decide { .. }
                    | Command::Enterprise { .. }
                    | Command::Outer { .. }
                    | Command::Dive { .. }
                    | Command::Charter { .. }
                    | Command::Recovery { .. }
                    | Command::GiveWord { .. }
                    | Command::Milestone { .. }
                    | Command::Assist { .. }
                    | Command::Scout { .. }
                    | Command::SurveyPolicy { .. }
                    | Command::RestorePrint { .. }
                    | Command::Report { .. }
                    | Command::Build { .. }
                    | Command::Priority { .. }
                    | Command::Pharmacy { .. }
                    | Command::Subscribe { .. }
                    | Command::HarborService { .. }
                    | Command::Fair { .. }
                    | Command::Visit { .. }
                    | Command::Post { .. }
                    | Command::Direct { .. }
                    | Command::Letter { .. }
                    | Command::Notify { .. }
                    | Command::Mandate { .. }
                    | Command::Dispatch { .. }
                    | Command::Recall { .. }
                    | Command::Respond { .. }
                    | Command::Maneuver { .. }
                    | Command::Auto { .. }
                    | Command::Trade { .. }
                    | Command::Borrow { .. }),
                ) => {
                    let mut g = s.game.clone();
                    let Some(mut v) = g.voyage.take() else {
                        return Ok(bad());
                    };
                    let mut receipt = None;
                    let visit = matches!(
                        action,
                        Command::Visit { .. }
                            | Command::Enterprise { .. }
                            | Command::Outer { .. }
                            | Command::Dive { .. }
                            | Command::Charter { .. }
                            | Command::Recovery { .. }
                            | Command::GiveWord { .. }
                            | Command::Post { .. }
                            | Command::Fair { .. }
                            | Command::HarborService { .. }
                            | Command::Pharmacy { .. }
                    );
                    let accepted = match action {
                        Command::Outer{instance,generation,revision,order} if instance==v.id && generation==s.generation => v.explore_outer(&g,revision,order),
                        Command::Enterprise {
                            instance,
                            generation,
                            order,
                        } if instance == v.id && generation == s.generation => {
                            v.enterprise(&mut g, order)
                        }
                        Command::Dive {
                            instance,
                            generation,
                            order,
                        } if instance == v.id && generation == s.generation => {
                            v.dive_order(&g, order)
                        }
                        Command::Charter {
                            instance,
                            generation,
                            offer,
                        } if instance == v.id && generation == s.generation => {
                            v.hire_launch(&g, offer)
                        }
                        Command::Recovery {
                            instance,
                            generation,
                            revision,
                            plan,
                        } if instance == v.id
                            && generation == s.generation
                            && revision == v.revision =>
                        {
                            v.start_recovery(&g, plan)
                        }
                        Command::Pharmacy {
                            instance,
                            generation,
                            revision,
                            day,
                            order,
                        } if instance == v.id && generation == s.generation => {
                            v.herb_order(&g, day, revision, order)
                        }
                        Command::GiveWord {
                            instance,
                            generation,
                            revision,
                            courier,
                        } if instance == v.id && generation == s.generation => {
                            v.give_word(&g, revision, courier)
                        }
                        Command::HarborService {
                            instance,
                            generation,
                            revision,
                            choice,
                        } if v.id == instance && generation == s.generation => {
                            v.prefer_service(&g, revision, choice)
                        }
                        Command::Fair {
                            instance,
                            generation,
                            offer,
                        } if v.id == instance && generation == s.generation => {
                            v.hold_fair(&mut g, offer)
                        }
                        Command::Post {
                            instance,
                            generation,
                            offer,
                        } if v.id == instance && generation == s.generation => {
                            v.post(&mut g, offer)
                        }
                        Command::Visit {
                            instance,
                            generation,
                            event,
                            turn,
                            agent,
                            port,
                            kit,
                        } if v.id == instance && generation == s.generation => {
                            v.visit(&g, event, turn, agent, port, kit)
                        }
                        Command::RestorePrint {
                            instance,
                            generation,
                            id,
                            revision,
                            op,
                            cell,
                        } if instance == v.id && generation == s.generation => {
                            v.restore_print(&mut g, id, revision, op, cell)
                        }
                        Command::Mandate {
                            instance,
                            version,
                            revision,
                            value,
                        } if v.id == instance => v.set_mandate(version, revision, value),
                        Command::Notify {
                            instance,
                            id,
                            version,
                        } if v.id == instance => v.give_notice(tick, id, version),
                        Command::Subscribe {
                            instance,
                            day,
                            revision,
                            choice,
                        } if instance == v.id => v.subscribe(tick, day, revision, choice),
                        Command::Direct {
                            instance,
                            id,
                            turn,
                            order,
                        } if instance == v.id => v.direct(&mut g, id, turn, order, false),
                        Command::Milestone {
                            quote,
                            instance,
                            agent,
                            stage,
                            choice,
                            sponsor,
                        } if instance == v.id => {
                            v.milestone(&mut g, agent, stage, choice, sponsor, quote)
                        }
                        Command::Assist {
                            instance,
                            event,
                            stage,
                            choice,
                            term,
                        } if instance == v.id
                            && (stage != crate::rescue::Stage::Signal
                                || choice >= 3
                                || v.distress().is_some_and(|r| {
                                    Some(v.terms(&g, r, choice)) == term.as_deref()
                                })) =>
                        {
                            v.assist(&mut g, event, stage, choice)
                        }
                        Command::SurveyPolicy {
                            instance,
                            id,
                            generation,
                            revision,
                            priority,
                            lamps,
                        } if instance == v.id && generation == s.generation => {
                            v.set_strategy(id, revision, priority, lamps)
                        }
                        Command::Scout {
                            instance,
                            id,
                            agent,
                            detour,
                            lamp,
                            revision,
                            generation,
                        } if instance == v.id
                            && match (generation, revision) {
                                (Some(epoch), Some(rev)) => {
                                    epoch == s.generation
                                        && rev
                                            == v.journal
                                                .as_ref()
                                                .and_then(|b| b.strategy.as_ref())
                                                .map_or(0, |s| s.revision)
                                }
                                (None, None) => {
                                    !lamp
                                        && v.journal.as_ref().is_some_and(|b| b.strategy.is_none())
                                }
                                _ => false,
                            } =>
                        {
                            if lamp {
                                v.scout(&mut g, id, agent, detour, true)
                            } else {
                                v.field_send(&mut g, id, agent, detour)
                            }
                        }
                        Command::Report {
                            instance,
                            id,
                            answer,
                        } if instance == v.id => v.field_answer(&mut g, id, answer),
                        Command::Priority {
                            instance,
                            day,
                            port,
                        } if v.id == instance => v.priority(tick, day, port),
                        Command::Build {
                            instance,
                            port,
                            kind,
                            revision,
                        } if v.id == instance => v.commission(tick, port, kind, revision),
                        Command::Letter {
                            instance,
                            id,
                            choice,
                        } if v.id == instance => v.correspond(&mut g, id, choice),
                        Command::Dispatch {
                            instance,
                            serial,
                            port,
                            agent,
                        } if v.id == instance => v.dispatch(&mut g, serial, port, agent),
                        Command::Recall { instance, serial } if v.id == instance => {
                            v.recall_delivery(&mut g, serial)
                        }
                        Command::Maneuver {
                            instance,
                            generation,
                            event,
                            revision,
                            op,
                        } if instance == v.id && generation == s.generation && event == v.event => {
                            v.maneuver(&mut g, revision, op)
                        }
                        Command::Respond {
                            instance,
                            revision,
                            round,
                            play,
                        } if v.id == instance && v.revision == revision => {
                            v.respond(&mut g, round, play)
                        }
                        Command::Decide {
                            instance,
                            revision,
                            choice,
                            command,
                        } if v.id == instance && !command.starts_with("auto-") => {
                            let result = v.resolve(&mut g, revision, choice, command);
                            receipt = v.history.get(revision as usize).cloned();
                            result
                        }
                        Command::Auto { instance, value }
                            if v.id == instance && !v.tactical_active() =>
                        {
                            v.auto = value;
                            if value && g.speed == 0 {
                                g.speed = v.speed;
                            }
                            if v.blocked() {
                                v.speed = g.speed.max(1);
                                g.speed = 0;
                            }
                            true
                        }
                        Command::Trade {
                            instance,
                            port,
                            good,
                            person,
                            order,
                            quote,
                        } if v.id == instance && order == v.supplies => {
                            v.trade(port, good, person, quote)
                        }
                        Command::Borrow {
                            instance,
                            revision,
                            choice,
                        } if v.id == instance && revision == v.revision => v.borrow(choice),
                        _ => false,
                    };
                    if !accepted {
                        return Ok(bad());
                    }
                    g.voyage = Some(v);
                    if let Err(e) = storage::save(&s.file, &g, true) {
                        eprintln!("Campaign save failed at step {}: {e}", g.tick);
                        s.hold_for_save();
                        return Ok(json_reply(json!({"saved":false})));
                    }
                    if g.voyage.as_ref().is_some_and(|v|v.auto){s.lesson=None;}
                    if receipt.is_some() || visit {
                        s.generation += 1;
                    }
                    for (i, a) in g.agents.iter().enumerate() {
                        let extra = a.decisions.saturating_sub(s.game.agents[i].decisions);
                        s.progress[i].special += extra;
                    }
                    s.game = g;
                    s.saving = true;
                    return Ok(json_reply(
                        json!({"saved":true,"receipt":receipt,"fleet":s.game.voyage.as_ref().unwrap().fleet}),
                    ));
                }
                Ok(Command::Connect { key, limit }) => {
                    if s.cloud.active()
                        || s.thinking.is_some()
                        || limit <= s.cloud.stats.calls
                        || !s.cloud.configure(key, limit)
                    {
                        return Ok(bad());
                    }
                    s.switch();
                }
                Ok(Command::Disconnect) => {
                    s.cloud.stop();
                    s.switch();
                }
                Ok(Command::RetrySave { generation, slot })
                    if !s.saving && generation == s.generation && slot == s.slot =>
                {
                    s.game.speed = 0;
                    s.save();
                    return Ok(json_reply(json!({"saved":s.saving})));
                }
                Ok(Command::Quit) => {
                    s.save();
                    if s.saving {
                        s.closing = true;
                        s.shutdown.notify_one();
                    }
                    return Ok(json_reply(json!({"saved":s.saving})));
                }
                Ok(Command::Speed { value })
                    if [0, 1, 3, 8].contains(&value)
                        && !s
                            .game
                            .voyage
                            .as_ref()
                            .is_some_and(|v| v.blocked() && value > 0) =>
                {
                    s.game.speed = value;
                    let started=Instant::now();
                    s.save();
                    return Ok(json_reply(json!({"saved":s.saving,"speed":s.game.speed,
                        "playSession":format!("{:x}",s.session),"tick":s.game.tick,
                        "saveMicros":started.elapsed().as_micros()})));
                }
                Ok(Command::Rest {
                    index,
                    generation,
                    revision,
                }) if generation == s.generation => {
                    let mut game = s.game.clone();
                    if !game.request_break(index, revision) {
                        return Ok(bad());
                    }
                    if storage::save(&s.file, &game, true).is_err() {
                        s.hold_for_save();
                        return Ok(json_reply(json!({"saved":false})));
                    }
                    s.game = game;
                    s.saving = true;
                    return Ok(json_reply(json!({"saved":true})));
                }
                Ok(Command::ReturnToPort { index, port, generation, revision, tick, instance, harvest, good })
                    if s.generation == generation && s.game.tick == tick && s.game.speed == 0
                        && s.game.voyage.as_ref().is_some_and(|v| v.id == instance && v.living.is_some() && !v.auto)
                        && s.game.agents.get(index).is_some_and(|a| a.revision == revision)
                        && !s.locked(index) =>
                {
                    let mut game = s.game.clone();
                    if !game.return_to_port(index, port, harvest, good) {
                        return Ok(bad());
                    }
                    if storage::save(&s.file, &game, true).is_err() {
                        s.hold_for_save();
                        return Ok(json_reply(json!({"saved":false})));
                    }
                    s.game = game;
                    s.generation += 1;
                    s.lesson=Some((index,revision,3,tick+360));
                    return Ok(json_reply(json!({"saved":true})));
                }
                Ok(Command::PreviewWish {
                    index,
                    persona,
                    revision,
                    generation,
                }) if index < s.game.agents.len()
                    && !s.locked(index)
                    && persona.valid()
                    && generation == s.generation
                    && revision == s.game.agents[index].revision =>
                {
                    return Ok(json_reply(
                        s.game.agents[index].wish_preview(persona, &s.game),
                    ));
                }
                Ok(Command::EndLesson {index, revision, generation})
                    if s.generation==generation && s.lesson.is_some_and(|(i,r,_,_)|i==index&&r==revision) =>
                {
                    s.lesson=None;
                    return Ok(json_reply(json!({"saved":true})));
                }
                Ok(Command::Edit {
                    lesson,
                    index,
                    persona,
                    revision,
                    generation,
                }) if index < s.game.agents.len()
                    && !s.locked(index)
                    && persona.valid()
                    && generation == s.generation
                    && revision == s.game.agents[index].revision =>
                {
                    let mut game = s.game.clone();
                    if lesson.is_some_and(|job|job>=3||game.speed!=0||
                        !game.voyage.as_ref().is_some_and(|v|!v.auto&&v.living.is_some()&&v.event<=6)) {
                        return Ok(bad());
                    }
                    game.agents[index].change(persona, tick);
                    if storage::save(&s.file, &game, true).is_err() {
                        s.hold_for_save();
                        return Ok(json_reply(json!({"saved":false})));
                    }
                    s.game = game;
                    if let Some(job)=lesson {
                        s.lesson=Some((index,revision+1,job,tick+360));
                    } else if s.lesson.is_some_and(|(i,_,_,_)|i==index) { s.lesson=None; }
                    s.progress[index].tracking.interrupt("edit");
                    s.cloud.due[index] = Instant::now();
                    s.saving = true;
                    return Ok(json_reply(json!({"saved":true})));
                }
                Ok(Command::New { seed }) if s.slot == 0 => {
                    let mut fresh = Game::new(seed);
                    for (a, old) in fresh.agents.iter_mut().zip(&s.game.agents) {
                        *a = Agent::new(old.persona.clone(), a.pos);
                        a.id = old.id;
                    }
                    s.game = fresh;
                    s.since = 0;
                    s.progress.fill(Progress::default());
                    s.cloud.due.fill(Instant::now());
                    s.generation += 1;
                }
                _ => return Ok(bad()),
            }
            s.save();
            json_reply(json!({"saved":s.saving}))
        }
        _ => reply(404, "text/plain", "Not found"),
    })
}
pub async fn run(port: u16, file: PathBuf, brain_port: Option<u16>) {
    let mut game = if file.exists() {
        storage::recover(&file).expect("Unreadable save, preserved")
    } else {
        Game::new(741)
    };
    if std::env::args().any(|a| a == "--desktop") {
        game.speed = 0
    }
    for a in &mut game.agents {
        a.next_thought = 0;
        if a.mind.model {
            let mut fallback = Mind::fallback(&a.persona);
            fallback.align(&a.persona, a.decisions);
            if a.mind.aim != fallback.aim || a.mind.nature != fallback.nature {
                a.cancel();
            }
            a.mind = fallback;
        }
    }
    let shutdown = Arc::new(Notify::new());
    let mut cloud = cloud::Cloud::new(game.agents.len());
    if std::env::args().any(|v| v == "--openrouter") {
        let key = std::env::var("OPENROUTER_API_KEY").unwrap_or_default();
        std::env::remove_var("OPENROUTER_API_KEY");
        if !key.starts_with("sk-or-") || !cloud.configure(key, 90) {
            eprintln!("OpenRouter key unavailable");
            return;
        }
    }
    let mut since = game.tick;
    let mut progress = vec![
        Progress {
            last: game.tick,
            ..Default::default()
        };
        game.agents.len()
    ];
    if cloud.active() && std::env::args().any(|v| v == "--resume-trial") {
        #[derive(Deserialize)]
        struct Checkpoint {
            stats: cloud::Stats,
            #[serde(default)]
            limit:Option<u32>,
            since: u64,
            tick: u64,
            progress: Vec<Progress>,
        }
        let Some(checkpoint)=fs::read(file.with_extension("trial.json")).ok()
            .and_then(|bytes|serde_json::from_slice::<Checkpoint>(&bytes).ok()) else{
                eprintln!("Unavailable trial checkpoint. No request sent.");
                return;
            };
        let limit=checkpoint.limit.unwrap_or(90);
        if checkpoint.tick!=game.tick || checkpoint.progress.len()!=game.agents.len()
            || !(1..=3000).contains(&limit) || checkpoint.since>game.tick
            || checkpoint.progress.iter().any(|p|p.last>game.tick)
            || !cloud.restore(checkpoint.stats) {
            eprintln!("Invalid trial accounting. No request sent.");
            return;
        }
        cloud.limit=limit.min(cloud.limit);
        since = checkpoint.since;
        progress = checkpoint.progress;
        for p in &mut progress {
            p.tracking.interrupt("reload");
        }
    }
    let shared = Arc::new(Mutex::new(State {
        session:storage::stamp(),
        lesson:None,
        changes:0,
        cloud,
        since,
        progress,
        game,
        base: file.clone(),
        slot: 0,
        file,
        generation: 0,
        saving: true,
        thinking: None,
        model: brain_port.is_some(),
        closing: false,
        shutdown: shutdown.clone(),
    }));
    let addr = ([127, 0, 0, 1], port).into();
    let Ok(server) = Server::try_bind(&addr) else {
        eprintln!("Cannot listen at http://{addr}/. Check for an existing game.");
        return;
    };
    shared.lock().await.save();
    tokio::spawn(simulate(shared.clone()));
    tokio::spawn(plan_loop(shared.clone(), brain_port));
    println!("Soulwild http://{addr}/");
    server
        .serve(make_service_fn(move |_| {
            let s = shared.clone();
            async move {
                Ok::<_, Infallible>(service_fn(move |r| handle(r, s.clone(), addr.to_string())))
            }
        }))
        .with_graceful_shutdown(shutdown.notified())
        .await
        .unwrap()
}

#[cfg(test)]
pub(crate) fn full_campaign(seed:u32,difficulty:u8)->Game{
    let settings=Departure{
        seed,difficulty,slot:1,auto:true,expeditions:true,delegate_letters:true,survey_priority:1,
        livelihoods:true,villages:true,society:true,roles:Some([0,1,2]),personas:vec![]
    };
    assert!(settings.valid());
    settings.build("campaign-benchmark".into())
}
