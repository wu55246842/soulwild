use super::*;
use crate::{calling::Calling, storage};
fn world(seed: u32) -> Game {
    let mut g = Game::new(seed);
    g.schema = storage::LATEST;
    let mut v = Voyage::new("lives".into(), true, 1);
    v.callings = Some([0, 1, 2].map(Calling::new));
    v.harbors = Some(Default::default());
    v.start_living(&g);
    g.voyage = Some(v);
    g.speed = 0;
    g
}
fn order(g: &mut Game, i: usize, j: usize, k: usize, shared: bool) -> bool {
    let mut v = g.voyage.take().unwrap();
    let result = v.enterprise(
        g,
        Order::Back {
            event: v.event,
            tick: g.tick,
            owner: i,
            partner: j,
            port: k,
            shared,
        },
    );
    g.voyage = Some(v);
    result
}
fn restore(g: &Game) -> Game {
    storage::decode(&serde_json::to_vec(g).unwrap()).unwrap()
}
#[test]
fn ambitions_respect_restrictions_and_actual_planning() {
    let mut g = world(741);
    let mut v = g.voyage.take().unwrap();
    let mut l = v.living.take().unwrap();
    assert_eq!(l.people[0].goal, Goal::Scout);
    assert_eq!(l.people[1].goal, Goal::Heal);
    g.agents[0].persona.soul = "仁慈，绝不探险，绝不经商".into();
    g.agents[0].mind = Mind::fallback(&g.agents[0].persona);
    l.reflect(&mut v, &g, 0);
    assert!(!matches!(l.people[0].goal, Goal::Scout | Goal::Trade));
    v.living = Some(l);
    g.agents[0].decisions = 1;
    assert_eq!(v.vocation(&g.agents[0], 1), Some("herb"));
    g.agents[0].hp = 35;
    assert!(v.vocation(&g.agents[0], 1).is_none());
}
#[test]
fn same_port_two_decisions_with_distinct_future_returns() {
    let mut initial = world(741);
    for a in &mut initial.agents {
        a.bag.gold = 18;
    }
    let mut outcomes = vec![];
    for shared in [true, false] {
        let mut g = initial.clone();
        assert!(order(&mut g, 0, 1, 4, shared));
        assert!(!order(&mut g, 0, 2, 3, true));
        assert_eq!(g.voyage.as_ref().unwrap().ledger.gold, 9);
        let mut g = restore(&g);
        let mut v = g.voyage.take().unwrap();
        assert!(!v.life_memory(2).contains("资助"));
        assert!(v.life_memory(1).contains("资助"));
        v.ports[4].stock[2] = 0;
        v.ports[4].patients = 6;
        v.ports[1].stock[2] = 50;
        let sum = |v: &Voyage, g: &Game| {
            v.ledger.gold
                + g.agents.iter().map(|a| a.bag.gold).sum::<u32>()
                + v.ports.iter().map(|p| p.cash).sum::<u32>()
        };
        let total = sum(&v, &g);
        g.tick = 180;
        v.economy_step(&mut g);
        let c = &v.living.as_ref().unwrap().convoys[0];
        assert_eq!((c.owner, c.to, c.good), (0, 4, 2));
        assert_eq!(c.helper, shared.then_some(1));
        assert_eq!(sum(&v, &g), total);
        let amount = c.qty;
        g.voyage = Some(v);
        let mut g = restore(&g);
        let mut v = g.voyage.take().unwrap();
        let mut l = v.living.take().unwrap();
        while !l.convoys.is_empty() {
            g.tick += 1;
            l.sail(&mut v, &mut g);
        }
        assert_eq!(sum(&v, &g), total);
        assert_eq!(v.ports[4].stock[2] + u32::from(shared), amount);
        assert_eq!(l.pacts[0].deliveries, 1);
        assert_eq!(l.pacts[0].returned, if shared { 1 } else { 2 });
        assert_eq!(v.ports[4].patients, if shared { 5 } else { 6 });
        outcomes.push((v.people[1].trust[0], g.agents[1].bag.gold, v.ledger.gold));
        v.living = Some(l);
        g.voyage = Some(v);
        let copy = restore(&g);
        assert_eq!(json!(copy.voyage), json!(g.voyage));
        let mut fresh = world(1);
        let mut next = fresh.voyage.take().unwrap();
        next.living = None;
        next.living_legacy(g.voyage.as_ref().unwrap(), &fresh);
        assert_eq!(next.people[0].trust[1], if shared { 4 } else { -4 });
        assert_eq!(
            next.living.unwrap().people[0].stall,
            if shared { None } else { Some(4) }
        );
    }
    assert!(
        outcomes[0].0 > outcomes[1].0
            && outcomes[0].1 > outcomes[1].1
            && outcomes[0].2 < outcomes[1].2
    );
}
#[test]
fn rejects_stale_forbidden_and_corrupted_assets() {
    let mut g = world(0);
    assert!(!order(&mut g, 0, 0, 0, true));
    assert!(!order(&mut g, 3, 0, 0, true));
    g.speed = 1;
    assert!(!order(&mut g, 0, 1, 0, true));
    g.speed = 0;
    g.agents[0].persona.soul = "绝不经商".into();
    assert!(!order(&mut g, 0, 1, 0, true));
    assert!(order(&mut g, 2, 1, 0, true));
    let raw = json!(g);
    for (key, value) in [
        ("/schema", json!(18)),
        ("/voyage/living/pacts/0/owner", json!(9)),
        ("/voyage/living/pacts/0/returned", json!(30)),
        ("/voyage/living/people/1/paid", json!(2)),
        ("/voyage/living/towns/0/residents", json!(255)),
    ] {
        let mut f = raw.clone();
        *f.pointer_mut(key).unwrap() = value;
        assert!(
            storage::decode(&serde_json::to_vec(&f).unwrap()).is_err(),
            "{key}"
        );
    }
}
#[test]
fn sixty_day_economy_and_deterministic_restart() {
    for seed in [741, 19, 49283] {
        let mut g = world(seed);
        assert!(order(&mut g, 1, 0, 4, true));
        let mut snapshot = false;
        let mut deliveries = 0;
        for _ in 0..60 * 360 {
            g.step();
            let v = g.voyage.as_ref().unwrap();
            let l = v.living.as_ref().unwrap();
            if !l.convoys.is_empty() && !snapshot {
                let mut copy = restore(&g);
                let mut reference = g.clone();
                for _ in 0..440 {
                    copy.step();
                    reference.step();
                }
                assert_eq!(
                    json!(copy.voyage.as_ref().unwrap().living),
                    json!(reference.voyage.as_ref().unwrap().living)
                );
                snapshot = true;
            }
            if g.tick % 360 == 0 {
                assert!(l.valid(v, &g), "invalid day {}", g.tick / 360);
                assert!(v.valid(&g), "journey invalid {}", g.tick);
                let count = l.people.iter().map(|p| p.trips).sum::<u32>();
                assert!(count >= deliveries);
                deliveries = count;
            }
        }
        let g = restore(&g);
        let v = g.voyage.as_ref().unwrap();
        let l = v.living.as_ref().unwrap();
        println!("economy seed={seed} tick={} event={} trips={deliveries} openings={:?} wages={:?} goals={:?} residents={:?} delays={:?}",g.tick,v.event,l.people.clone().map(|p|p.openings),l.people.clone().map(|p|p.wages),l.people.clone().map(|p|p.mastered.iter().sum::<u32>()),l.towns.clone().map(|t|t.residents),l.people.clone().map(|p|p.delayed));
        assert!(snapshot && deliveries > 5 && v.event == 25 && g.tick == 21600);
        assert!(l.people.iter().any(|p| p.openings > 0));
        assert!(l.people.iter().any(|p| p.wages > 0));
        assert!(l.people.iter().all(|p| p.mastered.iter().sum::<u32>() > 0));
        assert!(l.towns.iter().any(|t| t.residents != 12));
    }
}

