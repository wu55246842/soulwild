use crate::{brain, cloud, sim::*, world::*};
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

#[derive(Serialize, Default, Clone)]
struct Progress {
    actions: u64,
    last: u64,
    max_gap: u64,
    kinds: std::collections::BTreeMap<String, u64>,
}
struct State {
    cloud: cloud::Cloud,
    progress: Vec<Progress>,
    since: u64,
    game: Game,
    generation: u64,
    saving: bool,
    thinking: Option<usize>,
    file: PathBuf,
    model: bool,
    shutdown: Arc<Notify>,
    closing: bool,
}
type Shared = Arc<Mutex<State>>;
impl State {
    fn switch(&mut self) {
        self.generation += 1;
        for a in &mut self.game.agents {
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
    fn step(&mut self) {
        let before = self
            .game
            .agents
            .iter()
            .map(|a| a.decisions)
            .collect::<Vec<_>>();
        self.game.step();
        for (i, a) in self.game.agents.iter().enumerate() {
            if before[i] != a.decisions {
                let p = &mut self.progress[i];
                p.actions += 1;
                p.max_gap = p.max_gap.max(self.game.tick - p.last);
                p.last = self.game.tick;
                if let Some(site) = self.game.map.sites.iter().find(|s| s.pos == a.pos) {
                    *p.kinds.entry(site.kind.clone()).or_default() += 1;
                }
            }
        }
    }
    fn save(&mut self) {
        let temp = self.file.with_extension("tmp");
        let result = fs::write(&temp, serde_json::to_vec(&self.game).unwrap())
            .and_then(|_| fs::rename(&temp, &self.file));
        if let Err(e) = &result {
            eprintln!("Save error: {e}")
        }
        self.saving = result.is_ok()
    }
}
async fn simulate(state: Shared) {
    let mut timer = tokio::time::interval(Duration::from_millis(420));
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        timer.tick().await;
        let mut s = state.lock().await;
        if s.closing {
            return;
        }
        for _ in 0..s.game.speed {
            s.step();
            if s.game.tick % 12 == 0 {
                s.save()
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
                .filter(|(_, a)| a.next_thought <= tick)
                .min_by_key(|(_, a)| a.next_thought)
                .map(|(i, _)| i)
        } else {
            None
        };
        let Some(i) = candidate else { continue };
        let a = &s.game.agents[i];
        let (generation, revision, obs) = (s.generation, a.revision, brain::observation(a));
        s.thinking = Some(i);
        let result = if online {
            let request = s.cloud.request(i, obs);
            let start = Instant::now();
            drop(s);
            let response = cloud::send(request).await;
            s = state.lock().await;
            let live = s.generation == generation;
            let mind = s.cloud.finish(response, start, live);
            if live && !s.cloud.active() {
                s.switch();
            }
            mind
        } else {
            drop(s);
            let m = brain::think(port.unwrap(), obs).await;
            s = state.lock().await;
            m
        };
        if s.closing {
            return;
        }
        s.thinking = None;
        if s.generation != generation {
            continue;
        }
        let tick = s.game.tick;
        let a = &mut s.game.agents[i];
        if a.revision != revision {
            continue;
        }
        if let Some(mut mind) = result {
            mind.align(&a.persona, a.decisions);
            if a.mind.aim != mind.aim || a.mind.nature != mind.nature {
                a.note(tick, format!("新的打算 · {} / {}", mind.nature, mind.aim));
                a.cancel();
            }
            a.mind = mind;
            a.next_thought = tick + 150;
        } else {
            if !online {
                a.mind.model = false;
            }
            a.next_thought = tick + 28;
        }
        s.save();
    }
}
#[derive(Deserialize)]
#[serde(tag = "action")]
enum Command {
    Edit { index: usize, persona: Persona },
    Speed { value: u32 },
    New { seed: u32 },
    Connect { key: String, limit: u32 },
    Disconnect,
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
            include_str!("../ui/index.html"),
        ),
        (&Method::GET, "/map") => {
            let s = state.lock().await;
            json_reply(json!({"w":W,"h":H,"seed":s.game.map.seed,"tiles":s.game.map.tiles}))
        }
        (&Method::GET, "/state") => {
            let s = state.lock().await;
            let g = &s.game;
            json_reply(
                json!({"tick":g.tick,"speed":g.speed,"agents":g.agents,"sites":g.map.sites,"storm":g.storm(),"seed":g.map.seed,"saved":s.saving,"thinking":s.thinking,"model":s.model,"generation":s.generation,
                "cloud":{"active":s.cloud.active(),"limit":s.cloud.limit,"stats":s.cloud.stats},
                "progress":s.progress,"since":s.since}),
            )
        }
        (&Method::POST, "/command") => {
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
            let mut s = state.lock().await;
            if s.closing {
                return Ok(bad());
            }
            let tick = s.game.tick;
            match serde_json::from_slice(&data) {
                Ok(Command::Connect { key, limit }) => {
                    if limit <= s.cloud.stats.calls || !s.cloud.configure(key, limit) {
                        return Ok(bad());
                    }
                    s.switch();
                }
                Ok(Command::Disconnect) => {
                    s.cloud.stop();
                    s.switch();
                }
                Ok(Command::Quit) => {
                    s.save();
                    if s.saving {
                        s.closing = true;
                        s.shutdown.notify_one();
                    }
                    return Ok(json_reply(json!({"saved":s.saving})));
                }
                Ok(Command::Speed { value }) if [0, 1, 3, 8].contains(&value) => {
                    s.game.speed = value
                }
                Ok(Command::Edit { index, persona })
                    if index < s.game.agents.len() && persona.valid() =>
                {
                    s.game.agents[index].change(persona, tick);
                    s.cloud.due[index] = Instant::now();
                }
                Ok(Command::New { seed }) => {
                    let mut fresh = Game::new(seed);
                    for (a, old) in fresh.agents.iter_mut().zip(&s.game.agents) {
                        *a = Agent::new(old.persona.clone(), a.pos)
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
        serde_json::from_slice::<Game>(&fs::read(&file).expect("Cannot read save"))
            .expect("Unreadable save, preserved")
    } else {
        Game::new(741)
    };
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
    let shared = Arc::new(Mutex::new(State {
        cloud: cloud::Cloud::new(game.agents.len()),
        since: game.tick,
        progress: vec![
            Progress {
                last: game.tick,
                ..Default::default()
            };
            game.agents.len()
        ],
        game,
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
