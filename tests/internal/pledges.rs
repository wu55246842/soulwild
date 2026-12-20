use crate::{
    bonds::THREADS,
    calling::Calling,
    pledges::{Pledges, RETURN},
    sim::Game,
    storage,
    voyage::Voyage,
};

fn start() -> Game {
    let mut g = Game::new(741);
    let mut v = Voyage::new("promises".into(), true, 1);
    v.callings = Some([0, 1, 2].map(Calling::new));
    v.harbors = Some(Default::default());
    v.alerts = Some(vec![]);
    v.rescues = Some(vec![]);
    v.journal = Some(Default::default());
    v.guild = Some(Default::default());
    v.pledges = Some(Pledges::default());
    g.voyage = Some(v);
    g.schema = storage::LATEST;
    g
}

fn reach(g: &mut Game, event: u8) {
    while g.voyage.as_ref().unwrap().event < event {
        assert!(g.tick < 6500);
        g.step();
    }
    *g = storage::decode(&serde_json::to_vec(g).unwrap()).unwrap();
}
#[test]
fn notice_replay_breach_and_stale_records() {
    let mut g = start();
    for n in 2..=9 {
        reach(&mut g, n);
        let mut v = g.voyage.take().unwrap();
        for (id, &(source, _, k, _)) in THREADS.iter().enumerate() {
            if n != source + 1 {
                continue;
            }
            assert!(v.correspond(&mut g, id, 0));
            assert!(!v.correspond(&mut g, id, 1));
            let rev = v.promise_version().unwrap();
            let old = v.ports[k].trust;
            assert!(!v.give_notice(g.tick, id, rev - 1));
            assert!(v.give_notice(g.tick, id, rev));
            assert_eq!(old - 2, v.ports[k].trust);
            assert!(!v.give_notice(g.tick, id, rev + 1));
        }
        g.voyage = Some(v);
    }
    for e in 10..=25 {
        reach(&mut g, e);
        let v = g.voyage.as_ref().unwrap();
        let p = v.pledges.as_ref().unwrap();
        for (id, &(_, _, k, i)) in THREADS.iter().enumerate() {
            assert_eq!(p.entries[id].missed.is_some(), e > RETURN[id]);
            assert_eq!(v.collateral(k, i), if e > RETURN[id] { 4 } else { 0 });
        }
    }
    let v = g.voyage.as_ref().unwrap();
    let p = v.pledges.as_ref().unwrap();
    assert_eq!(p.version, 18);
    let mut invalid = p.clone();
    invalid.entries[2].missed = Some(g.tick);
    assert!(!invalid.valid(v, g.tick));
    invalid = p.clone();
    invalid.entries[0].benefit = Some(g.tick);
    assert!(!invalid.valid(v, g.tick));
}
#[test]
fn follow_up_is_one_time_and_affects_actual_prices() {
    for (id, &(source, callback, k, i)) in THREADS.iter().enumerate() {
        let mut g = start();
        reach(&mut g, source + 1);
        let mut v = g.voyage.take().unwrap();
        assert!(v.correspond(&mut g, id, 0));
        assert!(v.give_notice(g.tick, id, 1));
        let mut d = crate::contracts::Delivery {
            deposit: 0,
            serial: 1,
            island: k,
            agent: i,
            origin: g.tick,
            due: g.tick + 55,
            reward: 8,
            delivered: Some(g.tick + 1),
            canceled: true,
        };
        v.record_arrival(&d);
        d.canceled = false;
        d.origin -= 1;
        v.record_arrival(&d);
        assert!(!v.letters[id].fulfilled);
        d.origin += 1;
        v.pledge_callbacks(callback, g.tick);
        v.record_arrival(&d);
        v.record_arrival(&d);
        assert!(v.pledge_ready(id));
        assert_eq!(v.promise_version(), Some(3));
        v.debt = 13;
        v.heir = Some(0);
        let before = (
            v.people[1].rope,
            v.people[2].rope,
            v.charts,
            v.ledger.herb,
            v.boats,
            v.ledger.ore,
            v.people[0].xp,
        );
        if id == 3 {
            assert_eq!([v.cost(18, 0).wood, v.cost(18, 1).wood], [6, 2]);
        }
        if id == 4 {
            assert_eq!(v.cost(15, 0).gold, 8);
        }
        for _ in 0..2 {
            v.pledge_callbacks(RETURN[id], g.tick + 2);
        }
        assert_eq!(v.promise_version(), Some(4));
        match id {
            0 => assert_eq!(
                [v.people[1].rope, v.people[2].rope],
                [before.0 + 1, before.1 + 1]
            ),
            1 => assert!(v.charts == before.2 + 1 && v.ports[4].route),
            2 => assert!(v.ledger.herb == before.3 + 2 && v.ports[1].patients == 0),
            3 => assert_eq!(v.boats, before.4 + 1),
            4 => assert_eq!(v.ledger.ore, before.5 + 2),
            _ => assert_eq!(v.people[0].xp, before.6 + 2),
        }
    }
}
#[test]
fn dispatch_must_follow_signature_even_when_paused() {
    let mut g = start();
    reach(&mut g, 2);
    let mut v = g.voyage.take().unwrap();
    assert!(v.dispatch(&mut g, 0, 0, 0));
    assert!(!v.correspond(&mut g, 4, 0));
    assert!(v.recall_delivery(&mut g, 1));
    assert!(v.correspond(&mut g, 4, 0));
    assert!(v.dispatch(&mut g, 1, 0, 0));
    g.voyage = Some(v);
    reach(&mut g, 25);
    let v = g.voyage.as_ref().unwrap();
    let p = v.pledges.as_ref().unwrap();
    assert_eq!(p.entries[4].order, Some(2));
    assert_eq!(p.entries[4].benefit, Some(v.history[14].tick));
    let mut bad = p.clone();
    bad.entries[4].order = Some(1);
    assert!(!bad.valid(v, g.tick));
}

