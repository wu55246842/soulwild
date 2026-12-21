use super::*;
use crate::{calling::Calling, storage};
fn init() -> (Game, Voyage) {
    let mut g = Game::new(741);
    g.schema = storage::LATEST;
    let mut v = Voyage::new("medicine".into(), false, 1);
    v.harbors = Some(Default::default());
    for p in &mut v.ports {
        p.stock[2] = 8;
        p.patients = 0
    }
    v.ports[1].stock[2] = 18;
    v.ports[4].stock[2] = 0;
    v.ports[4].clinic = true;
    v.ports[4].patients = 4;
    (g, v)
}
fn state(v: &Voyage) -> &Service {
    v.harbors.as_ref().unwrap().pharmacy.as_ref().unwrap()
}
#[test]
fn explain_each_ferry_constraint_and_split_coverage() {
    let (mut g, mut v) = init();
    g.tick = 30;
    assert_eq!(v.queues(30)[4].reason, Some(Wait::Manual));
    v.ports[4].stock[2] = 12;
    assert_eq!(v.queues(30)[4].reason, Some(Wait::Stocked));
    v.ports[4].stock[2] = 4;
    v.ports[1].stock[2] = 8;
    assert_eq!(v.queues(30)[4].reason, Some(Wait::NoDonor));
    v.ports[1].stock[2] = 18;
    v.ports[4].patients = 1;
    assert!(v.herb_order(&g, 0, 0, Order::Automatic { enabled: true }));
    assert_eq!(v.queues(30)[4].reason, Some(Wait::Threshold));
    v.ports[4].patients = 4;
    v.ports[3].patients = 2;
    assert_eq!(v.queues(30)[3].reason, Some(Wait::OtherPort));
    assert_eq!(v.queues(30)[4].reason, Some(Wait::Dispatch));
    v.herb_step(&g);
    let q = v.queues(30);
    assert_eq!(
        (q[4].ferry, q[4].uncovered, q[4].reason),
        (3, 1, Some(Wait::Busy))
    );
    assert_eq!(q[3].reason, Some(Wait::Busy));
    while state(&v).boat.is_some() && g.tick < 360 {
        g.tick += 1;
        v.herb_step(&g);
    }
    assert_eq!(v.queues(g.tick)[3].reason, Some(Wait::Sailed));
}
#[test]
fn report_tracks_the_actual_load_and_rejects_quote_drift() {
    let (mut g, mut v) = init();
    g.tick = 12;
    v.observe_herbs(1, &g.agents[1], 4, g.tick, 0);
    v.observe_herbs(2, &g.agents[2], 4, g.tick, 0);
    assert!(v.report(2).is_none());
    assert!(v.recall(1).contains("候诊4人"));
    assert!(!v.recall(0).contains("候诊4人"));
    let data = snapshot(&g, &v);
    let mut loaded = read(&data).unwrap();
    loaded.speed = 1;
    let key = crate::agents::TurnKey::issue(&loaded, 1, 5);
    assert!(key.accepts(&loaded, 1, 5));
    for (field, bad) in [
        ("tick", json!(13)),
        ("port", json!(9)),
        ("response", json!({"state":"sent"})),
    ] {
        let mut altered = data.clone();
        altered["voyage"]["harbors"]["reports"][1][field] = bad;
        assert!(read(&altered).is_err());
    }
    let offer = v.offer_herbs(4).unwrap();
    let approve = |agent, tick| Order::Approve {
        agent,
        tick,
        offer: offer.clone(),
    };
    assert!(!v.herb_order(&g, 0, 0, approve(0, 12)));
    assert!(!v.herb_order(&g, 0, 0, approve(1, 11)));
    v.ports[4].patients = 3;
    assert!(!v.herb_order(&g, 0, 0, approve(1, 12)));
    v.ports[4].patients = 4;
    let old = g.agents[1].persona.clone();
    g.agents[1].persona.soul = "绝不助人".into();
    assert!(!v.herb_order(&g, 0, 0, approve(1, 12)));
    g.agents[1].persona = old;
    assert_eq!(snapshot(&g, &v), data);
    let sum = conserved(&v);
    assert!(v.herb_order(&g, 0, 0, approve(1, 12)));
    assert!(!v.herb_order(&g, 0, 1, approve(1, 12)));
    loaded.voyage = Some(v.clone());
    assert!(!key.accepts(&loaded, 1, 5));
    let mut v = read(&snapshot(&g, &v)).unwrap().voyage.unwrap();
    assert_eq!(v.report(1).unwrap().response, Response::Sent);
    v.ports[4].patients = 1;
    for _ in 0..360 {
        g.tick += 1;
        v.herb_step(&g);
        if state(&v).boat.is_none() {
            break;
        }
    }
    assert_eq!(
        v.report(1).unwrap().response,
        Response::Delivered { qty: 6, treated: 1 }
    );
    assert_eq!(conserved(&v), sum);
    read(&snapshot(&g, &v)).unwrap();
}

