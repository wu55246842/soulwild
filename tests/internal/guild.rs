use crate::{calling::Calling, sim::Game, storage, voyage::Voyage};
pub(crate) fn end() -> Game {
    let mut g = Game::new(741);
    let mut v = Voyage::new("subscriptions".into(), true, 1);
    v.callings = Some([0, 1, 2].map(Calling::new));
    v.harbors = Some(Default::default());
    v.alerts = Some(vec![]);
    v.rescues = Some(vec![]);
    v.journal = Some(Default::default());
    v.guild = Some(Default::default());
    assert!(!v.subscribe(0, 0, 0, 0));
    g.voyage = Some(v);
    g.schema = storage::LATEST;
    while g.voyage.as_ref().unwrap().ending.is_none() {
        g.step();
        assert!(g.tick < 8000);
    }
    g
}
#[test]
fn reserves_and_daily_idempotence() {
    let mut g = end();
    let mut v = g.voyage.take().unwrap();
    let day = g.tick / 360;
    assert!(!v.subscribe(g.tick, day + 1, 0, 1));
    assert!(!v.subscribe(g.tick, day, 0, 6));
    assert!(v.subscribe(g.tick, day, 0, 1));
    assert!(!v.subscribe(g.tick, day, 0, 2));
    assert!(!v.subscribe(g.tick, day, 1, 1));
    v.ledger.gold = 91;
    v.ledger.food = 22;
    v.ledger.herb = 15;
    for (a, x) in g.agents.iter_mut().zip([47, 48, 53]) {
        a.bag.gold = x;
    }
    g.tick = (day + 1) * 360;
    v.settle_guild(&mut g);
    v.settle_guild(&mut g);
    assert_eq!(v.guild.as_ref().unwrap().total, [1, 0, 1, 0, 0, 2]);
    assert_eq!([v.ledger.gold, v.ledger.food, v.ledger.herb], [90, 22, 14]);
    assert_eq!(g.agents[2].bag.gold, 51);
    assert!(v.subscribe(g.tick, day + 1, 1, 5));
    g.tick += 360;
    v.settle_guild(&mut g);
    assert_eq!(v.guild.as_ref().unwrap().days, 1);
    assert_eq!(g.agents[2].bag.gold, 51);
    let mut bad = v.guild.clone().unwrap();
    bad.recent[0].amount[5] += 1;
    assert!(!bad.valid(&v, g.tick));
    bad = v.guild.clone().unwrap();
    bad.first = Some(3);
    assert!(!bad.valid(&v, g.tick));
    bad = v.guild.clone().unwrap();
    bad.recent[0].tick = g.tick + 360;
    assert!(!bad.valid(&v, g.tick));
}
#[test]
fn benefits_apply_once_and_only_first_port_carries_over() {
    let base = end();
    for k in 0..5 {
        let mut g = base.clone();
        let mut v = g.voyage.take().unwrap();
        let control = v.carry_over("base".into()).unwrap();
        for (rev, port) in [k, (k + 1) % 5].into_iter().enumerate() {
            assert!(v.subscribe(g.tick, g.tick / 360, rev as u32, port));
            g.tick = (g.tick / 360 + 1) * 360;
            v.ledger.gold = 1050;
            v.ledger.food = 24;
            v.ledger.herb = 12;
            v.ports[port].patients = 4;
            for a in &mut g.agents {
                a.bag.gold = 48;
                a.hp = 80;
                a.energy = 50;
            }
            for p in &mut v.ports {
                p.route = false;
            }
            let before = g.map.landmark(1, "tower").ready.max(g.tick);
            v.settle_guild(&mut g);
            let h = v.guild.as_ref().unwrap();
            assert_eq!(h.funding[port], 240);
            assert_eq!(h.first, Some(k));
            assert!(h.valid(&v, g.tick));
            match port {
                0 => assert!(v.ports[0].route && g.map.landmark(1, "tower").ready == before + 360),
                1 => assert!(v.ports[1].clinic && v.ports[1].patients == 2),
                2 => assert!(g.agents.iter().all(|a| a.energy == 62)),
                3 => assert!(g.agents.iter().all(|a| a.hp == 88)),
                _ => assert!(v.ports.iter().all(|p| p.route)),
            }
        }
        let next = v.carry_over("next".into()).unwrap();
        assert_eq!(next.legacy.as_ref().unwrap().patron, Some(k));
        assert_eq!(next.ports[k].trust, control.ports[k].trust + 5);
        let b = &control.ledger;
        let a = &next.ledger;
        let extra = [
            a.food - b.food,
            a.herb - b.herb,
            a.ore - b.ore,
            a.wood - b.wood,
            u32::from(next.charts - control.charts),
        ];
        assert_eq!(
            extra,
            std::array::from_fn(|i| if k == i { [4, 2, 2, 3, 1][i] } else { 0 })
        );
        assert_eq!(next.guild, Some(Default::default()));
    }
}
#[test]
fn rotating_aftercare_survives_reload() {
    let mut g = end();
    g.speed = 1;
    let mut days = 0;
    for _ in 0..360 * 35 {
        if g.tick % 360 == 359 {
            assert!(g.voyage.as_mut().unwrap().subscribe(
                g.tick,
                g.tick / 360,
                days,
                (days % 5) as usize
            ));
            days += 1;
        }
        g.step();
        if g.tick % 360 == 0 {
            let bytes = serde_json::to_vec(&g).unwrap();
            g = storage::decode(&bytes).unwrap();
            assert_eq!(bytes, serde_json::to_vec(&g).unwrap());
        }
    }
    let h = g.voyage.unwrap().guild.unwrap();
    assert_eq!(h.days, 35);
    assert_eq!(h.recent.len(), 7);
    assert!(h.funding.iter().all(|v| *v >= 240));
}
