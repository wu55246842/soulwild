//! Accelerated world-time stress only. No sleep, network, UI or user profiles.
use crate::{calling::Calling, sim::Game, storage, voyage::Voyage};
use serde_json::{json, Value};
const INTERVAL: u64 = 25000;
const ROUNDS: u64 = 66;
fn episode(seed: u32, mode: u8) -> Value {
    let mut g = Game::new(seed);
    let mut v = Voyage::new("longevity".into(), true, mode);
    v.pledges = Some(Default::default());
    v.guild = Some(Default::default());
    v.harbors = Some(Default::default());
    v.alerts = Some(vec![]);
    v.callings = Some([0, 1, 2].map(Calling::new));
    v.journal = Some(Default::default());
    v.rescues = Some(vec![]);
    g.voyage = Some(v);
    g.schema = storage::LATEST;
    let mut checkpoints = vec![];
    let mut finished = 0;
    let mut last = [0; 3];
    let mut gaps = [0; 3];
    let mut peaks = [0; 3];
    let mut minimum = [u32::MAX; 5];
    let mut maximum = [0; 5];
    let mut max_stock = 0;
    let mut days = 0;
    let mut cash_empty = [0; 5];
    let mut herb_empty = [0; 5];
    let mut food_empty = [0; 5];
    let mut empty_ticks = [0u64; 5];
    let mut empty_streak = [0u64; 5];
    let mut worst_streak = [0u64; 5];
    let mut waiting = [0; 5];
    let mut missing_all = [0; 2];
    let mut max_same_site = [0; 3];
    let mut last_site = [None; 3];
    let mut repetition = [0; 3];
    for t in 1..=INTERVAL * ROUNDS {
        g.step();
        assert_eq!(g.tick, t);
        if finished == 0 && g.voyage.as_ref().unwrap().ending.is_some() {
            assert!(g.voyage.as_mut().unwrap().subscribe(t, t / 360, 0, 1));
        }
        let v = g.voyage.as_ref().unwrap();
        if finished == 0 && v.ending.is_some() {
            finished = t;
            g.speed = 8;
            assert_eq!(v.history.len(), 24);
            assert_eq!(v.alerts.as_ref().unwrap().len(), 5);
            assert!(v
                .callings
                .as_ref()
                .unwrap()
                .iter()
                .all(|c| c.story.len() == 3));
        }
        for (i, a) in g.agents.iter().enumerate() {
            if let Some(id) = a.last_action {
                if last_site[i] == Some(id) {
                    repetition[i] += 1
                } else {
                    repetition[i] = 1;
                }
                max_same_site[i] = max_same_site[i].max(repetition[i]);
                last_site[i] = Some(id);
                gaps[i] = gaps[i].max(t - last[i]);
                last[i] = t;
                peaks[i] =
                    peaks[i].max(a.bag.food + a.bag.ore + a.bag.wood + a.bag.relic + a.bag.herb);
            }
            assert!(
                a.log.len() <= 40 && a.history.len() <= 90 && a.visited.len() <= g.map.sites.len()
            );
            assert!(a.hp > 0);
        }
        if finished > 0 {
            for (i, p) in v.ports.iter().enumerate() {
                if p.stock[0] == 0 {
                    empty_ticks[i] += 1;
                    empty_streak[i] += 1;
                    worst_streak[i] = worst_streak[i].max(empty_streak[i]);
                } else {
                    empty_streak[i] = 0;
                }
            }
        }
        if t % 360 == 0 && finished > 0 {
            days += 1;
            for (i, p) in v.ports.iter().enumerate() {
                cash_empty[i] += u32::from(p.cash == 0);
                herb_empty[i] += u32::from(p.stock[2] == 0);
                food_empty[i] += u32::from(p.stock[0] == 0);
                waiting[i] += u32::from(p.patients >= 10);
                for k in 0..5 {
                    minimum[k] = minimum[k].min(p.quote[k]);
                    maximum[k] = maximum[k].max(p.quote[k]);
                    max_stock = max_stock.max(p.stock[k]);
                }
            }
            for (k, item) in [0, 2].into_iter().enumerate() {
                missing_all[k] += u32::from(v.ports.iter().all(|p| p.stock[item] == 0));
            }
        }
        if t % INTERVAL == 0 {
            let bytes = serde_json::to_vec(&g).unwrap();
            let mut loaded = storage::decode(&bytes).unwrap();
            assert!(serde_json::to_vec(&loaded).unwrap() == bytes);
            let mut control = g.clone();
            for _ in 0..180 {
                loaded.step();
                control.step();
            }
            assert!(serde_json::to_vec(&loaded).unwrap() == serde_json::to_vec(&control).unwrap());
            checkpoints.push(json!({"tick":t,"bytes":bytes.len(),"jobs":v.jobs,
                "cash":v.ledger.gold,"food":v.ledger.food,"herbs":v.ledger.herb,
                "bags":g.agents.iter().map(|a|a.bag.gold).collect::<Vec<_>>(),
                "decisions":g.agents.iter().map(|a|a.decisions).collect::<Vec<_>>()}));
        }
    }
    assert!(finished > 0 && days > 4400);
    let h = g.voyage.as_ref().unwrap().harbors.as_ref().unwrap();
    json!({"seed":seed,"difficulty":mode,"steps":g.tick,"endingStep":finished,"simulatedDaysAfterEnding":days,
        "maxGap":gaps,"lastAction":last,"peakBag":peaks,"maxRepeatSite":max_same_site,
        "priceLow":minimum,"priceHigh":maximum,"maxStock":max_stock,"noCashAfterDaily":cash_empty,
        "noHerbsAfterDaily":herb_empty,"noFoodAfterDaily":food_empty,"allPortsEmptyAfterDaily":missing_all,
        "queueAtCapAfterDaily":waiting,"checkpoints":checkpoints,"emptyTicks":empty_ticks,"worstStreak":worst_streak,
        "guild":g.voyage.as_ref().unwrap().guild,"catch":h.catch,"shipped":h.shipped,"held":h.held,"delivered":h.staff.iter().map(|w|w.received).collect::<Vec<_>>(),
        "afloat":h.sailings.iter().map(|s|s.qty).sum::<u32>()})
}
fn busy_ports(seed: u32, difficulty: u8) -> Value {
    let mut g = Game::new(seed);
    let mut v = Voyage::new("full-capacity".into(), true, difficulty);
    v.pledges = Some(Default::default());
    v.guild = Some(Default::default());
    v.harbors = Some(Default::default());
    v.alerts = Some(vec![]);
    v.callings = Some([0, 1, 2].map(Calling::new));
    v.rescues = Some(vec![]);
    v.journal = Some(Default::default());
    g.voyage = Some(v);
    g.schema = storage::LATEST;
    while g.voyage.as_ref().unwrap().event != 25 {
        g.step();
        assert!(g.tick < 8000);
    }
    let begin = g.tick;
    let v = g.voyage.as_mut().unwrap();
    assert!(v.subscribe(begin, begin / 360, 0, 1));
    for (i, w) in v.works.iter_mut().enumerate() {
        w.buildings = [Some(begin); 4];
        v.ports[i].stock = [0; 5];
        v.ports[i].cash = 0;
        v.ports[i].clinic = true;
        v.ports[i].route = true;
    }
    for a in &mut g.agents {
        a.bag.food = 0;
    }
    v.ledger.food = 0;
    let h = v.harbors.as_mut().unwrap();
    for s in h.sailings.drain(..) {
        h.shipped -= u64::from(s.qty);
    }
    let mut first = [None; 5];
    let mut empty = [0; 5];
    let mut days = 0;
    let mut stalled = [[0; 3]; 5];
    let mut prev = [[0; 4]; 5];
    g.speed = 1;
    for dt in 1..=90000 {
        g.step();
        let v = g.voyage.as_ref().unwrap();
        for (i, p) in v.ports.iter().enumerate() {
            if p.stock[0] > 0 && first[i].is_none() {
                first[i] = Some(dt);
            }
            if g.tick % 360 == 0 {
                if dt > 3600 {
                    for (q, kind) in [0, 1, 3].into_iter().enumerate() {
                        stalled[i][q] += u32::from(v.works[i].output[kind] == prev[i][kind]);
                    }
                    empty[i] += u32::from(p.stock[0] == 0);
                }
                prev[i] = v.works[i].output;
            }
        }
        if dt > 3600 && g.tick % 360 == 0 {
            days += 1;
        }
        if dt % 5000 == 0 {
            g = storage::decode(&serde_json::to_vec(&g).unwrap()).unwrap();
        }
    }
    json!({"seed":seed,"difficulty":difficulty,"steps":90000,"daysAfterWarmup":days,"firstFood":first,
      "noFoodAfterDaily":empty,"missedProduction":stalled,"output":prev,"guild":g.voyage.as_ref().unwrap().guild,"stores":g.voyage.as_ref().unwrap().ledger})
}
pub fn capacity() -> Vec<Value> {
    [(741, 1), (49283, 2), (0, 0)]
        .into_iter()
        .map(|(seed, d)| busy_ports(seed, d))
        .collect()
}
pub fn audit() -> Value {
    let runs: Vec<_> = [(741, 1), (49283, 2), (0, 0)]
        .into_iter()
        .map(|(seed, mode)| episode(seed, mode))
        .collect();
    json!({"worldStepsPerRun":INTERVAL*ROUNDS,"runs":runs,"capacity":capacity(),"continuationSteps":180,"wallClockSoak":false,"diskWritesTested":false,"cloudCalls":0})
}