#[test]
fn medicine_is_checked_before_auto_signing() {
    let mut g = start();
    reach(&mut g, 3);
    let mut v = g.voyage.take().unwrap();
    v.ledger.herb = 1;
    g.agents[1].mind.nature = "仁慈".into();
    assert_eq!(v.advice(&g, 2), 2);
    v.ledger.herb = 2;
    assert_eq!(v.advice(&g, 2), 0);
    v.ledger.herb = 0;
    g.agents[1].mind.nature = "精明".into();
    v.ledger.gold = 40;
    assert_eq!(v.advice(&g, 2), 1);
    assert!(v.correspond(&mut g, 2, 0));
    assert_eq!(v.ledger.gold, 40);
}

#[test]
fn revocation_preserves_signed_receipts() {
    let mut g = start();
    let v = g.voyage.as_mut().unwrap();
    assert!(!v.set_mandate(0, 0, false));
    assert!(v.set_mandate(0, 0, true));
    assert!(!v.set_mandate(0, 0, false));
    reach(&mut g, 12);
    let v = g.voyage.as_mut().unwrap();
    let rev = v.promise_version().unwrap();
    assert!(rev > 0);
    assert!(!v.set_mandate(0, 1, false));
    assert!(v.set_mandate(rev, 1, false));
    assert!(!v.set_mandate(rev, 0, true));
    let signed = v
        .pledges
        .as_ref()
        .unwrap()
        .entries
        .clone()
        .map(|r| r.signed);
    assert!(v
        .pledges
        .as_ref()
        .unwrap()
        .entries
        .iter()
        .any(|r| r.via_agent));
    reach(&mut g, 25);
    let v = g.voyage.unwrap();
    assert!(!v.pledges.as_ref().unwrap().delegate);
    assert_eq!(signed, v.pledges.unwrap().entries.map(|r| r.signed));
}
