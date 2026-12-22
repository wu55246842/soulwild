use super::*;
use crate::{agents::View, rescue::Stage, storage};
fn save(g: &Game) -> Game {
    let bytes = serde_json::to_vec(g).unwrap();
    storage::decode(&bytes).unwrap_or_else(|_| panic!("rejected E{} at {}", v(g).event, g.tick))
}
fn v(g: &Game) -> &Voyage {
    g.voyage.as_ref().unwrap()
}
fn advance(g: &mut Game, stop: impl Fn(&Voyage) -> bool) {
    for _ in 0..6500 {
        if stop(v(g)) {
            return;
        }
        g.step();
    }
    panic!("stalled E{}", v(g).event)
}
fn decide(g: &mut Game, c: u8) {
    let mut trip = g.voyage.take().unwrap();
    let rev = trip.revision;
    if !trip.allowed(c, g) {
        trip.borrow(c);
    }
    assert!(trip.resolve(g, rev, c, format!("crew-{rev}")));
    g.voyage = Some(trip);
    *g = save(g);
}
fn start() -> Game {
    let mut g = Game::new(741);
    let mut trip = Voyage::new("crossing".into(), true, 0);
    trip.journal = Some(Default::default());
    trip.rescues = Some(vec![]);
    g.voyage = Some(trip);
    g.schema = storage::LATEST;
    advance(&mut g, |v| v.event == 6 && v.waiting);
    g.voyage.as_mut().unwrap().auto = false;
    g.speed = 0;
    save(&g)
}
fn sign(g: &mut Game, i: usize) {
    let mut trip = g.voyage.take().unwrap();
    assert!(trip.give_word(g, 5, i));
    assert!(!trip.give_word(g, 5, 3 - i));
    g.voyage = Some(trip);
    *g = save(g);
}
fn ship(g: &mut Game, c: u8) {
    decide(g, 1);
    advance(g, |v| v.waiting);
    assert_eq!(v(g).event, 7);
    decide(g, c);
    advance(g, |v| v.waiting);
    *g = save(g);
}
#[test]
fn storm_opinions_and_local_actions_settle_once() {
    let mut base = start();
    base.voyage.as_mut().unwrap().harbors = Some(Default::default());
    decide(&mut base, 1);
    advance(&mut base, |v| v.event == 7 && v.waiting);
    let trip = base.voyage.as_mut().unwrap();
    trip.ports[1].stock[2] = 12;
    trip.ports[0].stock[1] = 12;
    trip.ports[1].patients = 2;
    let base = save(&base);
    let mut no_spare = base.clone();
    no_spare.voyage.as_mut().unwrap().boats = 0;
    let x = v(&no_spare).storm_preview(&no_spare).unwrap();
    assert_ne!(x.voices[1].plan, x.voices[2].plan);
    no_spare.voyage.as_mut().unwrap().people[0].trust[1] = 7;
    assert_eq!(
        v(&no_spare).storm_preview(&no_spare).unwrap().voices[0].plan,
        0
    );
    for c in 0..4 {
        let mut g = base.clone();
        let preview = v(&g).storm_preview(&g).unwrap();
        let before = serde_json::to_vec(&g).unwrap();
        let _ = v(&g).crossing_info(&g);
        assert_eq!(serde_json::to_vec(&g).unwrap(), before);
        decide(&mut g, c);
        assert_eq!(v(&g).storm_log.as_ref(), Some(&preview));
        advance(&mut g, |v| v.fleet.as_ref().unwrap().on_time.is_some());
        assert_eq!(g.tick, preview.deadline);
        g = save(&g);
        let tr = v(&g);
        let on = tr.fleet.as_ref().unwrap().on_time.unwrap();
        let r = tr.storm_log.as_ref().unwrap().result.as_ref().unwrap();
        assert_eq!(r.used, on.map(|ok| !ok));
        assert_eq!(r.stock[0] - u32::from(r.used[0]), tr.ports[1].stock[2]);
        assert_eq!(r.stock[1] - u32::from(r.used[1]), tr.ports[0].stock[1]);
        assert_eq!(r.waiting - u32::from(r.used[0]), tr.ports[1].patients);
        assert_eq!(tr.temporary_marker(g.tick + 179), !on[1]);
        assert!(!tr.temporary_marker(g.tick + 180));
        if !on[1] {
            assert!(!tr.ports[0].route);
            assert_eq!(tr.passage(0, g.tick), tr.risk(0, g.tick));
            assert!(tr.passage(0, g.tick + 180));
            assert!(!tr.recall(1).contains("临时浮标"));
        }
        if !on[0] {
            assert!(!tr.recall(2).contains("先救治了一人"));
        }
        let mut replay = g.voyage.take().unwrap();
        let settled = serde_json::to_vec(&replay).unwrap();
        replay.settle_shore(on);
        assert!(replay.resolve(&mut g, 6, c, "crew-6".into()));
        assert_eq!(serde_json::to_vec(&replay).unwrap(), settled);
        g.voyage = Some(replay);
        let raw = serde_json::to_value(&g).unwrap();
        for path in [
            "/voyage/storm_log/result/used/0",
            "/voyage/storm_log/voices/1/plan",
            "/voyage/storm_log/deadline",
        ] {
            let mut bad = raw.clone();
            *bad.pointer_mut(path).unwrap() = if path.ends_with("/0") {
                json!(on[0])
            } else {
                json!(9)
            };
            assert!(storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err());
        }
        advance(&mut g, |v| v.waiting);
        save(&g);
    }
}
#[test]
fn no_emergency_supplies_without_stock_or_consent() {
    for c in [0, 1] {
        let mut g = start();
        g.voyage.as_mut().unwrap().harbors = Some(Default::default());
        decide(&mut g, 1);
        advance(&mut g, |v| v.waiting);
        let i = if c == 1 { 1 } else { 2 };
        g.agents[i].persona.prompt = "绝不助人".into();
        let mut tr = g.voyage.take().unwrap();
        tr.ports[1].stock[2] = 9;
        tr.ports[0].stock[1] = 9;
        let mut log = tr.storm_preview(&g).unwrap();
        assert!(!log.voices[i].willing);
        let on = [c == 0, c == 1];
        tr.storm_log = Some(log.clone());
        tr.settle_shore(on);
        assert_eq!(tr.storm_log.unwrap().result.unwrap().used, [false; 2]);
        log.voices[i].willing = true;
        tr.storm_log = Some(log);
        tr.ports[1].stock[2] = 0;
        tr.ports[0].stock[1] = 0;
        tr.settle_shore(on);
        assert_eq!(tr.storm_log.unwrap().result.unwrap().used, [false; 2]);
    }
}
#[test]
fn optional_and_private() {
    let mut g = start();
    assert!(v(&g).word.is_none());
    let mut trip = g.voyage.take().unwrap();
    for i in [0, 3, usize::MAX] {
        assert!(!trip.give_word(&g, 5, i));
    }
    assert!(!trip.give_word(&g, 4, 1));
    trip.auto = true;
    assert!(!trip.give_word(&g, 5, 1));
    trip.auto = false;
    g.voyage = Some(trip);
    sign(&mut g, 1);
    for regional in [false, true] {
        for i in 0..3 {
            assert_eq!(
                View::build(&g, i, 0, regional)
                    .observation
                    .contains("E06 领队答应"),
                i != 2
            );
        }
    }
    let mut bad = serde_json::to_value(&g).unwrap();
    bad["voyage"]["word"]["courier"] = 4.into();
    assert!(storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err());
    decide(&mut g, 0);
    advance(&mut g, |v| v.waiting);
    let mut trip = g.voyage.take().unwrap();
    assert!(!trip.give_word(&g, 6, 1));
    assert_eq!(trip.crossing_pick(&g), 3);
    trip.boats = 0;
    let plan = trip.crossing_pick(&g);
    assert_eq!(trip.boat_plan(plan, g.tick).winner, 0);
}

