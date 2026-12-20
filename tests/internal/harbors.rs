use crate::{harbors::Harbors, sim::Game, storage, voyage::Voyage};
fn init() -> (Game, Voyage) {
    let mut g = Game::new(741);
    g.schema = storage::LATEST;
    let mut v = Voyage::new("grain".into(), false, 1);
    v.harbors = Some(Default::default());
    (g, v)
}
#[test]
fn storm_priority_lands_only_once() {
    let (mut g, mut v) = init();
    assert!(!v.priority(0, 1, 2) && !v.priority(0, 0, 0) && !v.priority(30, 0, 1));
    assert!(v.priority(0, 0, 4));
    assert!(!v.priority(12, 0, 1));
    let mut h = v.harbors.take().unwrap();
    for t in 1..=150 {
        h.advance(
            &mut v.ports,
            &mut g.map,
            t,
            true,
            [false, false, false, false, true],
            None,
        );
    }
    assert_eq!(h.held, 2);
    assert_eq!(h.shipped, 5);
    assert_eq!(h.sailings[0].to, 4);
    assert_eq!(v.ports[0].stock[0], 25);
    assert_eq!(v.ports[4].stock[0], 30);
    v.harbors = Some(h);
    g.tick = 150;
    g.voyage = Some(v);
    let data = serde_json::to_vec(&g).unwrap();
    let mut saved = storage::decode(&data).unwrap();
    let mut bad = serde_json::to_value(&g).unwrap();
    for (field, corrupt) in [
        ("qty", serde_json::json!(4)),
        ("pos", serde_json::json!(99999)),
        ("path", serde_json::json!([11, 17])),
    ] {
        bad["voyage"]["harbors"]["sailings"][0][field] = corrupt;
        assert!(storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err());
        bad = serde_json::to_value(&g).unwrap();
    }
    for w in [&mut saved, &mut g] {
        for t in 151..=600 {
            w.tick = t;
            let v = w.voyage.as_mut().unwrap();
            let h = v.harbors.as_mut().unwrap();
            h.advance(&mut v.ports, &mut w.map, t, false, [false; 5], None);
        }
        let v = w.voyage.as_ref().unwrap();
        let h = v.harbors.as_ref().unwrap();
        assert_eq!(v.ports[4].stock[0], 35);
        assert_eq!(h.staff[4].received, 5);
        assert!(h.sailings.is_empty());
    }
    assert_eq!(
        serde_json::to_vec(&g).unwrap(),
        serde_json::to_vec(&saved).unwrap()
    );
}
#[test]
fn five_workers_provide_timed_support() {
    let (mut g, mut v) = init();
    let mut h = Harbors::default();
    for k in 0..5 {
        h.introduce(k, 1, 1);
    }
    v.ports[1].patients = 3;
    v.ports[4].stock[0] = 0;
    v.ports[4].route = false;
    let mut plain = h.clone();
    plain.staff[3].until = 0;
    plain.staff[4].until = 0;
    let mut slow = v.ports.clone();
    for t in 1..=360 {
        h.advance(
            &mut v.ports,
            &mut g.map,
            t,
            true,
            [false, false, false, false, true],
            None,
        );
        plain.advance(
            &mut slow,
            &mut g.map,
            t,
            true,
            [false, false, false, false, true],
            None,
        );
    }
    assert_eq!(h.held, 0);
    assert!(h.staff[4].last_drop.unwrap() < plain.staff[4].last_drop.unwrap_or(u64::MAX));
    assert_eq!(v.ports[1].stock[2], 11);
    assert_eq!(v.ports[1].patients, 2);
    assert_eq!(v.ports[2].stock[3], 9);
    assert_eq!(g.map.landmark(3, "tower").ready, 720);
    h.advance(
        &mut v.ports,
        &mut g.map,
        1080,
        true,
        [false, false, false, false, true],
        None,
    );
    assert_eq!(v.ports[1].stock[2], 11);
    assert_eq!(v.ports[2].stock[3], 9);
}
#[test]
fn raised_supply_does_not_duplicate_food() {
    let (mut g, mut v) = init();
    let t = 360;
    g.tick = t;
    let fish = if g.storm() { 2 } else { 4 };
    v.works[3].buildings = [Some(300); 4];
    v.ports[3].stock[0] = 0;
    v.harbor_step(&mut g);
    v.industry(&mut g);
    let h = v.harbors.as_ref().unwrap();
    assert_eq!(h.staff[3].fish, fish);
    assert_eq!(u64::from(v.ports[3].stock[0]) + v.ports[3].spent[0], fish);
    assert_eq!(v.ledger.food, 10);
    assert_eq!(v.ports[3].spent[0], fish.min(3));
}
#[test]
fn only_completed_jobs_create_relationships() {
    let (mut g, mut v) = init();
    assert!(v.dispatch(&mut g, 0, 1, 0));
    assert!(v.recall_delivery(&mut g, 1));
    assert!(v.harbors.as_ref().unwrap().staff[1].last.is_none());
    assert!(v.dispatch(&mut g, 1, 1, 2));
    while v.contracts.current.is_some() {
        g.tick += 1;
        v.courier(&mut g, false);
        assert!(g.tick < 400);
    }
    let h = v.harbors.as_ref().unwrap();
    assert_eq!(h.staff[1].met, [0, 0, 1]);
    assert_eq!(h.staff[1].until, g.tick + 720);
    assert!(h.valid(&v, &g));
    assert!(!v.recall_delivery(&mut g, 2));
}
#[test]
fn next_boat_favors_smallest_stock_and_respects_home_reserve() {
    let (mut g, mut v) = init();
    let mut h = v.harbors.take().unwrap();
    v.ports[0].stock[0] = 10;
    v.ports[2].stock[0] = 10;
    v.ports[3].stock[0] = 9;
    h.advance(&mut v.ports, &mut g.map, 30, false, [false; 5], None);
    assert_eq!(h.sailings[0].to, 3);
    assert_eq!(h.shipped, 2);
    assert_eq!(v.ports[0].stock[0], 8);
    h.advance(&mut v.ports, &mut g.map, 90, false, [false; 5], None);
    assert_eq!(h.shipped, 2);
}
