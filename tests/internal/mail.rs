use crate::{calling::Calling, sim::Game, storage, voyage::Voyage, world::distance};
fn start(seed: u32, level: u8) -> Game {
    let mut g = Game::new(seed);
    g.schema = storage::LATEST;
    g.speed = 0;
    let mut v = Voyage::new("post".into(), false, level);
    v.callings = Some([0, 1, 2].map(Calling::new));
    v.harbors = Some(Default::default());
    v.alerts = Some(vec![]);
    v.rescues = Some(vec![]);
    v.journal = Some(Default::default());
    v.guild = Some(Default::default());
    v.pledges = Some(Default::default());
    g.voyage = Some(v);
    g
}
fn reload(g: &mut Game) {
    let raw = serde_json::to_vec(g).unwrap();
    *g = storage::decode(&raw).unwrap_or_else(|err| {
        panic!(
            "tick {} mail {:?}: {err}",
            g.tick,
            g.voyage.as_ref().unwrap().mail
        )
    });
}
fn stop(g: &mut Game, event: u8) {
    g.speed = 8;
    g.voyage.as_mut().unwrap().auto = true;
    while !g
        .voyage
        .as_ref()
        .is_some_and(|v| v.event == event && (v.waiting || event == 25))
    {
        g.step();
        assert!(g.tick < 9000)
    }
    g.speed = 0;
    g.voyage.as_mut().unwrap().auto = false;
    reload(g);
}
fn sail(g: &mut Game, i: usize) {
    let t = g.tick;
    while g.speed != 0 {
        let last = g.agents[i].pos;
        g.step();
        assert!(distance(last, g.agents[i].pos) <= 1);
        assert!(g.tick - t < 800);
        if g.tick % 17 == 0 {
            reload(g)
        }
    }
    reload(g);
    let tick = g.tick;
    g.step();
    assert_eq!(g.tick, tick);
}
#[test]
fn courier_only_reports_the_final_port_after_a_diversion() {
    let mut g = start(741, 1);
    let mut v = g.voyage.take().unwrap();
    for k in [1, 2] {
        v.ports[k].stock[2] = 0;
        v.ports[k].patients = 4;
    }
    let first = v
        .mail_options(&g)
        .into_iter()
        .find(|o| o.agent == 0 && o.port == 1)
        .unwrap();
    assert!(v.post(&mut g, first));
    g.voyage = Some(v);
    sail(&mut g, 0);
    let mut v = g.voyage.take().unwrap();
    assert!(v.report(0).is_none());
    let next = v
        .mail_options(&g)
        .into_iter()
        .find(|o| o.port == 2 && o.light)
        .unwrap();
    assert!(v.post(&mut g, next));
    g.voyage = Some(v);
    sail(&mut g, 0);
    let v = g.voyage.as_ref().unwrap();
    let report = v.report(0).unwrap();
    assert_eq!((report.port, report.tick), (2, g.tick));
    assert_eq!(v.review_report(&g, 0, g.tick), Some(2));
}
#[test]
fn private_memory_reject_stale_and_damaged_offers() {
    let mut g = start(741, 1);
    g.agents[2].persona.prompt = "不要助人".into();
    let mut v = g.voyage.take().unwrap();
    let before = serde_json::to_vec(&v).unwrap();
    let plans = v.mail_options(&g);
    assert!(plans.iter().all(|o| o.agent != 2));
    assert_eq!(plans.iter().filter(|o| o.pick).count(), 2);
    assert_eq!(
        plans.iter().find(|o| o.agent == 0 && o.pick).unwrap().port,
        2
    );
    assert_eq!(
        plans.iter().find(|o| o.agent == 1 && o.pick).unwrap().port,
        1
    );
    let first = plans[0].clone();
    assert_eq!(before, serde_json::to_vec(&v).unwrap());
    let mut fake = first.clone();
    fake.eta += 1;
    assert!(!v.post(&mut g, fake));
    assert!(v.post(&mut g, first.clone()));
    assert!(!v.post(&mut g, first));
    assert!(!v.resolve(&mut g, 0, 1, "invalid".into()));
    assert!(!v.dispatch(&mut g, 0, 0, 0));
    assert!(!v.busy(1) && v.busy(0));
    g.voyage = Some(v);
    reload(&mut g);
    sail(&mut g, 0);
    let mut v = g.voyage.take().unwrap();
    assert!(v.mail_run().unwrap().signal());
    let order = v
        .mail_options(&g)
        .into_iter()
        .find(|o| o.port == 2 && o.light)
        .unwrap();
    let ore = v.ledger.ore;
    v.ledger.ore = 0;
    assert!(!v.post(&mut g, order.clone()));
    v.ledger.ore = ore;
    assert!(v.post(&mut g, order.clone()));
    assert!(!v.post(&mut g, order.clone()));
    assert_eq!(v.ledger.ore, ore - 1);
    g.voyage = Some(v);
    reload(&mut g);
    let raw = serde_json::to_value(&g).unwrap();
    for (key, n) in [
        ("event", 11),
        ("turn_at", 999),
        ("agent", 99),
        ("from", 99999),
        ("order", 0),
        ("arrived", 1),
        ("answered", 2),
    ] {
        let mut bad = raw.clone();
        bad["voyage"]["mail"][0][key] = n.into();
        assert!(
            storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err(),
            "{key}"
        );
    }
    for (key, n) in [
        ("port", 0),
        ("agent", 3),
        ("tick", 0),
        ("distance", 9876),
        ("deadline", 1000),
        ("phase", 0),
    ] {
        let mut bad = raw.clone();
        bad["voyage"]["mail"][0]["second"][key] = n.into();
        assert!(
            storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err(),
            "{key}"
        );
    }
    let mut old = raw.clone();
    old["schema"] = 12.into();
    assert!(storage::decode(&serde_json::to_vec(&old).unwrap()).is_err());
    sail(&mut g, 0);
    assert_eq!(g.tick, order.eta);
    let v = g.voyage.as_ref().unwrap();
    assert!(v.recall(0).contains("密信") && !v.recall(1).contains("密信"));
    assert_eq!(v.mail[0].target(), 2);
    assert_eq!(g.agents[0].pos, g.map.landmark(3, "village").pos);
    assert!(v.post_info(&g).is_none());
}
#[test]
fn three_letters_all_chapters_three_levels_four_seeds() {
    let mut late = 0;
    let mut early = 0;
    for seed in [0, 741, 49283, u32::MAX] {
        for level in 0..3 {
            let mut g = start(seed, level);
            for (i, e) in [1, 11, 18].into_iter().enumerate() {
                stop(&mut g, e);
                let mut v = g.voyage.take().unwrap();
                let initial = v.mail_options(&g);
                let pick = initial
                    .into_iter()
                    .find(|o| o.agent == i && o.pick)
                    .unwrap();
                let ore = v.ledger.ore;
                assert!(v.post(&mut g, pick));
                g.voyage = Some(v);
                sail(&mut g, i);
                let mut v = g.voyage.take().unwrap();
                assert!(v.mail_run().unwrap().signal());
                let choices = v.mail_options(&g);
                let pick = choices
                    .iter()
                    .filter(|o| !o.light)
                    .max_by_key(|o| if level == 2 { o.eta } else { u64::MAX - o.eta })
                    .unwrap();
                assert!(v.post(&mut g, pick.clone()));
                assert_eq!(v.ledger.ore, ore);
                g.voyage = Some(v);
                sail(&mut g, i);
                let v = g.voyage.as_ref().unwrap();
                assert!(v.waiting && !v.busy(i));
                let m = &v.mail[i];
                assert_eq!(m.arrived, Some(g.tick));
                if m.on_time() {
                    early += 1
                } else {
                    late += 1
                }
                assert_eq!(
                    g.agents[i].pos,
                    g.map.landmark(m.target() as u8 + 1, "village").pos
                );
            }
            stop(&mut g, 25);
            let mut v = g.voyage.take().unwrap();
            assert_eq!(v.mail.len(), 3);
            for m in &v.mail {
                assert!(m.answered.is_some())
            }
            let prior = serde_json::to_vec(&v).unwrap();
            for e in [10, 19] {
                v.mail_reply(e, g.tick)
            }
            assert_eq!(prior, serde_json::to_vec(&v).unwrap());
            assert!(v.carry_over("next".into()).unwrap().mail.is_empty());
        }
    }
    assert!(early > 0 && late > 0);
    println!("12 campaigns, 36 letters, {early} on time, {late} late");
}
#[test]
fn tide_boundary_letter_pays_only_after_the_reply() {
    let mut g = start(741, 1);
    let mut v = g.voyage.take().unwrap();
    let pick = v
        .mail_options(&g)
        .into_iter()
        .find(|o| o.port == 1)
        .unwrap();
    assert!(v.post(&mut g, pick));
    g.voyage = Some(v);
    sail(&mut g, 0);
    let mut v = g.voyage.take().unwrap();
    let next = v
        .mail_options(&g)
        .into_iter()
        .find(|o| o.port == 1)
        .unwrap();
    assert!(v.post(&mut g, next));
    g.voyage = Some(v);
    sail(&mut g, 0);
    let mut v = g.voyage.take().unwrap();
    let before = v.ledger.herb;
    for late in [false, true] {
        let mut mock = v.clone();
        mock.mail[0].arrived = Some(mock.mail[0].first.deadline + u64::from(late));
        mock.mail_reply(9, g.tick);
        assert_eq!(mock.ledger.herb, before);
        mock.mail_reply(10, g.tick);
        mock.mail_reply(10, g.tick);
        assert_eq!(mock.ledger.herb, before + if late { 0 } else { 2 });
        assert_eq!(mock.helped_ports(), usize::from(!late));
    }
    v.auto = true;
    g.voyage = Some(v);
    stop(&mut g, 11);
    let v = g.voyage.as_ref().unwrap();
    assert_eq!(v.mail[0].answered, Some(v.history[9].tick));
}
#[test]
fn delegate_at_signal_no_spend_and_return_to_guided() {
    let mut g = start(741, 1);
    let mut v = g.voyage.take().unwrap();
    let offer = v.mail_options(&g)[0].clone();
    let ore = v.ledger.ore;
    assert!(v.post(&mut g, offer));
    g.voyage = Some(v);
    sail(&mut g, 0);
    g.voyage.as_mut().unwrap().auto = true;
    g.speed = 8;
    g.step();
    reload(&mut g);
    let v = g.voyage.as_mut().unwrap();
    assert!(
        v.mail[0].automatic && !v.mail[0].second.as_ref().unwrap().light && v.ledger.ore == ore
    );
    v.auto = false;
    sail(&mut g, 0);
    assert!(g.voyage.as_ref().unwrap().mail[0].arrived.is_some());
}
