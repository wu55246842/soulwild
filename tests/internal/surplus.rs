use super::*;
use crate::{calling::Calling, guild_tests::end, storage, works::Works};

fn reload(g: &mut Game) {
    let bytes = serde_json::to_vec(g).unwrap();
    *g = storage::decode(&bytes).unwrap();
    assert_eq!(serde_json::to_vec(g).unwrap(), bytes);
}
fn purchase(v: &mut Voyage, item: usize) -> Option<u32> {
    let (price, port) = v
        .ports
        .iter()
        .enumerate()
        .filter(|(_, p)| p.stock[item] > 0)
        .map(|(i, p)| (p.prices()[item] + u32::from(!p.route) * 3, i))
        .min()?;
    if price > v.ledger.gold {
        return None;
    }
    let money = v.ledger.gold;
    let cash = v.ports[port].cash;
    let count = v.ports[port].stock[item];
    assert!(v.trade(port, item, 0, price));
    assert_eq!(v.ledger.gold + price, money);
    assert_eq!(v.ports[port].cash, cash + price);
    assert_eq!(v.ports[port].stock[item] + 1, count);
    Some(price)
}
fn build(g: &mut Game) {
    while g.voyage.as_ref().unwrap().ending.is_none() {
        g.step();
        assert!(g.tick < 8000);
    }
    let end = g.tick;

    let before = g.voyage.as_ref().unwrap().supplies;
    let mut count = 0;
    let mut orders = 0;

    let mut construction = 0;
    let catalog = Works::catalog();
    g.speed = 1;
    let mut delivered = [0; 20];
    while count < 20 {
        let k = count / 5;
        let port = count % 5;
        let v = g.voyage.as_mut().unwrap();
        let cost = &catalog[k]["cost"];
        if v.works[port].active.is_none() {
            for (i, key) in [(1, "wood"), (2, "herb"), (3, "ore")] {
                let have = match i {
                    1 => v.ledger.wood,
                    2 => v.ledger.herb,
                    _ => v.ledger.ore,
                };
                for _ in have..cost[key].as_u64().unwrap() as u32 {
                    let Some(_) = purchase(v, i) else { break };
                    orders += 1;
                }
            }
            let rev = v.works[port].revision;
            let old = v.ledger.clone();
            if v.commission(g.tick, port, k, rev) {
                let project = v.works[port].active.as_ref().unwrap();
                assert_eq!(json!(project.cost), *cost);
                assert_eq!(v.ledger.gold + project.cost.gold, old.gold);
                assert_eq!(v.ledger.wood + project.cost.wood, old.wood);
                assert_eq!(v.ledger.ore + project.cost.ore, old.ore);
                assert_eq!(v.ledger.herb + project.cost.herb, old.herb);
                construction += project.cost.gold;
                delivered[count] = project.ready;
                count += 1;
            } else {
                assert_eq!(v.ledger, old);
            }
        }
        g.step();
        assert!(g.tick - end < 90000, "stalled at project {count}");
    }
    while g.tick < delivered[19] {
        g.step();
    }
    reload(g);

    let v = g.voyage.as_mut().unwrap();
    assert_eq!(v.supplies, before + orders);
    assert_eq!(construction, 105);
    for (i, t) in delivered.iter().enumerate() {
        assert_eq!(v.works[i % 5].buildings[i / 5], Some(*t));
    }
}
fn balances(g: &Game) -> [u32; 6] {
    let v = g.voyage.as_ref().unwrap();
    [
        v.ledger.gold,
        v.ledger.food,
        v.ledger.herb,
        g.agents[0].bag.gold,
        g.agents[1].bag.gold,
        g.agents[2].bag.gold,
    ]
}

