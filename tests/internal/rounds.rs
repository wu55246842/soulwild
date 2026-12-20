use crate::{calling::Calling, sim::Game, storage, voyage::Voyage};
fn start(seed: u32, level: u8) -> Game {
    let mut g = Game::new(seed);
    let mut v = Voyage::new("rounds".into(), true, level);
    v.callings = Some([0, 1, 2].map(Calling::new));
    v.harbors = Some(Default::default());
    v.alerts = Some(vec![]);
    v.rescues = Some(vec![]);
    v.journal = Some(Default::default());
    v.guild = Some(Default::default());
    v.pledges = Some(Default::default());
    g.voyage = Some(v);
    g.schema = storage::LATEST;
    g
}
fn stop(g: &mut Game, e: u8) {
    g.voyage.as_mut().unwrap().auto = true;
    g.speed = 1;
    loop {
        let v = g.voyage.as_mut().unwrap();
        if v.event == e && (v.waiting || e == 25) {
            v.auto = false;
            g.speed = 0;
            break;
        }
        assert!(g.tick < 8000);
        g.step();
    }
    reload(g);
}
fn reload(g: &mut Game) {
    *g = storage::decode(&serde_json::to_vec(g).unwrap()).unwrap();
}
#[test]
fn visits_are_committed_once_and_only_known_to_the_coordinator() {
    let mut g = start(741, 1);
    stop(&mut g, 2);
    let mut v = g.voyage.take().unwrap();
    let before = serde_json::to_vec(&v).unwrap();
    let info = v.rounds_info(&g).unwrap();
    assert_eq!(
        info["plans"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|x| x["recommendation"] == true)
            .count(),
        3
    );
    for (event, turn, agent, port, kit) in [
        (1, 0, 0, 0, 0),
        (2, 1, 1, 1, 0),
        (2, 0, 3, 0, 1),
        (2, 0, 2, 4, 1),
        (2, 0, 2, 1, 3),
    ] {
        assert!(!v.visit(&g, event, turn, agent, port, kit));
    }
    assert_eq!(serde_json::to_vec(&v).unwrap(), before);
    let herb = v.ledger.herb;
    let wood = v.ledger.wood;
    let patients = v.ports[1].patients;
    let old = v.ports[1].served;
    assert!(v.visit(&g, 2, 0, 1, 1, 1));
    assert_eq!(v.ledger.herb, herb - 1);
    assert_eq!(v.ports[1].served - old + v.ports[1].patients, patients + 1);
    assert!(v.recall(1).contains("巡诊"));
    assert!(!v.recall(0).contains("巡诊"));
    g.voyage = Some(v);
    reload(&mut g);
    let mut v = g.voyage.take().unwrap();
    assert!(!v.visit(&g, 2, 0, 1, 1, 1));
    assert!(!v.visit(&g, 2, 1, 1, 0, 0));
    assert!(!v.visit(&g, 2, 1, 0, 1, 0));
    assert!(v.visit(&g, 2, 1, 0, 0, 2));
    assert!(v.ports[0].clinic);
    assert_eq!(v.ledger.wood, wood - 2);
    assert!(!v.visit(&g, 2, 2, 2, 2, 0));
    g.voyage = Some(v);
    reload(&mut g);
    let raw = serde_json::to_value(&g).unwrap();
    for (k, n) in [
        ("port", 8),
        ("agent", 1),
        ("kit", 77),
        ("served", 999),
        ("trust", 88),
        ("tick", 99999),
    ] {
        let mut bad = raw.clone();
        bad["voyage"]["rounds"][0]["visits"][1][k] = n.into();
        assert!(storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
    let mut bad = raw.clone();
    bad["schema"] = 11.into();
    assert!(storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err());
    bad["voyage"].as_object_mut().unwrap().remove("rounds");
    assert!(storage::decode(&serde_json::to_vec(&bad).unwrap())
        .unwrap()
        .voyage
        .unwrap()
        .rounds
        .is_empty());
}
#[test]
fn three_chapters_remember_missed_ports_and_familiar_helpers() {
    for level in 0..3 {
        for seed in [741, 0, 49283, u32::MAX] {
            let mut g = start(seed, level);
            let mut prior = None;
            for event in [2, 10, 19] {
                stop(&mut g, event);
                let mut v = g.voyage.take().unwrap();
                let info = v.rounds_info(&g).unwrap();
                assert_eq!(info["returning"], serde_json::json!(prior));
                if let Some(port) = prior {
                    assert_eq!(info["row"]["ports"][0], port);
                    assert!(info["row"]["arrivals"][0].as_u64().unwrap() >= 2);
                }
                let ports = &info["row"]["ports"];
                if event == 10 {
                    assert!(v.ports[1].clinic);
                }
                assert!(v.visit(&g, event, 0, 1, 1, if event == 2 { 2 } else { 0 }));
                let r = v.rounds.last().unwrap().visits.last().unwrap();
                assert_eq!(r.repeat, event != 2);
                let port = ports
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|p| **p != 1)
                    .unwrap()
                    .as_u64()
                    .unwrap() as usize;
                assert!(v.visit(&g, event, 1, 2, port, 0));
                prior = v.rounds.last().unwrap().missed();
                g.voyage = Some(v);
                reload(&mut g);
            }
            stop(&mut g, 25);
            let last = g.voyage.take().unwrap();
            assert_eq!(last.rounds.len(), 3);
            assert_eq!(last.community_clinic(), Some(1));
            let next = last.carry_over("second".into()).unwrap();
            assert_eq!(next.legacy.as_ref().unwrap().clinic, Some(1));
            assert!(next.ports[1].clinic && next.ports[1].trust >= 4);
            assert!(next.rounds.is_empty());
            let mut new_game = Game::new(seed);
            new_game.schema = storage::LATEST;
            new_game.voyage = Some(next);
            reload(&mut new_game);
        }
    }
}
#[test]
fn opt_out_costs_nothing_and_advice_respects_personal_limits() {
    let mut g = start(741, 1);
    stop(&mut g, 2);
    let mut v = g.voyage.take().unwrap();
    g.agents[0].persona.prompt = "不要助人".into();
    v.ledger.herb = 0;
    v.ledger.wood = 0;
    assert!(!v.visit(&g, 2, 0, 0, 1, 0));
    assert!(!v.visit(&g, 2, 0, 2, 1, 1));
    assert!(!v.visit(&g, 2, 0, 2, 1, 2));
    assert!(v.rounds.is_empty());
    v.auto = true;
    assert!(v.rounds_info(&g).is_none());
    assert!(!v.visit(&g, 2, 0, 1, 1, 0));
    g.voyage = Some(v);
    stop(&mut g, 25);
    assert!(g.voyage.unwrap().rounds.is_empty());
}
