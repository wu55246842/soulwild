//! Scripted offline answers only. Never execute a request.
use crate::{agents::View, cloud::Cloud, sim::Game, voyage::Voyage};
use serde_json::{json, Value};
use std::time::{Duration, Instant};
fn prepare(limit: u32) -> Cloud {
    let mut c = Cloud::new(3);
    assert!(c.configure(["sk-or-", "offline-fixture"].concat(), limit));
    c
}
fn answer(cost: f64, island: u8) -> Value {
    json!({"choices":[{"message":{"content":json!({"nature":"仁慈","aim":"助人","island":island}).to_string()}}],
        "usage":{"prompt_tokens":140,"completion_tokens":10,"cost":cost}})
}
fn simulate(seed: u32, mode: usize) -> Value {
    let mut g = Game::new(seed);
    g.schema = crate::storage::LATEST;
    let mut v = Voyage::new("self-test".into(), true, 1);
    v.harbors = Some(Default::default());
    v.guild = Some(Default::default());
    v.pledges = Some(Default::default());
    v.alerts = Some(vec![]);
    v.callings = Some([0, 1, 2].map(crate::calling::Calling::new));
    v.journal = Some(Default::default());
    v.rescues = Some(vec![]);
    g.voyage = Some(v);
    let mut c = prepare(if mode == 5 { 1 } else { 90 });
    let mut travelers = vec![];
    let mut dropped = 0;
    let mut step = 0;
    let mut backoff = vec![];
    while g.voyage.as_ref().unwrap().ending.is_none() {
        if mode != 0 && step % 20 == 0 {
            let now = Instant::now();
            if let Some(i) = c.next(now + Duration::from_secs(step)) {
                let view = View::build(&g, i, 1, true);
                travelers.push(i);
                let req = c.request(i, view.observation).build().unwrap();
                let body = req.body().unwrap().as_bytes().unwrap();
                assert!(!String::from_utf8_lossy(body).contains("offline-fixture"));
                drop(req);
                let result = match mode {
                    1 => Err("网络错误或超时".to_owned()),
                    2 => Err("HTTP 429".to_owned()),
                    3 => Err("HTTP 401".to_owned()),
                    4 => Ok(answer(0.00002, 6)),
                    5 => Ok(answer(0.00002, 2)),
                    6 => Ok(answer(0.049, 2)),
                    7 => Ok(json!({"choices":[]})),
                    _ => unreachable!(),
                };
                let stale = matches!(mode, 5 | 6);
                let decision = c.finish(result, now, !stale);
                if decision.is_some() {
                    assert!(stale && !view.key.accepts(&g, i, 2));
                    dropped += 1;
                }
                if matches!(mode, 1 | 2 | 4 | 7) && c.active() {
                    assert!(c.next(Instant::now()).is_none());
                    backoff.push(c.retry.duration_since(now).as_secs());
                }
            }
        }
        g.step();
        step += 1;
        assert!(g.tick < 8000);
    }
    assert_eq!(c.stats.calls, [0, 3, 3, 1, 3, 1, 1, 3][mode]);
    assert_eq!(c.stats.success, dropped);
    assert_eq!(c.stats.success + c.stats.failures, c.stats.calls);
    if matches!(mode, 1 | 2 | 3 | 7) {
        assert_eq!(c.stats.missing_usage, c.stats.calls);
        assert_eq!(c.stats.unpriced, c.stats.calls);
    }
    if matches!(mode, 1 | 2 | 4 | 7) {
        assert_eq!(backoff, [30, 60]);
    }
    if mode == 6 {
        assert!(c.exhausted());
    }
    if mode != 0 {
        assert!(c
            .next(Instant::now() + Duration::from_secs(99999))
            .is_none());
    }
    let v = g.voyage.as_ref().unwrap();
    assert_eq!(v.history.len(), 24);
    json!({"seed":seed,"scenario":(["offline","timeout","rate_limit","rejected","invalid_island","request_limit","cost_reserve","malformed"][mode]),
        "built":c.stats.calls,"staleDropped":dropped,"failures":c.stats.failures,"unpriced":c.stats.unpriced,"backoffSeconds":backoff,
        "scheduled":travelers,"syntheticUsage":c.stats.input+c.stats.output,"simulatedCost":c.stats.usd,
        "events":v.history.len(),"ending":v.ending,"tick":g.tick,"jobs":v.jobs,"ledger":v.ledger})
}
pub fn main() {
    let mut list = vec![];
    for seed in [741, 49283, 0, u32::MAX] {
        let reference = simulate(seed, 0);
        for scenario in 0..8 {
            let row = simulate(seed, scenario);
            for key in ["tick", "events", "ending", "jobs", "ledger"] {
                assert_eq!(row[key], reference[key]);
            }
            list.push(row);
        }
    }
    println!("{}", json!(list));
}