#[test]
fn production_four_seeds() {
    for (seed, d) in [(741, 1), (49283, 2), (0, 0), (u32::MAX, 2)] {
        let mut g = Game::new(seed);
        let mut v = Voyage::new("working-harbors".into(), true, d);
        v.harbors = Some(Default::default());
        v.guild = Some(Default::default());
        v.pledges = Some(Default::default());
        v.alerts = Some(vec![]);
        v.callings = Some([0, 1, 2].map(Calling::new));
        v.journal = Some(Default::default());
        v.rescues = Some(vec![]);
        g.voyage = Some(v);
        g.schema = storage::LATEST;
        build(&mut g);
        let start = balances(&g);
        let tick = g.tick;
        let mut jobs = [0; 3];
        let mut balances_at = vec![];
        let mut zero = [0u32; 5];
        for turn in 1..=360 * 120 {
            g.step();
            for (i, a) in g.agents.iter().enumerate() {
                assert!(a.hp > 0);
                jobs[i] += u32::from(a.last_action.is_some());
            }
            let v = g.voyage.as_ref().unwrap();
            assert_eq!(v.guild.as_ref().unwrap().days, 0);
            for (i, p) in v.ports.iter().enumerate() {
                zero[i] += u32::from(p.stock[0] == 0)
            }
            for (i, b) in balances(&g).into_iter().enumerate() {
                assert!(
                    b <= TARGET[i].max(start[i]),
                    "balance {i} unexpectedly grew to {b}"
                );
            }
            if turn % 10800 == 0 {
                balances_at.push(balances(&g));
                reload(&mut g);
            }
        }
        assert!(jobs.iter().all(|&n| n > 0));
        let v = g.voyage.as_ref().unwrap();
        let s = v.surplus.as_ref().unwrap();
        assert_eq!(s.recent.len(), 7);
        assert!(s.days >= 100 && s.settled[0] > 0 && s.settled[1] > 0 && s.settled[2] > 0);
        assert_eq!(zero, [0; 5]);
        assert!(v.carry_over("next".into()).unwrap().surplus.is_none());
        println!(
            "audit {}",
            json!({"seed":seed,"build":tick,"difficulty":d,"days":120,"start":start,"balances":balances_at,"settled":s.settled,"visits":s.visits,"jobs":jobs,"pending":s.pending,"foodEmpty":zero})
        );
    }
}

#[test]
fn deposits_incoming_cargo_and_prior_balance() {
    let mut g = end();
    let mut v = g.voyage.take().unwrap();
    g.speed = 0;
    assert!(!v.prefer_service(&g, 0, 5));
    assert!(v.prefer_service(&g, 0, 4));
    assert!(!v.prefer_service(&g, 0, 2));
    assert!(!v.prefer_service(&g, 1, 6));
    assert!(!v.prefer_service(&g, 1, 4));
    g.speed = 1;
    assert!(!v.prefer_service(&g, 1, 1));
    let person = &mut g.agents[1];
    person.bag.gold = 989;
    v.ledger.gold = 487;
    v.route_wages(1, person, 970, 477);
    assert_eq!(person.bag.gold, 970);
    assert_eq!(v.ledger.gold, 480);
    assert_eq!(v.surplus.as_ref().unwrap().pending, [7, 0, 0, 0, 19, 0]);
    let charge = v.ports[4].quote[0] + u32::from(!v.ports[4].route) * 3;
    v.ledger.food = 150;
    v.ledger.herb = 59;
    v.ports[4].stock[0] = 22;
    v.ports[4].patients = 2;
    assert!(v.trade(4, 0, 1, charge));
    v.ledger.food += 2;
    v.ledger.herb += 3;
    g.tick = (g.tick / 360 + 1) * 360;
    v.fund_services(&g, 151, 59);
    assert_eq!(
        (v.ledger.gold, v.ledger.food, v.ledger.herb),
        (480 - charge, 151, 60)
    );
    let time = g.tick;
    let s = v.surplus.as_ref().unwrap().clone();
    assert_eq!(s.settled, [7, 2, 2, 0, 19, 0]);
    assert_eq!(s.days, 1);
    assert_eq!(s.recent[0].stocked, 2);
    assert_eq!(s.recent[0].treated, 2);
    assert_eq!(v.ports[4].stock[0], 23);
    assert_eq!(v.ports[4].patients, 0);
    v.fund_services(&g, 0, 0);
    assert_eq!(*v.surplus.as_ref().unwrap(), s);
    for (at, yes) in [
        (time, false),
        (time + 1, true),
        (time + 360, true),
        (time + 361, false),
    ] {
        assert_eq!(v.pilot(4, at), yes);
        assert!(!v.pilot(3, at));
    }
    assert_eq!(v.service_info(&g).unwrap()["pilot"], 4);
    g.speed = 0;
    assert!(v.prefer_service(&g, 1, 5));
    assert!(v.pilot(4, time + 1));
    assert_eq!(v.guild.as_ref().unwrap().days, 0);
    let mut no = v.clone();
    no.guild = None;
    assert!(no.service_info(&g).is_none());
}