#[test]
fn deferred_relief_respects_priority_and_expires_without_a_service() {
    let (mut g, mut v) = init();
    g.tick = 30;
    v.observe_herbs(1, &g.agents[1], 4, g.tick, 0);
    let mut idle = v.clone();
    assert!(v.herb_order(&g, 0, 0, Order::Decline { agent: 1, tick: 30 }));
    assert_eq!(v.queues(30)[4].reason, Some(Wait::Deferred));
    assert!(v.herb_order(&g, 0, 1, Order::Automatic { enabled: true }));
    v.herb_step(&g);
    assert_eq!(state(&v).shipped, 0);
    assert_eq!(v.ports[1].stock[2], 18);
    let a = &mut g.agents[1];
    a.bag.herb = 2;
    let planned = |a: &crate::sim::Agent| a.planned_site(&g.map, 30, Some(&v));
    assert_eq!(planned(a), Some(g.map.landmark(5, "village").id));
    a.priority = Some(0);
    assert_ne!(planned(a), Some(g.map.landmark(5, "village").id));
    a.priority = None;
    let mut branch = g.clone();
    branch.voyage = Some(v.clone());
    branch.voyage.as_mut().unwrap().auto = true;
    for _ in 0..359 {
        branch.step();
        if matches!(
            branch.voyage.as_ref().unwrap().report(1).unwrap().response,
            Response::Revisited { .. }
        ) {
            break;
        }
    }
    assert!(branch.tick > 30);
    assert!(branch.voyage.as_ref().unwrap().declined(4, branch.tick));
    assert_eq!(
        branch.voyage.unwrap().report(1).unwrap().response,
        Response::Revisited { gifts: 2 }
    );
    g.tick = 390;
    idle.herb_step(&g);
    assert_eq!(idle.report(1).unwrap().response, Response::Expired);
    assert!(!idle.herb_order(&g, 1, 0, Order::Decline { agent: 1, tick: 30 }));
    v.herb_step(&g);
    assert_eq!(v.report(1).unwrap().response, Response::Expired);
    assert_eq!(state(&v).shipped, 6);
}
fn snapshot(g: &Game, v: &Voyage) -> Value {
    let mut data = serde_json::to_value(g).unwrap();
    data["voyage"] = json!(v);
    data
}
fn read(data: &Value) -> std::io::Result<Game> {
    storage::decode(&serde_json::to_vec(data).unwrap())
}
fn conserved(v: &Voyage) -> u64 {
    v.ports
        .iter()
        .map(|p| u64::from(p.stock[2]) + p.spent[2])
        .sum::<u64>()
        + v.harbors
            .as_ref()
            .unwrap()
            .pharmacy
            .as_ref()
            .and_then(|s| s.boat.as_ref())
            .map_or(0, |b| u64::from(b.qty))
}
#[test]
fn transport_receipt_and_rejections() {
    let (mut g, mut v) = init();
    let sum = conserved(&v);
    let offer = v.offer_herbs(4).unwrap();
    assert_eq!(offer.qty, 6);
    let order = || Order::Dispatch {
        offer: offer.clone(),
    };
    assert!(!v.herb_order(&g, 1, 0, order()));
    assert!(!v.herb_order(&g, 0, 1, order()));
    v.ports[1].patients = 1;
    assert!(!v.herb_order(&g, 0, 0, order()));
    v.ports[1].patients = 0;
    v.ports[4].stock[2] = 1;
    assert!(!v.herb_order(&g, 0, 0, order()));
    v.ports[4].stock[2] = 0;
    assert!(v.herb_order(&g, 0, 0, order()));
    assert_eq!(v.ports[1].stock[2], 12);
    assert!(!v.herb_order(&g, 0, 0, order()));
    assert_eq!(conserved(&v), sum);
    let data = snapshot(&g, &v);
    read(&data).unwrap();
    for (path, bad) in [
        ("/schema", 15),
        ("/voyage/harbors/pharmacy/boat/pos", 0),
        ("/voyage/harbors/pharmacy/boat/qty", 5),
        ("/voyage/harbors/pharmacy/boat/path/0", 0),
        ("/voyage/harbors/pharmacy/shipped", 9),
        ("/voyage/harbors/pharmacy/manifest/from", 7),
    ] {
        let mut broken = data.clone();
        *broken.pointer_mut(path).unwrap() = json!(bad);
        assert!(read(&broken).is_err(), "{path}");
    }
    while state(&v).boat.is_some() {
        assert!(g.tick < 360);
        g.tick += 1;
        v.herb_step(&g);
        assert_eq!(conserved(&v), sum);
        if g.tick % 11 == 0 {
            v = read(&snapshot(&g, &v)).unwrap().voyage.unwrap()
        }
    }
    assert_eq!(
        (
            v.ports[4].stock[2],
            v.ports[4].patients,
            v.ports[4].spent[2]
        ),
        (3, 1, 3)
    );
    assert_eq!((state(&v).received, state(&v).treated), (6, 3));
    assert!(!state(&v).available(g.tick));
    let receipt = snapshot(&g, &v);
    let mut broken = receipt.clone();
    broken["voyage"]["harbors"]["pharmacy"]["last"]["treated"] = json!(4);
    assert!(read(&broken).is_err());
    let mut h = read(&receipt).unwrap();
    let mut v = h.voyage.take().unwrap();
    h.tick += 1;
    v.herb_step(&h);
    assert_eq!(v.ports[4].patients, 1);
    assert_eq!(state(&v).received, 6);
}
#[test]
fn automatic_supply_respects_daily_limit_and_current_queue() {
    let (mut g, mut v) = init();
    let mut old = snapshot(&g, &v);
    old["schema"] = json!(15);
    assert!(read(&old)
        .unwrap()
        .voyage
        .unwrap()
        .harbors
        .unwrap()
        .pharmacy
        .is_none());
    assert!(v.herb_order(&g, 0, 0, Order::Automatic { enabled: true }));
    v.ports[2].stock[2] = 1;
    v.ports[2].patients = 3;
    g.tick = 30;
    v.herb_step(&g);
    assert_eq!(state(&v).boat.as_ref().unwrap().to, 4);
    v.ports[4].patients = 1;
    for t in 31..360 {
        g.tick = t;
        v.herb_step(&g)
    }
    assert_eq!(state(&v).shipped, 6);
    assert_eq!(state(&v).treated, 1);
    assert_eq!(v.ports[4].stock[2], 5);
    g.tick = 360;
    v.herb_step(&g);
    assert_eq!(state(&v).boat.as_ref().unwrap().to, 2);
    assert_eq!(v.ports[1].stock[2], 8);
    assert!(v.herb_order(&g, 1, 4, Order::Automatic { enabled: false }));
    for t in 361..730 {
        g.tick = t;
        v.herb_step(&g)
    }
    assert_eq!(state(&v).received, 10);
    assert_eq!(state(&v).treated, 2);
    assert!(!state(&v).automatic);
    read(&snapshot(&g, &v)).unwrap();
}
#[test]
fn relief_trial() {
    let mut g = Game::new(741);
    g.schema = storage::LATEST;
    let mut v = Voyage::new("supply".into(), true, 1);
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
    let mut h = g.clone();
    let mut v = h.voyage.take().unwrap();
    assert!(v.herb_order(&h, 0, 0, Order::Automatic { enabled: true }));
    h.voyage = Some(v);
    let mut records = vec![];
    for _ in 0..5200 {
        for x in [&mut g, &mut h] {
            x.step();
            if x.voyage.as_ref().unwrap().ending.is_some() {
                x.speed = 1
            }
            if x.tick % 180 == 0 {
                *x = storage::decode(&serde_json::to_vec(x).unwrap()).unwrap()
            }
        }
        let v = h.voyage.as_ref().unwrap();
        let s = state(v);
        if let Some(r) = s.last.as_ref().filter(|r| r.arrived == h.tick) {
            records.push(json!(r))
        }
        if let Some(receipt) = s.last.as_ref() {
            assert!(receipt.treated <= receipt.offer.qty)
        }
        assert_eq!(
            s.shipped,
            s.received + s.boat.as_ref().map_or(0, |b| u64::from(b.qty))
        );
    }
    let summary = |x: &Game| {
        let v = x.voyage.as_ref().unwrap();
        assert!(v.ending.is_some());
        json!({"ending":v.ending,"stock":v.ports.iter().map(|p|p.stock[2]).collect::<Vec<_>>(),
        "queue":v.ports.iter().map(|p|p.patients).collect::<Vec<_>>(),"prices":v.ports.iter().map(|p|p.prices()[2]).collect::<Vec<_>>(),
        "rescues":v.rescues.as_ref().unwrap().iter().map(|r|&r.consultation).collect::<Vec<_>>()})
    };
    let report = json!({"seed":741,"difficulty":1,"tick":h.tick,"baseline":summary(&g),"automatic":summary(&h),
        "receipts":records,"service":state(h.voyage.as_ref().unwrap())});
    if std::env::var_os("SW_RELAY_REPORT").is_some() {
        std::fs::write("supply.json", serde_json::to_vec_pretty(&report).unwrap()).unwrap()
    }
    assert!(!records.is_empty());
}
