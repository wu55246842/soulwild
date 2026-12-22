use super::*;
use crate::{calling::Calling, storage};

fn world(seed: u32) -> Game {
    let mut g = Game::new(seed);
    g.schema = storage::LATEST;
    let mut v = Voyage::new("census".into(), true, 1);
    v.callings = Some([0, 1, 2].map(Calling::new));
    v.harbors = Some(Default::default());
    v.start_living(&g);
    assert!(v.start_villages(&g));
    g.voyage = Some(v);
    g.speed = 0;
    g
}
fn census(g: &Game) -> &Villages {
    g.voyage
        .as_ref()
        .unwrap()
        .living
        .as_ref()
        .unwrap()
        .villages
        .as_ref()
        .unwrap()
}
fn reload(g: &Game) -> Game {
    storage::decode(&serde_json::to_vec(g).unwrap()).unwrap()
}

#[test]
fn three_seed_sixty_day_census() {
    for seed in [741, 19, 49283] {
        let mut g = world(seed);
        for day in 1..=60 {
            for _ in 0..360 {
                g.step();
            }
            assert!(
                g.voyage.as_ref().unwrap().valid(&g),
                "day {day} seed {seed}"
            );
            if day == 4 {
                let mut restored = reload(&g);
                let mut reference = g.clone();
                for _ in 0..2160 {
                    restored.step();
                    reference.step();
                }
                assert_eq!(json!(restored.voyage), json!(reference.voyage));
            }
        }
        let g = reload(&g);
        let c = census(&g);
        let n = c.residents.len();
        let moves = c.residents.iter().map(|r| r.moves).sum::<u32>();
        let bonds = c.residents.iter().filter(|r| r.rapport >= 3).count() / 2;
        let clients = c
            .residents
            .iter()
            .filter(|r| r.clients.iter().any(|&n| n >= 3))
            .count();
        let sites = c
            .districts
            .iter()
            .map(|d| d.built.iter().sum::<usize>())
            .sum::<usize>();
        let gifts = c.districts.iter().map(|d| d.sent).sum::<u32>();
        let v = g.voyage.as_ref().unwrap();
        println!("village seed={seed} n={n} moves={moves} bonds={bonds} sites={sites} clients={clients} gifts={gifts} towns={:?}",v.living.as_ref().unwrap().towns.clone().map(|p|p.residents));
        assert!(n > 60 && moves > 0 && bonds >= 25 && sites >= 5 && clients > 0 && gifts > 0);
        assert_eq!(v.event, 25);
    }
}

fn order(g: &mut Game, order: Order) -> bool {
    let mut v = g.voyage.take().unwrap();
    let ok = v.enterprise(g, order);
    g.voyage = Some(v);
    ok
}

#[test]
fn voluntary_moves_and_receipts() {
    let mut g = world(741);
    let build = |tick, plan| Order::Construct {
        tick,
        port: 0,
        plan,
    };
    let invite = |tick| Order::Invite {
        tick,
        port: 0,
        resident: 12,
    };
    assert!(!order(&mut g, build(3, 0)));
    assert!(!order(&mut g, build(0, 5)));
    assert!(!order(&mut g, invite(0)));
    assert!(order(&mut g, build(0, 0)));
    assert!(!order(&mut g, build(0, 0)));
    let mut g = reload(&g);
    assert_eq!(
        g.voyage.as_ref().unwrap().ports[0].stock,
        [30, 12, 12, 9, 3]
    );
    let mut v = g.voyage.take().unwrap();
    let mut l = v.living.take().unwrap();
    let c = l.villages.as_mut().unwrap();
    c.work(0, &mut v.ports[0], 360);
    assert_eq!(c.districts[0].beds(), 12);
    c.work(0, &mut v.ports[0], 720);
    assert_eq!(c.districts[0].beds(), 16);
    for t in [360, 720, 1080] {
        c.socialize(t);
    }
    let friend = c.residents[12].friend.unwrap();
    let money = v.ledger.gold;
    let cash = v.ports[1].cash;
    v.living = Some(l);
    g.tick = 1080;
    assert!(!v.enterprise(&mut g, invite(1080))); // Prefers a local friend.
    v.living.as_mut().unwrap().towns[0].health = 80;
    v.ports[0].route = false;
    assert!(!v.enterprise(&mut g, invite(1080)));
    v.ports[0].route = true;
    assert!(v.enterprise(&mut g, invite(1080)));
    assert!(!v.enterprise(&mut g, invite(1080)));
    assert_eq!(v.ledger.gold + 2, money);
    assert_eq!(v.ports[1].cash, cash + 2);
    let l = v.living.as_mut().unwrap();
    let c = l.villages.as_mut().unwrap();
    assert_eq!(c.residents[12].friend, Some(friend));
    assert_eq!((l.towns[0].residents, l.towns[1].residents), (13, 11));
    c.districts[0].built[3] = 1;
    v.ports[1].stock[0] = 0;
    c.relief(&mut l.towns, &mut v.ports, 1080);
    assert_eq!(v.ports[0].stock[0], 29);
    assert_eq!(v.ports[1].stock[0], 1);
    v.ports[1].stock[0] = 12;
    v.ports[1].stock[2] = 0;
    v.ports[1].patients = 5;
    c.relief(&mut l.towns, &mut v.ports, 1440);
    assert_eq!(v.ports[1].patients, 4);
    assert_eq!(v.ports[0].stock[2], 11);
    assert_eq!(c.districts[1].received, 2);
    c.migrate(&mut l.towns, &mut v.ports, 1800, 741);
    assert_eq!(c.residents[friend].home, 0);
    assert_eq!(c.stories.last().unwrap().kind, 9);
}

#[test]
fn growth_and_corrupt_saves() {
    let mut g = world(19);
    assert!(order(
        &mut g,
        Order::Construct {
            tick: 0,
            port: 0,
            plan: 2
        }
    ));
    let v = g.voyage.as_mut().unwrap();
    let l = v.living.as_mut().unwrap();
    l.villages.as_mut().unwrap().socialize(0);
    let bytes = json!(g);
    for (key, value) in [
        ("residents/0/friend", json!(0)),
        ("residents/0/rapport", json!(9)),
        ("residents/0/job", json!(10)),
        ("residents/0/home", json!(4)),
        ("districts/0/site/ready", json!(1)),
        ("districts/0/site/plan", json!(5)),
        ("districts/0/built/0", json!(4)),
        ("districts/0/received", json!(3)),
        ("stories/0/detail", json!(90)),
    ] {
        let mut data = bytes.clone();
        *data
            .pointer_mut(&format!("/voyage/living/villages/{key}"))
            .unwrap() = value;
        assert!(
            storage::decode(&serde_json::to_vec(&data).unwrap()).is_err(),
            "{key}"
        );
    }
    let mut old = bytes;
    old["schema"] = json!(19);
    assert!(storage::decode(&serde_json::to_vec(&old).unwrap()).is_err());
    old["voyage"]["living"]
        .as_object_mut()
        .unwrap()
        .remove("villages");
    old["voyage"]["living"]["towns"][0]["residents"] = json!(24);
    let mut migrated = storage::decode(&serde_json::to_vec(&old).unwrap()).unwrap();
    assert!(order(&mut migrated, Order::Organize { tick: 0 }));
    assert!(!order(&mut migrated, Order::Organize { tick: 0 }));
    let restored = reload(&migrated);
    assert_eq!(census(&restored).residents.len(), 72);
    assert_eq!(census(&restored).districts[0].beds(), 24);
}
