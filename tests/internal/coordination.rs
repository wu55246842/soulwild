use super::*;
use crate::pharmacy::{Offer, Order};

fn start(seed: u32, level: u8) -> Game {
    let mut g = scenario(9, seed, level);
    let mut v = g.voyage.take().unwrap();
    let plan = v.plan_project(&g, Work::Rounds).unwrap();
    assert!(v.start_recovery(&g, plan));
    v.auto = true;
    let day = v.recovery.as_ref().unwrap().first();
    g.voyage = Some(v);
    g.speed = 1;
    while g.tick + 1 < day {
        g.step();
    }
    restore(&g)
}
fn stock(v: &mut Voyage, queue: u32) {
    for p in &mut v.ports {
        p.patients = 0;
        p.stock[2] = 8;
    }
    v.ports[1].stock[2] = 30;
    v.ports[4].stock[2] = 6;
    v.ports[4].patients = queue;
    v.ports[4].clinic = true;
    v.ports[3].stock[2] = 3;
    v.ports[3].patients = 1;
}
fn quote(v: &Voyage, g: &Game, k: usize) -> Offer {
    let info = v.herb_info(g.tick).unwrap();
    serde_json::from_value(
        info["offers"]
            .as_array()
            .unwrap()
            .iter()
            .find(|o| o["to"] == k)
            .unwrap()
            .clone(),
    )
    .unwrap()
}
fn order(v: &mut Voyage, g: &Game, order: Order) -> bool {
    v.herb_order(g, g.tick / 360, 0, order)
}
#[test]
fn clinic_and_boat_cover_separate_queues_and_accept_reinforcements() {
    let mut g = start(741, 1);
    let mut v = g.voyage.take().unwrap();
    stock(&mut v, 2);
    let old = quote(&v, &g, 4);
    g.tick += 1;
    v.recovery_shift(&g);
    assert_eq!(v.after_rounds(4), (6, 0));
    assert_eq!(v.ports[4].patients, 2);
    assert!(!order(&mut v, &g, Order::Dispatch { offer: old }));
    let info = v.herb_info(g.tick).unwrap();
    assert_eq!(info["coordination"]["queue"], 0);
    assert_eq!(info["urgent"]["to"], 3);
    v.ports[4].patients = 5;
    let q = v.herb_info(g.tick).unwrap();
    assert_eq!(q["urgent"]["to"], 4);
    let offer = quote(&v, &g, 4);
    assert!(order(&mut v, &g, Order::Dispatch { offer }));
    g.voyage = Some(v);
    let mut g = restore(&g);
    let mut forged = serde_json::to_value(&g).unwrap();
    forged["voyage"]["harbors"]["pharmacy"]["manifest"]["rounds"]["start"] = json!(180);
    assert!(storage::decode(&serde_json::to_vec(&forged).unwrap()).is_err());
    for _ in 0..260 {
        g.step();
        if g.tick % 20 == 0 {
            g = restore(&g)
        }
    }
    restore(&g);
}
#[test]
fn ferry_first_preserves_shortages_and_ignores_covered_patients() {
    // With one patient left at each port, the lower reserve at 3 breaks the tie.
    for (waiting, other, dest, qty) in [(2, 1, 3, 1), (4, 1, 3, 1), (4, 0, 4, 1), (5, 1, 4, 2)] {
        let mut g = start(741, 1);
        let mut v = g.voyage.take().unwrap();
        stock(&mut v, waiting);
        v.ports[3].patients = other;
        let offer = quote(&v, &g, 4);
        assert!(order(&mut v, &g, Order::Dispatch { offer }));
        g.tick += 1;
        v.recovery_shift(&g);
        let d = v.recovery.as_ref().unwrap().days.last().unwrap();
        assert_eq!((d.to, d.amount), (dest, qty));
        assert_eq!(d.ferry.is_some(), dest == 4);
        assert_eq!(v.ports[4].patients, waiting);
        assert_eq!(v.ports[1].stock[2], 30 - 6 - qty);
        v.herb_step(&g);
        g.voyage = Some(v);
        restore(&g);
    }
}
fn measure(mut g: Game, boat_first: bool, cooperate: bool) -> (usize, u64, u32) {
    let mut v = g.voyage.take().unwrap();
    stock(&mut v, 2);
    if boat_first {
        let offer = quote(&v, &g, 4);
        assert!(order(&mut v, &g, Order::Dispatch { offer }));
    } else {
        assert!(order(&mut v, &g, Order::Automatic { enabled: true }));
    }
    g.tick += 1;
    // Reproduce independent dispatch by hiding only the other team's manifest
    // during the routing decision. Do not duplicate or roll back inventory.
    let saved = if !cooperate && boat_first {
        v.harbors.as_mut().unwrap().pharmacy.take()
    } else {
        None
    };
    v.recovery_shift(&g);
    if let Some(s) = saved {
        v.harbors.as_mut().unwrap().pharmacy = Some(s);
    }
    let saved = if !cooperate && !boat_first {
        v.recovery.take()
    } else {
        None
    };
    v.herb_step(&g);
    if let Some(job) = saved {
        v.recovery = Some(job);
    }
    let d = &v.recovery.as_ref().unwrap().days[0];
    let boat = v
        .harbors
        .as_ref()
        .unwrap()
        .pharmacy
        .as_ref()
        .unwrap()
        .inbound()
        .unwrap();
    let same = usize::from(d.to == boat.0);
    let mut wait = 0;
    for _ in 0..300 {
        wait += u64::from(v.ports[4].patients + v.ports[3].patients);
        g.tick += 1;
        v.open_recovery(g.tick);
        v.herb_step(&g);
    }
    (same, wait, v.ports[4].patients + v.ports[3].patients)
}
#[test]
fn three_difficulties_same_departures() {
    let mut before = (0, 0, 0);
    let mut after = (0, 0, 0);
    for level in 0..3 {
        let mut natural = [0, 0, 0];
        for seed in [741, 49283, 0, 19] {
            let mut g = start(seed, level);
            for boat_first in [false, true] {
                let a = measure(g.clone(), boat_first, false);
                let b = measure(g.clone(), boat_first, true);
                assert!(b.1 <= a.1);
                assert!(b.2 <= a.2);
                before.0 += a.0;
                before.1 += a.1;
                before.2 += a.2;
                after.0 += b.0;
                after.1 += b.1;
                after.2 += b.2;
            }
            let mut v = g.voyage.take().unwrap();
            assert!(order(&mut v, &g, Order::Automatic { enabled: true }));
            g.voyage = Some(v);
            for _ in 0..1180 {
                g.step();
                let v = g.voyage.as_ref().unwrap();
                if let Some(d) = v
                    .recovery
                    .as_ref()
                    .unwrap()
                    .days
                    .last()
                    .filter(|d| d.tick == g.tick && d.amount > 0)
                {
                    natural[0] += 1;
                    if v.ferry_inbound(d.to).is_some() {
                        natural[1] += 1;
                    }
                }
                natural[2] += v.ports.iter().map(|p| u64::from(p.patients)).sum::<u64>();
                if g.tick % 60 == 0 {
                    g = restore(&g)
                }
            }
            restore(&g);
        }
        println!("difficulty={level} unmodified ports: trips, simultaneous same target at departure, patient steps {natural:?}");
    }
    println!("controlled 24 pairs: same destination, patient steps, left waiting {before:?} -> {after:?}");
    assert_eq!(before.0, 24);
    assert_eq!(after.0, 0);
    assert!(after.1 < before.1);
    assert_eq!(after.2, 0);
}
