use super::*;
use crate::{guild_tests::end, storage};
fn setup() -> (Game, Voyage) {
    let mut g = end();
    g.speed = 0;
    let mut v = g.voyage.take().unwrap();
    v.ledger.gold = 600;
    v.ledger.food = 300;
    v.ledger.herb = 100;
    (g, v)
}
#[test]
fn reserve_and_consent() {
    let (mut g, mut v) = setup();
    let base = v.ledger.clone();
    for k in 0..=1 {
        let fee = cost(k);
        let exact = Cargo {
            food: 24 + fee.food,
            gold: 90 + fee.gold,
            herb: 12 + fee.herb,
            ..Default::default()
        };
        for field in 0..3 {
            v.ledger = exact.clone();
            match field {
                0 => v.ledger.gold -= 1,
                1 => v.ledger.food -= 1,
                _ => v.ledger.herb -= 1,
            }
            assert!(v.quote_fair(&g, 0, k, 1).is_none());
        }
        v.ledger = exact;
        assert!(v.quote_fair(&g, 0, k, 1).is_some());
    }
    v.ledger = base;
    let mut offer = v.quote_fair(&g, 0, 1, 1).unwrap();
    offer.cost.gold = 0;
    assert!(!v.hold_fair(&mut g, offer));
    let busy = v.quote_fair(&g, 0, 0, 0).unwrap();
    g.speed = 8;
    assert!(!v.hold_fair(&mut g, busy));
    g.speed = 0;
    g.agents[0].persona.soul = "never help".into();
    assert!(v.quote_fair(&g, 0, 0, 0).is_none());
    assert!(v.fair.is_none());
    assert_eq!(v.ledger.gold, 600);
}
#[test]
fn five_ports_one_legacy_and_personal_memory() {
    let (mut g, mut v) = setup();
    let original = v.carry_over("base".into()).unwrap();
    let wallet = g.agents[1].bag.gold;
    g.agents[1].energy = 50;
    g.agents[1].hp = 49;
    for port in 0..5 {
        v.ports[port].stock[0] = 55;
        v.ports[port].patients = if port == 3 { 7 } else { 2 };
        let served = v.ports[port].served;
        let o = v.quote_fair(&g, port, port as u8 % 2, 1).unwrap();
        let mut stale = o.clone();
        stale.tick -= 1;
        assert!(!v.hold_fair(&mut g, stale));
        assert!(v.hold_fair(&mut g, o.clone()));
        assert!(!v.hold_fair(&mut g, o));
        if port % 2 == 0 {
            assert_eq!(v.ports[port].stock[0], 60);
        } else {
            assert_eq!(v.ports[port].served - served, if port == 3 { 7 } else { 2 });
            assert_eq!(v.ports[port].patients, 0);
            assert!(v.ports[port].clinic);
        }
        if port < 4 {
            assert!(v.fair.as_ref().unwrap().hometown().is_none());
        }
        g.voyage = Some(v);
        g = storage::decode(&serde_json::to_vec(&g).unwrap()).unwrap();
        v = g.voyage.take().unwrap();
    }
    assert_eq!(g.agents[1].bag.gold, wallet);
    assert_eq!((g.agents[1].hp, g.agents[1].energy), (100, 100));
    assert_eq!(
        (v.ledger.gold, v.ledger.food, v.ledger.herb),
        (288, 212, 76)
    );
    assert!(v.recall(1).contains("义诊夜"));
    assert!(!v.recall(0).contains("义诊夜"));
    let next = v.carry_over("future".into()).unwrap();
    assert_eq!(next.legacy.as_ref().unwrap().fair, Some(3));
    assert_eq!(next.ledger.food, original.ledger.food + 2);
    assert_eq!(next.ports[3].stock[0], original.ports[3].stock[0] + 8);
    assert_eq!(next.ports[3].trust, original.ports[3].trust + 6);
    assert!(next.fair.is_none());
    let mut bad = v.clone();
    bad.fair.as_mut().unwrap().invitations[0].port = 4;
    g.voyage = Some(bad);
    assert!(storage::decode(&serde_json::to_vec(&g).unwrap()).is_err());
    g.voyage = Some(v);
    g.schema = 13;
    assert!(storage::decode(&serde_json::to_vec(&g).unwrap()).is_err());
}
#[test]
fn fair_real_surplus_from_play() {
    let mut g = end();
    g.speed = 8;
    for _ in 0..360 * 85 {
        g.step();
        if g.tick % 360 != 0 {
            continue;
        }
        g.speed = 0;
        let mut v = g.voyage.take().unwrap();
        let count = v.fair.as_ref().map_or(0, |f| f.invitations.len());
        let fee = cost((count % 2) as u8);
        for (good, required) in [(0, 24 + fee.food), (2, 12 + fee.herb)] {
            let current = if good == 0 {
                v.ledger.food
            } else {
                v.ledger.herb
            };
            for _ in current..required {
                let Some((price, k)) = v
                    .ports
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| p.stock[good] > 4)
                    .map(|(j, p)| (p.quote[good] + 3 * u32::from(!p.route), j))
                    .min()
                else {
                    break;
                };
                if v.ledger.gold < price + 90 + fee.gold {
                    break;
                }
                assert!(v.trade(k, good, 1, price));
            }
        }
        if let Some(o) = v.quote_fair(&g, count, (count % 2) as u8, 1) {
            assert!(v.hold_fair(&mut g, o));
            assert!(reserved(&v.ledger));
            println!("port {} tick {} left {:?}", count, g.tick, v.ledger);
        }
        let done = v.fair.as_ref().is_some_and(|f| f.invitations.len() == 5);
        g.voyage = Some(v);
        g = storage::decode(&serde_json::to_vec(&g).unwrap()).unwrap();
        if done {
            return;
        }
        g.speed = 8;
    }
    panic!("no five-port surplus");
}
