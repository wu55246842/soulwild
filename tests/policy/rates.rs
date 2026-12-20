//! Prospective after-season spending. No production commands, saves or requests.
use crate::{calling::Calling, sim::Game, storage, voyage::Voyage};
use serde_json::{json, Value};

fn world(seed: u32, d: u8, emergency: bool) -> Game {
    let mut g = Game::new(seed);
    let mut v = Voyage::new("winter".into(), true, d);
    v.harbors = Some(Default::default());
    v.alerts = Some(vec![]);
    v.callings = Some([0, 1, 2].map(Calling::new));
    v.journal = Some(Default::default());
    v.rescues = Some(vec![]);
    g.voyage = Some(v);
    g.schema = storage::LATEST;
    while g.voyage.as_ref().unwrap().ending.is_none() {
        g.step();
        assert!(g.tick < 8000);
    }
    if emergency {
        let v = g.voyage.as_mut().unwrap();
        for (k, p) in v.ports.iter_mut().enumerate() {
            p.stock = [0; 5];
            p.cash = 0;
            p.clinic = true;
            p.route = true;
            v.works[k].buildings = [Some(g.tick); 4];
        }
        for a in &mut g.agents {
            a.bag.food = 0;
            a.bag.gold = 0;
        }
        v.ledger.food = 0;
        v.ledger.gold = 0;
        v.ledger.herb = 0;
        let h = v.harbors.as_mut().unwrap();
        for s in h.sailings.drain(..) {
            h.shipped -= u64::from(s.qty);
        }
    }
    g.speed = 1;
    g
}
fn assets(g: &Game) -> [u32; 6] {
    let v = g.voyage.as_ref().unwrap();
    [
        v.ledger.gold,
        v.ledger.food,
        v.ledger.herb,
        g.agents[0].bag.gold,
        g.agents[1].bag.gold,
        g.agents[2].bag.gold,
    ]
}
const RESERVE: [u32; 6] = [90, 24, 12, 48, 48, 48];
fn run(mut g: Game, policy: usize) -> Value {
    let begin = g.tick;
    let mut paid = [0u64; 6];
    let mut recovery = [None; 5];
    let mut empty = [0; 5];
    let mut samples = vec![];
    let mut peak = [0; 6];
    let mut last = [begin; 3];
    let mut gap = 0;
    let jobs = g.voyage.as_ref().unwrap().jobs;
    for t in 1..=216000 {
        g.step();
        for (i, a) in g.agents.iter().enumerate() {
            if a.last_action.is_some() {
                last[i] = g.tick;
            }
            gap = gap.max(g.tick - last[i]);
            assert!(a.hp > 0);
        }
        for (k, p) in g.voyage.as_ref().unwrap().ports.iter().enumerate() {
            if p.stock[0] > 0 && recovery[k].is_none() {
                recovery[k] = Some(t);
            }
            if t > 3600 && p.stock[0] == 0 {
                empty[k] += 1;
            }
        }
        if g.tick % 360 == 0 {
            let before = assets(&g);
            let mut spend = [0; 6];
            for k in 0..6 {
                let available = before[k].saturating_sub(RESERVE[k]);
                spend[k] = match policy {
                    0 => 0,
                    1 => available.min([20, 2, 2, 36, 36, 36][k]),
                    2 => available.div_ceil([4, 3, 3, 4, 4, 4][k]),
                    _ => unreachable!(),
                };
                paid[k] += u64::from(spend[k]);
            }
            let ledger = &mut g.voyage.as_mut().unwrap().ledger;
            ledger.gold -= spend[0];
            ledger.food -= spend[1];
            ledger.herb -= spend[2];
            for (i, a) in g.agents.iter_mut().enumerate() {
                a.bag.gold -= spend[i + 3];
            }
            let after = assets(&g);
            for k in 0..6 {
                assert_eq!(before[k], after[k] + spend[k]);
                assert!(after[k] >= RESERVE[k].min(before[k]));
                if t > 36000 {
                    peak[k] = peak[k].max(after[k]);
                }
            }
        }
        if t % 36000 == 0 {
            samples.push(assets(&g));
            let bytes = serde_json::to_vec(&g).unwrap();
            g = storage::decode(&bytes).unwrap();
            assert_eq!(bytes, serde_json::to_vec(&g).unwrap());
        }
    }
    assert!(gap < 900 && recovery.iter().flatten().count() == 5);
    json!({"policy":policy,"elapsed":g.tick-begin,"spent":paid,"samples":samples,
        "dailyPeakAfter100Days":peak,"firstFood":recovery,"emptyStepsAfterWarmup":empty,
        "jobs":g.voyage.unwrap().jobs-jobs,"maxIdle":gap})
}
pub fn study() -> Value {
    let mut rows = vec![];
    for (seed, d) in [(741, 1), (49283, 2), (0, 0)] {
        for emergency in [false, true] {
            let g = world(seed, d, emergency);
            let variants: Vec<_> = (0..3).map(|k| run(g.clone(), k)).collect();
            rows.push(json!({"seed":seed,"difficulty":d,"emergency":emergency,"start":assets(&g),"variants":variants}));
        }
    }
    json!({"mode":"experimental debit only, no rewards or game changes","steps":3888000,"paidCalls":0,"reserves":RESERVE,"rows":rows})
}
