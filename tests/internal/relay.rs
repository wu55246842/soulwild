use super::*;
use crate::{
    agents::{TurnKey, View},
    calling::Calling,
    storage,
};
fn pair() -> (Game, Voyage) {
    let mut g = Game::new(741);
    g.schema = storage::LATEST;
    g.speed = 1;
    g.tick = 10;
    let mut v = Voyage::new("relay".into(), true, 1);
    v.harbors = Some(Default::default());
    v.ports[4].stock[2] = 0;
    v.ports[4].patients = 2;
    v.check_message(0, 4, 10);
    v.observe_herbs(0, &g.agents[0], 4, 10, 0);
    g.tick = 30;
    g.agents[0].pos = g.map.landmark(1, "village").pos;
    v.check_message(0, 0, 30);
    (g, v)
}
fn reload(g: &Game, v: &Voyage) -> Game {
    let mut saved = g.clone();
    saved.voyage = Some(v.clone());
    storage::decode(&serde_json::to_vec(&saved).unwrap()).unwrap()
}
#[test]
fn trust_decides_the_route_and_verification_is_once_before_gifts() {
    let (mut g, mut v) = pair();
    g.agents[1].pos = g.agents[0].pos;
    g.agents[1].bag.herb = 3;
    let old = reload(&g, &v);
    let stale = TurnKey::issue(&old, 1, 0);
    let unaffected = TurnKey::issue(&old, 2, 0);
    v.check_message(1, 0, g.tick);
    let mut doubt = v.clone();
    doubt.people[1].trust[0] = -1;
    doubt.exchange_notes(&g);
    assert_eq!(doubt.message(1).unwrap().choice, Choice::Doubt);
    assert_eq!(doubt.message_target(1, g.tick), None);
    v.exchange_notes(&g);
    let m = v.message(1).unwrap();
    assert!(m.direct);
    assert_eq!(m.choice, Choice::Help);
    assert_eq!(v.message_target(1, g.tick), Some(4));
    assert_eq!(
        g.agents[1].planned_site(&g.map, g.tick, Some(&v)),
        Some(g.map.landmark(5, "village").id)
    );
    let loaded = reload(&g, &v);
    assert!(!stale.accepts(&loaded, 1, 0));
    assert!(unaffected.accepts(&loaded, 2, 0));
    for regional in [true, false] {
        assert!(View::build(&loaded, 1, 0, regional)
            .observation
            .contains("当面转告"));
        assert!(!View::build(&loaded, 2, 0, regional)
            .observation
            .contains("当面转告"));
    }
    let mut trip = loaded;
    for _ in 0..220 {
        trip.step();
        if trip
            .voyage
            .as_ref()
            .unwrap()
            .message(1)
            .unwrap()
            .check
            .is_some()
        {
            break;
        }
    }
    let mut arrived = trip.voyage.take().unwrap();
    let c = arrived.message(1).unwrap().check.unwrap();
    assert_eq!((c.stock, c.queue, c.delta), (0, 2, 2));
    assert_eq!(arrived.ports[4].stock[2], 3);
    assert_eq!(arrived.people[1].trust[0], 2);
    arrived.check_message(1, 4, trip.tick);
    assert_eq!(arrived.people[1].trust[0], 2);
    reload(&trip, &arrived);
    g.tick = 60;
    v.ports[4].stock[2] = 12;
    v.check_message(1, 4, g.tick);
    assert_eq!(v.message(1).unwrap().check.unwrap().delta, 0);
    assert_eq!(v.message_target(1, g.tick), None);
}
#[test]
fn board_is_local_expires_and_cannot_override_newer_observations() {
    let (mut g, mut v) = pair();
    v.exchange_notes(&g);
    g.agents[0].pos = g.map.landmark(2, "village").pos;
    g.tick = 40;
    v.check_message(2, 4, g.tick);
    v.exchange_notes(&g);
    g.tick = 50;
    for i in [1, 2] {
        g.agents[i].pos = g.map.landmark(1, "village").pos;
        v.check_message(i, 0, g.tick);
    }
    let mut forbidden = g.clone();
    forbidden.agents[1].persona.prompt = "绝不助人".into();
    let mut refused = v.clone();
    refused.exchange_notes(&forbidden);
    assert_eq!(refused.message(1).unwrap().choice, Choice::Refuse);
    assert_eq!(refused.message_target(1, 50), None);
    v.exchange_notes(&g);
    assert!(v.message(2).is_none());
    assert!(!v.message(1).unwrap().direct);
    let saved = serde_json::to_value(reload(&g, &v)).unwrap();
    for (field, bad) in [
        ("source", 1),
        ("via", 5),
        ("tick", 51),
        ("posted", 51),
        ("port", 6),
    ] {
        let mut b = saved.clone();
        b["voyage"]["harbors"]["relay"]["inbox"][1]["note"][field] = bad.into();
        assert!(storage::decode(&serde_json::to_vec(&b).unwrap()).is_err());
    }
    g.tick = 120;
    v.check_message(1, 1, g.tick);
    v.exchange_notes(&g);
    assert!(v
        .harbors
        .as_ref()
        .unwrap()
        .relay
        .as_ref()
        .unwrap()
        .board
        .iter()
        .all(Option::is_none));
    assert_eq!(v.message_target(1, 250), None);
    g.tick = 370;
    v.expire_reports(g.tick);
    v.exchange_notes(&g);
    assert!(v.message(1).unwrap().expired);
    reload(&g, &v);
}
#[test]
fn verified_tips_build_trust_for_a_later_decision() {
    let (mut g, mut v) = pair();
    v.people[1].trust[0] = -1;
    v.check_message(1, 0, 30);
    v.exchange_notes(&g);
    assert_eq!(v.message(1).unwrap().choice, Choice::Doubt);
    v.check_message(1, 4, 60);
    assert_eq!(v.people[1].trust[0], 1);
    v.check_message(1, 3, 375);
    g.tick = 381;
    v.expire_reports(g.tick);
    v.check_message(0, 4, g.tick);
    v.observe_herbs(0, &g.agents[0], 4, g.tick, 0);
    v.exchange_notes(&g);
    let note = v.harbors.as_ref().unwrap().relay.as_ref().unwrap().underway[0].unwrap();
    assert_eq!(note.via, 3);
    g.tick = note.posted;
    v.check_message(1, 3, g.tick);
    v.exchange_notes(&g);
    assert_eq!(v.message(1).unwrap().choice, Choice::Help);
    assert_eq!(v.message_target(1, g.tick), Some(4));
    g.tick = 621;
    v.expire_reports(g.tick);
    v.exchange_notes(&g);
    assert_eq!(v.message_target(1, g.tick), None);
    assert!(v.recall(1).contains("不再据此改道"));
    reload(&g, &v);
}
#[test]
fn sealed_copy_is_invisible_before_the_route_finishes() {
    let (mut g, mut v) = pair();
    g.tick = 10;
    v.harbors.as_mut().unwrap().relay = None;
    v.check_message(0, 4, g.tick);
    v.exchange_notes(&g);
    let note = v.harbors.as_ref().unwrap().relay.as_ref().unwrap().underway[0].unwrap();
    assert!(note.courier && note.posted > 10 && note.via == 1);
    g.tick = note.posted - 1;
    g.agents[1].pos = g.map.landmark(2, "village").pos;
    v.check_message(1, 1, g.tick);
    v.exchange_notes(&g);
    assert!(v.message(1).is_none());
    let mut save = serde_json::to_value(reload(&g, &v)).unwrap();
    save["voyage"]["harbors"]["relay"]["underway"][0]["posted"] = (note.posted + 1).into();
    assert!(storage::decode(&serde_json::to_vec(&save).unwrap()).is_err());
    g.tick += 1;
    v.check_message(1, 1, g.tick);
    v.exchange_notes(&g);
    assert_eq!(v.message(1).unwrap().note, note);
    assert!(v.recall(1).contains("跨港邮笺"));
    assert!(!v.recall(2).contains("跨港邮笺"));
    reload(&g, &v);
}
#[test]
fn natural_exchanges() {
    let mut total = 0;
    for seed in [741, 49283, 0, 19] {
        let mut g = Game::new(seed);
        g.schema = storage::LATEST;
        let mut v = Voyage::new("relay".into(), true, 1);
        v.journal = Some(Default::default());
        v.rescues = Some(vec![]);
        v.callings = Some([0, 1, 2].map(Calling::new));
        v.harbors = Some(Default::default());
        v.alerts = Some(vec![]);
        v.guild = Some(Default::default());
        v.pledges = Some(crate::pledges::Pledges {
            delegate: true,
            ..Default::default()
        });
        g.voyage = Some(v);
        let (mut read, mut helped, mut checked) = (0, 0, 0);
        for _ in 0..5200 {
            g.step();
            let v = g.voyage.as_ref().unwrap();
            for i in 0..3 {
                if let Some(m) = v.message(i) {
                    if m.read == g.tick {
                        read += 1;
                        helped += usize::from(m.choice == Choice::Help);
                    }
                    if m.check.is_some_and(|c| c.tick == g.tick) {
                        checked += 1;
                    }
                }
            }
            if g.tick % 360 == 0 {
                reload(&g, v);
            }
        }
        println!("seed={seed} heard={read} willing={helped} checked={checked}");
        total += read;
    }
    assert!(total > 0);
}