#[test]
fn four_sailings_two_promises_settle_once() {
    let base = start();
    let mut rows = vec![];
    for i in 1..=2 {
        for c in 0..4 {
            let mut g = save(&base);
            sign(&mut g, i);
            decide(&mut g, 1);
            advance(&mut g, |v| v.waiting);
            let before = v(&g).people[i].trust[0];
            let ledger = v(&g).ledger.clone();
            let expected = v(&g).options(&g)[c as usize]["crossing"]["on_time"][i - 1]
                .as_bool()
                .unwrap();
            assert_eq!(ledger, v(&g).ledger);
            decide(&mut g, c);
            for _ in 0..89 {
                g.step();
            }
            g = save(&g);
            assert_eq!(v(&g).kept_word(), None);
            assert_eq!(v(&g).people[i].trust[0], before);
            g.step();
            g = save(&g);
            let change = if expected { 6 } else { -6 };
            assert_eq!(v(&g).kept_word(), Some(expected));
            assert_eq!(v(&g).people[i].trust[0], before + change);
            let mut bad = serde_json::to_value(&g).unwrap();
            bad["voyage"]["word"]["deadline"] = 1.into();
            assert!(storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err());
            let cutoff = g.tick;
            advance(&mut g, |v| v.waiting);
            g = save(&g);
            assert_eq!(v(&g).people[i].trust[0], before + change);
            assert!(v(&g).word_memory(3 - i).is_none());
            assert_eq!(v(&g).word_memory(i), v(&g).word_memory(0));
            rows.push(
                json!({"courier":i,"route":c,"cutoff":cutoff,"before":before,"after":before+change,
                "kept":expected,"fleet":v(&g).fleet}),
            );
        }
    }
    if std::env::var_os("SW_CROSSING_REPORT").is_some() {
        std::fs::write("routes.json", serde_json::to_vec_pretty(&rows).unwrap()).unwrap();
    }
}
#[test]
fn breach_allows_a_real_rescue_not_a_free_pardon() {
    let mut g = start();
    sign(&mut g, 1);
    ship(&mut g, 1);
    assert_eq!(v(&g).kept_word(), Some(false));
    decide(&mut g, 1);
    advance(&mut g, |v| v.rescue_wait());
    let mut trip = g.voyage.take().unwrap();
    let r = trip.distress().unwrap();
    assert_eq!(r.scout, 1);
    assert_eq!(trip.terms(&g, r, 0), "amends");
    let soul = g.agents[0].persona.soul.clone();
    g.agents[0].persona.soul = "never help".into();
    assert_eq!(trip.terms(&g, r, 0), "belief");
    assert!(!trip.assist(&mut g, 8, Stage::Signal, 0));
    g.agents[0].persona.soul = soul;
    let food = trip.ledger.food;
    assert!(trip.assist(&mut g, 8, Stage::Signal, 0));
    assert_eq!(trip.ledger.food, food);
    g.voyage = Some(trip);
    advance(&mut g, |v| v.rescue_wait());
    assert_eq!(v(&g).mended(), None);
    let mut trip = g.voyage.take().unwrap();
    assert!(trip.assist(&mut g, 8, Stage::Triage, 1));
    g.voyage = Some(trip);
    advance(&mut g, |v| v.distress().is_none());
    g = save(&g);
    assert_eq!(v(&g).mended(), Some(g.tick));
    assert_eq!(v(&g).kept_word(), Some(false));
    g.voyage.as_mut().unwrap().auto = true;
    advance(&mut g, |v| v.ending.is_some());
    g = save(&g);
    let council = v(&g).council(&g).unwrap();
    for (i, voice) in council.voices.iter().enumerate() {
        assert_eq!(voice.reasons.iter().any(|r| r.kind == "reconciled"), i != 2);
        assert!(!voice.reasons.iter().any(|r| r.kind == "broken"));
    }
}
#[test]
fn kept_word_volunteers_and_refusal_wins() {
    let mut g = start();
    sign(&mut g, 2);
    ship(&mut g, 3);
    decide(&mut g, 0);
    advance(&mut g, |v| v.rescue_wait());
    let r = v(&g).distress().unwrap();
    assert_eq!(r.scout, 0);
    assert_eq!(v(&g).terms(&g, r, 2), "grateful");
    g.agents[2].hp = 30;
    assert_eq!(v(&g).terms(&g, v(&g).distress().unwrap(), 2), "injured");
}

