use super::*;
fn issue(g: &mut Game, item: usize, choice: u8) -> bool {
    let tick = g.tick;
    let revision = json!(data(g).bills)["revision"].as_u64().unwrap() as u32;
    order(
        g,
        Order::Waybill {
            tick,
            item,
            revision,
            choice,
        },
    )
}
fn bills(g: &Game) -> serde_json::Value {
    json!(data(g).bills)
}
fn wallet(g: &Game) -> [u32; 5] {
    let w = &g.voyage.as_ref().unwrap().ledger;
    [w.food, w.wood, w.herb, w.ore, w.gold]
}
fn step(g: &mut Game, n: u64) {
    for _ in 0..n {
        g.step()
    }
    g.speed = 0;
}
#[test]
fn tender_lifecycle() {
    let mut g = world(741);
    step(&mut g, DAY);
    let b = bills(&g);
    let i = b["active"][0]["item"].as_u64().unwrap() as usize;
    let [_, kind, qty, fee, ..] = data(&g).bill_plans()[i];
    assert!(!issue(&mut g, usize::MAX, 0));
    assert!(!issue(&mut g, i, 2));
    assert!(!issue(&mut g, i, 3));
    let mut poor = g.clone();
    poor.voyage.as_mut().unwrap().ledger = Default::default();
    assert!(!issue(&mut poor, i, 0));
    assert!(!issue(&mut poor, i, 1));
    assert_eq!(bills(&poor), b);
    let stale = Order::Waybill {
        tick: g.tick,
        item: i,
        revision: b["revision"].as_u64().unwrap() as u32,
        choice: 1,
    };
    let old = wallet(&g);
    for m in 0..2 {
        assert!(issue(&mut g, i, m));
        let mut expected = old;
        if m == 0 {
            expected[kind as usize] -= qty
        } else {
            expected[4] -= fee
        }
        assert_eq!(wallet(&g), expected);
        assert!(!issue(&mut g, i, m));
        g = reload(&g);
        assert!(issue(&mut g, i, 2));
        assert_eq!(wallet(&g), old);
    }
    assert!(!order(&mut g, stale));
    assert!(issue(&mut g, i, 1));
    let mut closed = g.clone();
    for _ in 0..5 {
        closed.voyage.as_mut().unwrap().ports[0].route = false;
        step(&mut closed, DAY);
    }
    assert!(bills(&closed)["active"][0]["sailed"].is_null());
    let before = wallet(&closed);
    assert!(issue(&mut closed, i, 2));
    assert_eq!(wallet(&closed)[4], before[4] + fee);
    assert!(bills(&reload(&closed))["active"][0].is_null());
    for _ in 0..10 {
        step(&mut g, DAY);
        if !bills(&g)["active"][0]["sailed"].is_null() {
            break;
        }
    }
    g = reload(&g);
    assert!(!issue(&mut g, i, 2));
    let mut bad = json!(&g);
    bad["voyage"]["living"]["villages"]["society"]["bills"]["refunded"][i][1] = 3.into();
    assert!(storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err());
    let eta = data(&g).fleet.iter().find(|f| f.from == 0).unwrap().eta;
    let mut v = g.voyage.take().unwrap();
    let towns = v.living.as_ref().unwrap().towns.clone();
    let s = v
        .living
        .as_mut()
        .unwrap()
        .villages
        .as_mut()
        .unwrap()
        .society
        .as_mut()
        .unwrap();
    let balance = s.escrow;
    s.arrive(&mut v.ports, eta, true);
    assert_eq!(s.escrow, balance);
    v.ports[1].route = false;
    s.arrive(&mut v.ports, eta + 30, false);
    assert_eq!(json!(s.bills)["landed"][i][1], 0);
    v.ports[1].route = true;
    let trust = v.ports[1].trust;
    for _ in 0..6 {
        s.era.day += 1;
        s.post_bills(741, &v.ports, &towns);
    }
    s.arrive(&mut v.ports, eta + 60, false);
    s.arrive(&mut v.ports, eta + 61, false);
    assert_eq!(json!(s.bills)["landed"][i][1], 1);
    assert_eq!(v.ports[1].trust, trust);
    assert!(s.valid_bills(40));
}
#[test]
fn lane_opportunities() {
    let long = std::env::var("SW_MATRIX").as_deref() == Ok("long");
    let mut paid = [[0u32; 2]; 25];
    let mut landed = [[0u32; 2]; 25];
    for seed in [741, 19, 49283] {
        let mut g = world(seed);
        assert!(order(
            &mut g,
            Order::Expand {
                tick: 0,
                active: true
            }
        ));
        let days = if long { 180 } else { 10 };
        for d in 1..=days {
            step(&mut g, DAY);
            if d % 15 == 0 {
                g = reload(&g)
            }
            let b = bills(&g);
            for (k, offer) in b["active"].as_array().unwrap().iter().enumerate() {
                if offer["posted"] != d {
                    continue;
                }
                let i = offer["item"].as_u64().unwrap() as usize;
                for m in 0..2 {
                    if landed[i][m] > 0 {
                        continue;
                    }
                    let mut fork = g.clone();
                    if m == 0 {
                        let [_, kind, qty, ..] = data(&fork).bill_plans()[i];
                        let a = kind as usize;
                        for _ in wallet(&fork)[a]..qty {
                            let v = fork.voyage.as_mut().unwrap();
                            let source =
                                (0..5)
                                    .filter(|&k| v.ports[k].stock[a] > 0)
                                    .min_by_key(|&k| {
                                        v.ports[k].quote[a] + u32::from(!v.ports[k].route) * 3
                                    });
                            if let Some(k) = source {
                                let quote = v.ports[k].quote[a] + u32::from(!v.ports[k].route) * 3;
                                if !(0..3).any(|who| v.trade(k, a, who, quote)) {
                                    break;
                                }
                            }
                        }
                    }
                    if !issue(&mut fork, i, m as u8) {
                        continue;
                    }
                    paid[i][m] += 1;
                    for _ in 0..12 {
                        step(&mut fork, DAY);
                        let q = bills(&fork);
                        if q["landed"][i][m] == 1 {
                            let r = &q["recent"][0];
                            assert_eq!(r["bill"]["item"], i);
                            assert_eq!(
                                r["gain"].as_u64().unwrap()
                                    + r["treated"].as_u64().unwrap()
                                    + r["fittings"].as_u64().unwrap(),
                                u64::from(data(&fork).bill_plans()[i][5])
                            );
                            assert!(
                                data(&fork).offices[(k + 1) % 5].received
                                    > data(&g).offices[(k + 1) % 5].received
                            );
                            assert_eq!(bills(&reload(&fork)), q);
                            landed[i][m] += 1;
                            break;
                        }
                    }
                }
            }
        }
        let b = bills(&g);
        println!(
            "FREIGHT {}",
            json!({"seed":seed,"days":days,"offered":b["offered"],"expired":b["expired"],"branches":paid,"landed":landed})
        );
        if !long {
            break;
        }
    }
    if long {
        assert!(landed.iter().flatten().all(|&n| n == 1))
    }
}