#[test]
fn accounting_reload_and_reject_corruption() {
    let mut g = end();
    g.speed = 1;
    let v = g.voyage.as_mut().unwrap();
    v.ledger.food = 125;
    v.ledger.herb = 61;
    v.ledger.gold = 600;
    v.warehouse = true;
    v.garden = true;
    for a in &mut g.agents {
        a.bag.gold = 960
    }
    let mut saw_pending = false;
    for _ in 0..360 * 10 {
        let before = balances(&g);
        let prev = g
            .voyage
            .as_ref()
            .unwrap()
            .surplus
            .clone()
            .unwrap_or_default();
        g.step();
        let after = balances(&g);
        assert_eq!(after, before);
        let mut actual = [0u64; 6];
        for (i, a) in g.agents.iter().enumerate() {
            let Some(id) = a.last_action else { continue };
            let site = &g.map.sites[id];
            let w = &a.reason;
            if let Some((_, tail)) = w.split_once(" · 港务 ") {
                let n = tail.parse::<u64>().unwrap();
                let tax = if site.kind == "village" {
                    w.split_once("入公账 ")
                        .unwrap()
                        .1
                        .split_whitespace()
                        .next()
                        .unwrap()
                        .parse::<u64>()
                        .unwrap()
                } else {
                    0
                };
                actual[0] += tax;
                actual[3 + i] += n - tax;
            }
        }
        if g.tick % 360 == 0 {
            actual[1] = 2;
            actual[2] = 2
        }
        let s = g
            .voyage
            .as_ref()
            .unwrap()
            .surplus
            .clone()
            .unwrap_or_default();
        for (k, n) in actual.iter().enumerate() {
            assert_eq!(
                s.pending[k] + s.settled[k],
                prev.pending[k] + prev.settled[k] + n
            )
        }
        if !saw_pending && !empty(&s.pending) {
            saw_pending = true;
            let mut plain = g.clone();
            let mut restored = g.clone();
            reload(&mut restored);
            for _ in 0..720 {
                plain.step();
                restored.step()
            }
            assert_eq!(
                serde_json::to_vec(&plain).unwrap(),
                serde_json::to_vec(&restored).unwrap()
            );
        }
        if g.tick % 360 == 0 {
            reload(&mut g)
        }
    }
    assert!(saw_pending);
    let v = g.voyage.as_mut().unwrap();
    let recent = &v.surplus.as_ref().unwrap().recent;
    assert_eq!(recent.len(), 7);
    for (k, value) in [
        ("port", json!(5)),
        ("treated", json!(10)),
        ("stocked", json!(99)),
        ("tick", json!(1)),
        ("pilot", json!(!recent[0].pilot)),
        ("amount", json!([0, 0, 0, 0, 0, 0])),
    ] {
        let mut bytes = serde_json::to_value(&g).unwrap();
        bytes["voyage"]["surplus"]["recent"][0][k] = value;
        assert!(
            storage::decode(&serde_json::to_vec(&bytes).unwrap()).is_err(),
            "{k}"
        );
    }
    g.schema = 14;
    assert!(storage::decode(&serde_json::to_vec(&g).unwrap()).is_err());
}

