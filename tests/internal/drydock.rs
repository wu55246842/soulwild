use super::*;
fn step(g: &mut Game) {
    for _ in 0..DAY {
        g.step()
    }
    g.speed = 0;
}
fn submit(g: &mut Game, revision: u32, plan: u8, firm: usize) -> bool {
    let tick = g.tick;
    order(
        g,
        Order::Drydock {
            tick,
            revision,
            plan,
            firm,
        },
    )
}
fn record(g: &Game) -> serde_json::Value {
    json!(data(g).mutual.dock)
}
fn next(g: &mut Game, n: u32) {
    for _ in 0..n {
        step(g)
    }
}
fn start(seed: u32, level: u8) -> Game {
    let mut g = crate::server::full_campaign(seed, level);
    g.speed = 0;
    assert!(!submit(&mut g, 0, 0, 0));
    next(&mut g, 30);
    assert_eq!(g.voyage.as_ref().unwrap().event, 25);
    g
}
#[test]
fn drydock_counterfactuals() {
    for (seed, level) in [(741, 1), (19, 2), (49283, 0)] {
        let base = start(seed, level);
        for option in 0..=3 {
            let mut g = base.clone();
            let budget = g.voyage.as_ref().unwrap().ledger.clone();
            let initial = data(&g).delivered;
            assert!(submit(&mut g, 0, 0, 0));
            assert!(!submit(&mut g, 0, 0, 1));
            if option == 1 || option == 3 {
                assert!(submit(&mut g, 1, 1, 0));
            }
            if option >= 2 {
                let r = if option == 2 { 1 } else { 2 };
                assert!(submit(&mut g, r, 2, 1));
                assert!(!submit(&mut g, r + 1, 2, 2));
            }
            let paid = g.voyage.as_ref().unwrap().ledger.clone();
            let mut closed = [0u32; 3];
            let mut stops = 0;
            for day in 1..=24 {
                let bids = data(&g)
                    .companies
                    .iter()
                    .map(|b| b.wins)
                    .collect::<Vec<_>>();
                step(&mut g);
                assert!(g.voyage.as_ref().unwrap().valid(&g), "invalid day {day}");
                if let Some(i) = data(&g).mutual.dock.as_ref().unwrap().blocked {
                    closed[i] += 1;
                    assert!(!data(&g).mutual.bidding(i));
                    assert_eq!(data(&g).companies[i].wins, bids[i]);
                    assert!(data(&g)
                        .fleet
                        .iter()
                        .all(|f| f.firm != i || f.start < g.tick));
                }
                stops += data(&g)
                    .mutual
                    .accounts
                    .iter()
                    .filter(|a| json!(a)["suspended"] != 0)
                    .count();
                if day % 6 == 0 {
                    g = reload(&g);
                }
            }
            let d = record(&g);
            assert_eq!(d["held"], json!([0, 0, 0]));
            assert_eq!(
                closed,
                [
                    if option % 2 == 1 { 4 } else { 7 },
                    if option >= 2 { 2 } else { 7 },
                    7
                ]
            );
            let failures = data(&g)
                .mutual
                .accounts
                .iter()
                .map(|a| a.defaults)
                .sum::<u32>();
            assert_eq!(d["clean"], u32::from(failures == 0));
            assert!(data(&g).delivered - initial >= 75);
            if option == 0 {
                assert!(failures >= 1);
            }
            if option == 3 {
                assert!(failures < 2);
            }
            eprintln!(
                "DOCK {}",
                json!({"seed":seed,"level":level,"plan":option,"dock":d,
                "closed":closed,"defaults":failures,"suspendedDays":stops,"delivered":data(&g).delivered-initial,
                "paid":[budget.wood-paid.wood,budget.ore-paid.ore,budget.gold-paid.gold]})
            );
        }
    }
}
#[test]
fn dock_controls_balance_and_reload() {
    let mut g = start(741, 1);
    assert!(!submit(&mut g, 0, 1, 0));
    assert!(!submit(&mut g, 0, 0, 3));
    assert!(submit(&mut g, 0, 0, 2));
    assert!(!submit(&mut g, 1, 0, 2));
    assert!(!submit(&mut g, 1, 3, 0));
    for choice in [1, 2] {
        let mut low = g.clone();
        low.voyage.as_mut().unwrap().ledger = Default::default();
        assert!(!submit(&mut low, 1, choice, 1));
        assert_eq!(record(&low), record(&g));
    }
    assert!(submit(&mut g, 1, 2, 2));
    assert!(!submit(&mut g, 2, 1, 2));
    step(&mut g);
    assert_eq!(record(&g)["blocked"], 2);
    assert!(record(&g)["held"][2].as_u64().unwrap() > 0);
    assert!(!submit(&mut g, 2, 1, 2));
    let raw = json!(&g);
    for (key, value) in [
        ("first", json!(3)),
        ("held", json!([0, 0, 0])),
        ("before", json!([5, 0, 0])),
        ("plans", json!([2, 0, 2])),
        ("blocked", json!(null)),
        ("after", json!([0, 0, 0])),
        ("clean", json!(1)),
        ("revision", json!(9)),
        ("start", json!(u32::MAX)),
    ] {
        let mut fake = raw.clone();
        fake["voyage"]["living"]["villages"]["society"]["mutual"]["dock"][key] = value;
        assert!(
            storage::decode(&serde_json::to_vec(&fake).unwrap()).is_err(),
            "{key}"
        );
    }
    let mut old = raw;
    old["schema"] = json!(47);
    assert!(storage::decode(&serde_json::to_vec(&old).unwrap()).is_err());
    let mut copy = reload(&g);
    next(&mut g, 2);
    next(&mut copy, 2);
    assert_eq!(
        serde_json::to_vec(&copy).unwrap(),
        serde_json::to_vec(&g).unwrap()
    );
    assert_eq!(record(&g)["held"], json!([0, 0, 0]));
    next(&mut g, 5);
    assert!(submit(&mut g, 2, 1, 0));
    step(&mut g);
    assert_eq!(record(&g)["blocked"], 0);
    assert!(!submit(&mut g, 3, 1, 0));
    next(&mut g, 20);
    assert!(!submit(&mut g, 3, 0, 0));
    step(&mut g);
    assert!(submit(&mut g, 3, 0, 1));
    assert_eq!(record(&reload(&g))["rounds"], 2);
}
