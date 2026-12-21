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
