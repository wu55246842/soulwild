use crate::{sim::Game, storage, voyage::Voyage, watch::START};
fn open(seed: u32, d: u8) -> (Game, Voyage) {
    let mut g = Game::new(seed);
    let mut v = Voyage::new("watch".into(), false, d);
    v.alerts = Some(vec![]);
    v.harbors = Some(Default::default());
    for (e, c) in [(1, 1), (2, 1), (3, 0)] {
        g.tick += 100;
        v.waiting = true;
        assert!(v.resolve(&mut g, e - 1, c, format!("test-{e}")));
    }
    (g, v)
}
#[test]
fn reload_steps_and_reject_bad_input() {
    let (mut g, mut v) = open(741, 1);
    assert!(v.blocked());
    let stock = v.ports[0].stock[1];
    for (id, t, p) in [
        (1, 0, 26),
        (0, 1, 26),
        (0, 0, 14),
        (0, 0, 9),
        (0, 0, 30),
        (0, 0, 255),
    ] {
        assert!(!v.direct(&mut g, id, t, p, false));
    }
    assert!(v.direct(&mut g, 0, 0, 26, false));
    assert!(!v.direct(&mut g, 0, 0, 26, false));
    assert!(!v.direct(&mut g, 0, 1, 26, false));
    assert_eq!(v.ports[0].stock[1], stock - 2);
    let plan = v.watch_info(&g).unwrap()["plans"][1].clone();
    let path = plan["path"].as_array().unwrap();
    for (n, o) in path.iter().enumerate() {
        g.voyage = Some(v);
        let bytes = serde_json::to_vec(&g).unwrap();
        let old = g.tick;
        g.step();
        assert_eq!(old, g.tick);
        g = storage::decode(&bytes).unwrap();
        v = g.voyage.take().unwrap();
        let order = o.as_u64().unwrap() as u8;
        assert!(v.direct(&mut g, 0, n + 1, order, false));
        assert!(!v.direct(&mut g, 0, n + 1, order, false));
    }
    let r = v.alerts.as_ref().unwrap().first().unwrap();
    assert_eq!(r.secured, plan["flags"].as_u64().unwrap() as u8);
    assert!(!v.blocked());
    assert!(g.speed > 0);
    assert!(r.closed.is_some());
    g.voyage = Some(v);
    let clean = serde_json::to_value(&g).unwrap();
    assert!(storage::decode(&serde_json::to_vec(&clean).unwrap()).is_ok());
    for (field, value) in [
        ("moves", serde_json::json!([26, 26])),
        ("id", serde_json::json!(55)),
        ("secured", serde_json::json!(9)),
        ("advisor", serde_json::json!(99)),
        ("closed", serde_json::json!(null)),
    ] {
        let mut bad = clean.clone();
        bad["voyage"]["alerts"][0][field] = value;
        assert!(storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
}
#[test]
fn withdrawal_and_auto_rescue_are_recoverable() {
    let (mut g, mut v) = open(741, 2);
    v.ports[0].stock[1] = 1;
    assert!(!v.direct(&mut g, 0, 0, 26, false));
    let before = v.ports[0].patients;
    assert!(v.direct(&mut g, 0, 0, 25, false));
    assert_eq!(before + 1, v.ports[0].patients);
    assert!(v.passage(4, g.tick + 719));
    assert!(!v.passage(4, g.tick + 720));
    assert!(!v.direct(&mut g, 0, 0, 25, false));
    let (mut g, mut v) = open(741, 2);
    let mut n = 0;
    while v.watch().is_some() && v.watch_info(&g).unwrap()["plans"][0].is_object() {
        let p = if n % 2 == 0 { 15 } else { 10 };
        assert!(v.direct(&mut g, 0, n, p, false));
        n += 1;
    }
    if v.watch().is_some() {
        assert!(!v.direct(&mut g, 0, n, 27, false));
        v.auto = true;
        g.tick += 20;
        v.auto_watch(&mut g);
    }
    assert!(v.watch().is_none() && v.risk(0, g.tick));
}
#[test]
fn missed_protection_affects_only_local_stock_and_expires() {
    for id in 1..=4 {
        let (mut g, mut v) = open(0, 2);
        v.alerts = Some(vec![]);
        for &e in &START[..=id] {
            v.begin_watch(&mut g, e);
            let k = v.watch().unwrap().id;
            assert!(v.direct(&mut g, k, 0, 25, false));
        }
        let mut baseline = v.clone();
        baseline.alerts.as_mut().unwrap()[id].secured = 1;
        if id == 4 {
            assert!(v.passage(4, g.tick));
            assert!(!v.risk(4, g.tick + 720));
            continue;
        }
        g.tick = 360;
        let k = [0, 2, 3, 1][id];
        let mut control = g.clone();
        baseline.advance(&mut control);
        v.advance(&mut g);
        assert_eq!(baseline.ports[id].stock[k], v.ports[id].stock[k] + 3);
        assert_eq!(v.ports[id].spent[k], baseline.ports[id].spent[k] + 3);
        assert!(v.risk(id, 1019) && !v.risk(id, 1020));
    }
}
#[test]
fn only_the_advisor_remembers_giving_directions() {
    let (mut g, mut v) = open(741, 1);
    assert!(v.direct(&mut g, 0, 0, 28, false));
    assert!(v.recall(1).contains("值守队指路"));
    assert!(!v.recall(0).contains("值守队指路"));
    assert!(!v.recall(2).contains("值守队指路"));
}
