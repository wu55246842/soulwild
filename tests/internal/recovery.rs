use super::*;
use crate::{calling::Calling, storage};
fn restore(g: &Game) -> Game {
    storage::decode(&serde_json::to_vec(g).unwrap())
        .unwrap_or_else(|e| panic!("step {} E{}: {e}", g.tick, g.voyage.as_ref().unwrap().event))
}
fn stop(event: u8) -> Game {
    scenario(event, 741, 1)
}
fn scenario(event: u8, seed: u32, difficulty: u8) -> Game {
    let mut g = Game::new(seed);
    g.schema = storage::LATEST;
    let mut v = Voyage::new("works".into(), true, difficulty);
    v.callings = Some([0, 1, 2].map(Calling::new));
    v.harbors = Some(Default::default());
    v.alerts = Some(vec![]);
    v.rescues = Some(vec![]);
    v.journal = Some(Default::default());
    v.guild = Some(Default::default());
    v.pledges = Some(Default::default());
    g.voyage = Some(v);
    for _ in 0..5000 {
        g.step();
        let v = g.voyage.as_mut().unwrap();
        if v.event == event && v.waiting {
            v.auto = false;
            g.speed = 0;
            v.ledger.ore += 1;
            v.ledger.wood += 2;
            v.ledger.herb += 1;
            v.ledger.food += 1;
            return restore(&g);
        }
    }
    panic!("did not reach E{event}")
}
#[path = "coordination.rs"]
mod coordination;
#[test]
fn one_crew_across_two_decisions_and_replays() {
    let base = stop(9);
    for work in [Work::Pier, Work::Rounds] {
        let mut g = base.clone();
        let mut v = g.voyage.take().unwrap();
        let p = v.plan_project(&g, work).unwrap();
        let mut expected = v.ledger.clone();
        expected.pay(&p.cost);
        let mut stale = p.clone();
        stale.ready += 1;
        assert!(!v.start_recovery(&g, stale));
        v.ports[1].patients += 1;
        assert!(!v.start_recovery(&g, p.clone()));
        v.ports[1].patients -= 1;
        v.auto = true;
        assert!(!v.start_recovery(&g, p.clone()));
        v.auto = false;
        assert!(v.start_recovery(&g, p.clone()));
        assert_eq!(v.ledger, expected);
        assert!(!v.start_recovery(&g, p.clone()));
        assert!(v.recovery_offers(&g).is_none());
        g.voyage = Some(v);
        g = restore(&g);
        g.voyage.as_mut().unwrap().auto = true;
        g.speed = 8;
        let mut seen_ten = false;
        let mut seen_open = false;
        for _ in 0..4200 {
            g.step();
            let v = g.voyage.as_ref().unwrap();
            let job = v.recovery.as_ref().unwrap();
            if v.event == 10 && v.waiting && !seen_ten {
                seen_ten = true;
                let mut test = v.clone();
                test.auto = false;
                let mut paused = g.clone();
                paused.speed = 0;
                assert!(test.recovery_offers(&paused).is_none());
            }
            if g.tick == p.ready {
                seen_open = true;
                assert!(job.opening.is_some())
            }
            if g.tick == p.ready || g.tick + 1 == p.ready || g.tick % 360 == 0 {
                g = restore(&g);
            }
            if g.voyage.as_ref().unwrap().ending.is_some() {
                break;
            }
        }
        assert!(seen_ten && seen_open);
        g = restore(&g);
        let v = g.voyage.as_ref().unwrap();
        assert!(v.ending.is_some());
        let job = v.recovery.as_ref().unwrap();
        assert_eq!(job.days.len(), 3);
        assert!(v.recall(0).contains(work.title()));
        let raw = serde_json::to_value(&g).unwrap();
        for path in [
            "/voyage/recovery/plan/cost/gold",
            "/voyage/recovery/plan/event",
            "/voyage/recovery/plan/ready",
            "/voyage/recovery/days/0/tick",
            "/voyage/recovery/days/1/amount",
        ] {
            let mut bad = raw.clone();
            *bad.pointer_mut(path).unwrap() = json!(999);
            assert!(
                storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err(),
                "{path}"
            );
        }
    }
}
#[test]
fn mobile_clinic_rechecks_at_arrival_and_banks_unused_herbs() {
    let mut g = stop(9);
    let mut v = g.voyage.take().unwrap();
    let p = v.plan_project(&g, Work::Rounds).unwrap();
    assert!(v.start_recovery(&g, p.clone()));
    v.open_recovery(p.ready);
    g.tick = v.recovery.as_ref().unwrap().first();
    for port in &mut v.ports {
        port.patients = 0;
    }
    v.ports[4].patients = 4;
    v.ports[1].stock[2] = 10;
    let prior = (v.ports[4].spent[2], v.ports[4].stock[2]);
    v.recovery_shift(&g);
    let d = &v.recovery.as_ref().unwrap().days[0];
    assert_eq!((d.to, d.amount, d.arrival), (4, 2, None));
    assert_eq!(v.ports[1].stock[2], 8);
    let eta = d.eta;
    assert!(eta > g.tick);
    v.open_recovery(eta - 1);
    assert_eq!(v.ports[4].patients, 4);
    v.ports[4].patients = 1;
    v.open_recovery(eta);
    v.open_recovery(eta);
    assert_eq!(v.ports[4].patients, 0);
    assert_eq!(v.ports[4].spent[2], prior.0 + 1);
    assert_eq!(v.ports[4].stock[2], prior.1 + 1);
    v.ports[3].stock[2] = 5;
    v.ports[1].stock[2] = 14;
    for i in [0, 2, 4] {
        v.ports[i].stock[2] = 8;
    }
    g.tick += 360;
    v.recovery_shift(&g);
    let d = &v.recovery.as_ref().unwrap().days[1];
    assert_eq!((d.to, d.amount, d.queue), (3, 1, 0));
    v.open_recovery(d.eta);
    assert_eq!(v.ports[3].stock[2], 6);
    assert_eq!(v.ports[1].stock[2], 13);
    assert_eq!(v.recovery.unwrap().days[0].arrival, Some(1));
}
#[test]
fn delayed_offer_reserves_and_caps() {
    let mut g = stop(10);
    let mut v = g.voyage.take().unwrap();
    g.agents[1].persona.prompt = "绝不助人".into();
    let mut pier = v.clone();
    let p = pier.plan_project(&g, Work::Pier).unwrap();
    assert!(p.votes[1].is_none());
    pier.ledger.ore = 0;
    assert!(!pier.start_recovery(&g, p.clone()));
    pier.ledger.ore = 1;
    assert!(pier.start_recovery(&g, p.clone()));
    pier.ports[0].route = false;
    pier.open_recovery(p.ready - 1);
    assert!(!pier.ports[0].route);
    pier.open_recovery(p.ready);
    assert!(pier.ports[0].route);
    let day = pier.recovery.as_ref().unwrap().first();
    pier.ports[0].cash = 358;
    g.tick = day;
    pier.recovery_shift(&g);
    assert_eq!(pier.ports[0].cash, 360);
    pier.recovery_shift(&g);
    assert_eq!(pier.recovery.as_ref().unwrap().days.len(), 1);
    let p = v.plan_project(&g, Work::Rounds).unwrap();
    assert!(v.start_recovery(&g, p.clone()));
    v.ports[1].patients = 0;
    let prior = v.ports[1].stock[2];
    v.open_recovery(p.ready);
    v.open_recovery(p.ready + 1);
    assert_eq!(v.ports[1].stock[2], prior + 1);
    let day = v.recovery.as_ref().unwrap().first();
    v.ports[1].patients = 8;
    v.ports[1].stock[2] = 11;
    let spent = v.ports[1].spent[2];
    for n in 0..4 {
        g.tick = day + n * 360;
        v.recovery_shift(&g)
    }
    assert_eq!(v.ports[1].stock[2], 8);
    assert_eq!(v.ports[1].patients, 5);
    assert_eq!(v.ports[1].spent[2] - spent, 3);
    assert_eq!(v.recovery.as_ref().unwrap().days.len(), 3);
}