#[test]
fn gross_earnings_match_uncapped_twin() {
    let mut g = end();
    g.speed = 1;
    let v = g.voyage.as_mut().unwrap();
    v.ledger.gold = 475;
    v.ledger.food = 119;
    v.ledger.herb = 59;
    v.warehouse = true;
    v.garden = true;
    for a in &mut g.agents {
        a.bag.gold = 477
    }
    let mut twin = g.clone();
    twin.voyage.as_mut().unwrap().guild = None;
    let start = g.tick;
    loop {
        g.step();
        twin.step();
        let received = balances(&g);
        let gross = balances(&twin);
        let s = g
            .voyage
            .as_ref()
            .unwrap()
            .surplus
            .clone()
            .unwrap_or_default();
        for i in 0..6 {
            assert_eq!(
                u64::from(received[i]) + s.settled[i] + s.pending[i],
                u64::from(gross[i])
            );
            assert_eq!(received[i], gross[i].min(TARGET[i]));
        }
        if g.tick % 360 == 0 {
            assert_eq!(s.days, 1);
            assert!(s.settled[0] > 0 && s.settled[3..].iter().sum::<u64>() > 0);
            assert_eq!(&s.settled[1..3], &[1, 1]);
            println!(
                "twin {}",
                json!({"from":start,"to":g.tick,"received":received,"gross":gross,"routed":s.settled})
            );
            break;
        }
    }
}

#[test]
fn delivery_and_recall_keep_all_fees() {
    let mut g = end();
    let mut v = g.voyage.take().unwrap();
    v.ledger.gold = 973;
    v.ledger.food = 160;
    g.agents[0].hp = 100;
    g.tick = (g.tick / 360 + 1) * 360;
    let serial = v.contracts.serial;
    assert!(v.dispatch(&mut g, serial, 0, 0));
    assert!(v.recall_delivery(&mut g, serial + 1));
    assert_eq!((v.ledger.gold, v.ledger.food), (973, 160));
    assert!(v.dispatch(&mut g, serial + 1, 0, 0));
    for _ in 0..1200 {
        if v.contracts.current.is_none() {
            break;
        }
        g.tick += 1;
        v.courier(&mut g, true);
    }
    assert!(v.contracts.current.is_none());
    let award = v.contracts.past[0].reward;
    assert!(award > 0);
    assert_eq!((v.ledger.gold, v.ledger.food), (973 + award, 158));
    assert!(v.surplus.is_none());
    assert!(!v.recall_delivery(&mut g, serial + 2));
}

#[test]
fn low_stock_recovery_no_new_tax_and_pilot_in_a_storm() {
    let mut g = end();
    g.speed = 1;
    let v = g.voyage.as_mut().unwrap();
    v.warehouse = true;
    v.garden = true;
    v.ledger = Default::default();
    for a in &mut g.agents {
        a.bag = Default::default();
        a.energy = 0;
    }
    for p in &mut v.ports {
        p.stock = [0; 5];
        p.cash = 0;
    }
    for _ in 0..360 * 12 {
        g.step();
    }
    let v = g.voyage.as_ref().unwrap();
    assert_eq!((v.ledger.food, v.ledger.herb), (24, 24));
    assert!(v.ports.iter().all(|p| p.stock[0] > 0));
    assert!(g.agents.iter().all(|a| a.hp > 0));
    assert!(v.ledger.gold > 0);
    let mut v = g.voyage.take().unwrap();
    let mut plain = crate::harbors::Harbors::default();
    let mut active = plain.clone();
    // Isolate pilot service from a beacon recently lit by a traveler.
    let dark = g.tick.max(g.map.landmark(1, "tower").ready);
    let time = (dark / 360 + 1) * 360 + 30;
    assert!(g.map.landmark(1, "tower").ready <= time);
    v.ports[0].stock[0] = 30;
    v.ports[4].stock[0] = 0;
    for p in &mut v.ports[1..4] {
        p.stock[0] = 30
    }
    let mut old = v.ports.clone();
    plain.advance(&mut old, &mut g.map, time, true, [false; 5], None);
    active.advance(&mut v.ports, &mut g.map, time, true, [false; 5], Some(4));
    assert!(plain.sailings.is_empty() && plain.held == 1);
    assert_eq!(active.sailings[0].to, 4);
    assert_eq!(active.shipped, 5);
}