#[test]
fn real_shops_pay_rent_close_and_can_reopen() {
    let mut g = world(741);
    let mut v = g.voyage.take().unwrap();
    let cash = v.ports[4].cash;
    g.agents[0].bag.gold = 12;
    g.tick = 360;
    v.economy_step(&mut g);
    let l = &v.living.as_ref().unwrap().people[0];
    assert_eq!(l.stall, Some(4));
    assert_eq!(v.ports[4].cash, cash + 6);
    g.tick = 720;
    g.agents[0].bag.gold = 2;
    v.economy_step(&mut g);
    assert_eq!(v.living.as_ref().unwrap().people[0].closures, 1);
    g.tick = 1080;
    g.agents[0].bag.gold = 20;
    v.economy_step(&mut g);
    assert_eq!(v.living.as_ref().unwrap().people[0].openings, 2);
    assert_eq!(v.living.as_ref().unwrap().people[0].rent, 12);
}
#[test]
fn loss_storm_and_corrupt_convoy_are_observable() {
    let mut g = world(741);
    g.agents[0].bag.gold = 30;
    let mut v = g.voyage.take().unwrap();
    v.ports[1].stock[2] = 45;
    v.ports[3].stock[2] = 0;
    g.tick = 180;
    v.economy_step(&mut g);
    g.voyage = Some(v);
    let raw = json!(g);
    for (field, value) in [
        ("qty", json!(0)),
        ("path", json!([999999])),
        ("owner", json!(1)),
        ("delay", json!(400)),
    ] {
        let mut bad = raw.clone();
        bad["voyage"]["living"]["convoys"][0][field] = value;
        assert!(storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
    let mut v = g.voyage.take().unwrap();
    let mut l = v.living.take().unwrap();
    let k = l.convoys[0].to;
    v.ports[k].cash = 0;
    v.ports[k].route = false;
    while !l.convoys.is_empty() {
        g.tick += 1;
        l.sail(&mut v, &mut g);
    }
    assert!(l.people[0].last < 0 && l.people[0].delayed > 0 && l.people[0].losses == 1);
}
#[test]
fn earned_profession_recognition_requires_multiple_days() {
    let mut g = world(741);
    let mut v = g.voyage.take().unwrap();
    let mut l = v.living.take().unwrap();
    let initial = v.ports[4].trust;
    for t in [180, 540, 900] {
        g.tick = t;
        l.people[0].goal = Goal::Scout;
        l.people[0].progress = Goal::Scout.target();
        l.reflect(&mut v, &g, 0);
    }
    assert_eq!(l.people[0].honors[0], 1);
    assert_eq!(v.ports[4].trust, initial + 3);
    assert_eq!(v.people[0].xp, 6);
}

#[test]
fn chosen_family_needs_time_consent_and_shared_work() {
    let mut g = world(741);
    assert!(order(&mut g, 0, 1, 2, true));
    let mut v = g.voyage.take().unwrap();
    let mut l = v.living.take().unwrap();
    l.pacts[0].deliveries = 3;
    l.people[0].trips = 3;
    g.agents[0].bag.gold = 20;
    g.tick = 360;
    l.kin(&mut v, &mut g);
    assert!(l.pacts[0].household.is_none());
    g.tick = 720;
    let original = g.agents[1].persona.clone();
    g.agents[1].persona.prompt = "I will live alone".into();
    l.kin(&mut v, &mut g);
    assert!(l.pacts[0].household.is_none());
    g.agents[1].persona = original;
    l.kin(&mut v, &mut g);
    assert_eq!(l.pacts[0].household, Some(720));
    assert_eq!((g.agents[0].bag.gold, g.agents[1].bag.gold), (18, 2));
    assert_eq!(l.pacts[0].aid, 2);
    assert!(l.valid(&v, &g));
}
#[test]
fn autonomous_households_and_rivalry_survive_two_chapters() {
    for shared in [true, false] {
        let mut g = world(741);
        assert!(order(&mut g, 1, 0, 4, shared));
        for _ in 0..10800 {
            g.step();
        }
        let g = restore(&g);
        let v = g.voyage.as_ref().unwrap();
        let l = v.living.as_ref().unwrap();
        let p = &l.pacts[0];
        println!("consequences shared={shared} event={} deliveries={} returns={} family={:?} contests={} honors={:?}",v.event,p.deliveries,p.returned,p.household,p.contests,l.people.clone().map(|x|x.honors.iter().sum::<u32>()));
        assert_eq!(v.event, 25);
        assert!(p.deliveries > 0 && p.returned > 0);
        if shared {
            assert!(p.household.is_some());
        } else {
            assert!(p.contests > 0);
        }
    }
}

#[test]
fn hungry_ports_cannot_afford_recovery_until_they_have_grain() {
    let mut g = world(19);
    let mut v = g.voyage.take().unwrap();
    let k = 0;
    v.living.as_mut().unwrap().towns[k].health = 30;
    v.ports[k].stock = [0; 5];
    v.ports[k].patients = 5;
    g.tick = 360;
    v.economy_step(&mut g);
    let town = &v.living.as_ref().unwrap().towns[k];
    assert!(!town.nursery);
    let low = town.health;
    let before = v.ports[k].patients;
    v.ports[k].stock[0] = 20;
    for day in 2..=5 {
        g.tick = day * 360;
        v.economy_step(&mut g);
    }
    assert!(v.ports[k].patients < before);
    assert!(v.living.as_ref().unwrap().towns[k].health > low);
}