#[test]
fn regular_service() {
    let long = std::env::var("SW_MATRIX").as_deref() == Ok("long");
    let days = if long { 180 } else { 30 };
    let mut g = world(741);
    assert!(order(
        &mut g,
        Order::Expand {
            tick: 0,
            active: true
        }
    ));
    let mut payments = 0u32;
    let mut gold = 0u32;
    let mut supplies = [0u32; 4];
    for day in 1..=days {
        step(&mut g, DAY);
        for x in bills(&g)["active"].as_array().unwrap() {
            if x["posted"] != day {
                continue;
            }
            let i = x["item"].as_u64().unwrap() as usize;
            let [_, kind, qty, fee, ..] = data(&g).bill_plans()[i];
            let w = wallet(&g);
            if w[kind as usize] >= qty + 2 && issue(&mut g, i, 0) {
                supplies[kind as usize] += qty;
                payments += 1;
            } else if w[4] >= fee + 8 && issue(&mut g, i, 1) {
                gold += fee;
                payments += 1;
            }
        }
        if day % 5 == 0 {
            g = reload(&g)
        }
    }
    let b = bills(&g);
    let blocked = b["active"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|x| !x["payment"].is_null())
        .count();
    let received = b["landed"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|a| a.as_array().unwrap())
        .map(|n| n.as_u64().unwrap())
        .sum::<u64>();
    let hunger = g
        .voyage
        .as_ref()
        .unwrap()
        .living
        .as_ref()
        .unwrap()
        .towns
        .iter()
        .map(|t| t.hungry)
        .sum::<u32>();
    assert_eq!(payments as u64, received + blocked as u64);
    assert!(received > 0 && data(&g).valid_bills(40));
    println!(
        "BILL_RUN {}",
        json!({"seed":741,"days":days,"gold":gold,"goods":supplies,"paid":payments,"pending":blocked,"delivered":received,"alive":census(&g).living_count(),"hungryPortDays":hunger,"receipts":b["recent"].as_array().unwrap().len()})
    );
    if long {
        assert!(hunger <= 18 && census(&g).living_count() >= 500);
    }
}