#[test]
fn storm_review_freezes_the_original_vote_and_matches_each_departure() {
    let mut base = start();
    base.voyage.as_mut().unwrap().harbors = Some(Default::default());
    sign(&mut base, 2);
    decide(&mut base, 1);
    advance(&mut base, |v| v.event == 7 && v.waiting);
    assert_eq!(v(&base).storm_review(), None);
    let routes = v(&base).options(&base);
    for c in 0..=3 {
        let mut game = base.clone();
        decide(&mut game, c);
        assert_eq!(v(&game).storm_review(), None);
        advance(&mut game, |v| v.fleet.as_ref().unwrap().on_time.is_some());
        let mut game = save(&game);
        let encoded = serde_json::to_vec(&game).unwrap();
        let trip = v(&game);
        let review = trip.storm_review().unwrap();
        for (index, arrival) in review.iter().enumerate() {
            assert_eq!(serde_json::json!(arrival), routes[index]["crossing"]["eta"]);
        }
        let f = trip.fleet.as_ref().unwrap();
        assert_eq!(review[c as usize].unwrap(), f.eta);
        assert_eq!(trip.kept_word(), Some(f.on_time.unwrap()[1]));
        assert_eq!(serde_json::to_vec(&game).unwrap(), encoded);
        let trip = game.voyage.as_mut().unwrap();
        trip.people[1].favor[2] = 1 - trip.people[1].favor[2].min(1);
        trip.boats = 0;
        assert_eq!(trip.storm_review().unwrap(), review);
    }
    base.voyage.as_mut().unwrap().boats = 0;
    decide(&mut base, 0);
    advance(&mut base, |v| v.fleet.as_ref().unwrap().on_time.is_some());
    let mut saved = save(&base);
    saved.voyage.as_mut().unwrap().boats = 1;
    assert_eq!(v(&saved).storm_review().unwrap()[3], None);
}
