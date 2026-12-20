#[test]
fn baseline_clinic_and_support() {
    let mut g = Game::new(741);
    g.schema = crate::storage::LATEST;
    let mut v = Voyage::new("pressure".into(), true, 1);
    v.alerts = Some(vec![]);
    v.harbors = Some(Default::default());
    v.callings = Some([0, 1, 2].map(crate::calling::Calling::new));
    v.rescues = Some(vec![]);
    v.journal = Some(Default::default());
    v.guild = Some(Default::default());
    g.voyage = Some(v);
    while g.voyage.as_ref().unwrap().ending.is_none() {
        g.step();
        assert!(g.tick < 8000);
    }
    let mut v = g.voyage.take().unwrap();
    let p = &mut v.ports[1];
    p.clinic = true;
    p.patients = 4;
    p.stock[2] = 8;
    let before = p.served;
    p.daily(1);
    let queue = p.patients;
    let credited = p.served - before;
    p.trust = 117;
    v.ledger.food = 27;
    v.ledger.herb = 12;
    v.ledger.gold = 90;
    for a in &mut g.agents {
        a.bag.gold = 48;
    }
    assert!(v.subscribe(g.tick, g.tick / 360, 0, 1));
    g.tick = (g.tick / 360 + 1) * 360;
    v.settle_guild(&mut g);
    let record = serde_json::json!({"initialTrust":117,"finalTrust":v.ports[1].trust,"startQueue":4,"arrivals":1,
        "queueAfter":queue,"servedDelta":credited,"foodSpent":27-v.ledger.food});
    std::fs::write("out.json", serde_json::to_vec_pretty(&record).unwrap()).unwrap();
}
