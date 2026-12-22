use super::*;
fn pay(g: &mut Game, i: usize) -> bool {
    order(
        g,
        Order::Recover {
            item: i,
            tick: g.tick,
        },
    )
}
fn assign(g: &mut Game, i: usize, gift: bool) -> bool {
    order(
        g,
        Order::Distribute {
            item: i,
            tick: g.tick,
            gift,
        },
    )
}
fn wallet(g: &Game) -> [u32; 6] {
    let v = g.voyage.as_ref().unwrap();
    let w = &v.ledger;
    [
        w.food,
        w.wood,
        w.herb,
        w.ore,
        w.gold,
        v.frontier.trip.as_ref().map_or(0, |t| t.energy),
    ]
}
fn depart(g: &mut Game, k: usize) {
    assert!(order(g, Order::Sail { island: k }), "depart {k}");
    sail(g);
}
fn land_at(g: &mut Game, k: usize, n: usize) {
    depart(g, k);
    assert!(order(g, Order::Walk { cell: SITES[n] }));
}
#[test]
fn return_finds() {
    // Open routes by actually landing, visiting three landmarks and returning.
    // Cash and survey supplies are preloaded. Fork each follow-up from that first survey.
    let mut g = world(741);
    let w = &mut g.voyage.as_mut().unwrap().ledger;
    w.ore = 3;
    w.herb = 3;
    w.wood = 3;
    w.food = 3;
    let mut records = vec![];
    for k in 0..7 {
        depart(&mut g, k);
        for n in [0, 2, 1] {
            assert!(order(&mut g, Order::Walk { cell: SITES[n] }));
            assert!(order(&mut g, Order::Investigate { choice: 0 }));
            assert!(!pay(&mut g, k * 3 + n));
        }
        assert!(order(&mut g, Order::Return));
        sail(&mut g);
        while g.tick < chart(&g).ready[k] {
            g.step()
        }
        g.speed = 0;
        g = reload(&g);
        for (n, plan) in finds::terms(k).into_iter().enumerate() {
            let i = k * 3 + n;
            let mut b = g.clone();
            land_at(&mut b, k, n);
            assert!(!pay(&mut b, i));
            let [need, cost, qty, crew, take, port, give, trust] = plan;
            if need < 2 {
                let mut wrong = b.clone();
                assert!(order(&mut wrong, Order::Investigate { choice: 1 - need }));
                assert!(!pay(&mut wrong, i));
            }
            assert!(order(
                &mut b,
                Order::Investigate {
                    choice: u8::from(need == 1)
                }
            ));
            assert!(!pay(&mut b, usize::MAX));
            let before = wallet(&b);
            let mut full = b.clone();
            let f = &mut full.voyage.as_mut().unwrap().frontier;
            f.finds.landed[i] = 3;
            f.visits[k] += 3;
            f.rare[k] += 3;
            f.gathered[k] += 3;
            full = reload(&full);
            assert!(!pay(&mut full, i));
            assert!(pay(&mut b, i), "item {i}, wallet {before:?}");
            assert!(!pay(&mut b, i));
            assert!(!assign(&mut b, i, false));
            let mut expected = before;
            expected[cost as usize] -= u32::from(qty);
            assert_eq!(wallet(&b), expected);
            b = reload(&b);
            assert!(order(&mut b, Order::Return));
            if i == 0 {
                let mut bad = serde_json::json!(&b);
                bad["voyage"]["frontier"]["trip"]["find"] = 999.into();
                assert!(storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err());
            }
            assert!(!pay(&mut b, i));
            assert_eq!(chart(&b).finds.landed[i], 0);
            b = reload(&b);
            sail(&mut b);
            b = reload(&b);
            assert_eq!(chart(&b).finds.landed[i], 1);
            assert_eq!(chart(&b).next_season().finds.landed[i], 1);
            let home = usize::from(HOME[k] - 1);
            let mut gift = b.clone();
            let p = &mut gift.voyage.as_mut().unwrap().ports[home];
            let raw = port as usize;
            p.stock[raw] = 61 - u32::from(give);
            assert!(!assign(&mut gift, i, true));
            let p = &mut gift.voyage.as_mut().unwrap().ports[home];
            p.stock[raw] -= 1;
            let rep = p.trust;
            let cash = wallet(&gift);
            assert!(assign(&mut gift, i, true));
            assert_eq!(wallet(&gift), cash);
            assert!(!assign(&mut gift, i, false));
            gift = reload(&gift);
            let p = &gift.voyage.as_ref().unwrap().ports[home];
            assert_eq!(p.stock[raw], 60);
            assert_eq!(p.trust, rep + (i32::from(trust)).min((100 - rep).max(0)));
            let mut ship = wallet(&b);
            ship[crew as usize] += u32::from(take);
            assert!(assign(&mut b, i, false));
            b = reload(&b);
            assert_eq!(ship, wallet(&b));
            assert!(!assign(&mut b, i, true));
            if i == 0 {
                let mut bad = serde_json::json!(&b);
                bad["voyage"]["frontier"]["finds"]["gifts"][0] = 1.into();
                assert!(storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err());
            }
            records.push(serde_json::json!({"item":i,"tick":b.tick,"visit":chart(&b).visits[k],"home":home,"terms":plan,"trust":p.trust-rep}));
        }
    }
    println!("FINDS {}", serde_json::json!(records));
}
