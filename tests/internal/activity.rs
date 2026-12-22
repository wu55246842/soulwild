use crate::{sim::Game, voyage::Voyage};

fn ready(kind: &str) -> Game {
    let mut g = Game::new(741);
    g.voyage = Some(Voyage::new("activity".into(), true, 1));
    let id = g.map.sites.iter().position(|s| s.kind == kind).unwrap();
    let a = &mut g.agents[0];
    a.pos = g.map.sites[id].pos;
    a.dest = Some(id);
    a.history = vec![a.pos];
    g
}

#[test]
fn nine_actions_link_the_correct_site_and_final_wallet() {
    for kind in [
        "wood", "herb", "ore", "fish", "food", "village", "tower", "wolf", "ruin",
    ] {
        let mut g = ready(kind);
        let a = &mut g.agents[0];
        a.bag.gold = 47;
        a.bag.wood = 2;
        a.bag.ore = 1;
        let site = a.dest.unwrap();
        let v = g.voyage.as_mut().unwrap();
        v.people[0].armor = 1;
        v.people[0].lamp = 1;
        g.step();
        let a = &g.agents[0];
        let r = a.activities.front().unwrap();
        assert_eq!((r.pos, r.tick, r.site), (a.pos, 1, Some(site)));
        assert_eq!(r.kind, kind);
        assert_eq!(r.change[0], i64::from(a.bag.gold) - 47);
        assert_eq!(r.change[7], i64::from(a.hp) - 100);
        if kind == "ruin" {
            assert!(a.log[0].text.contains("生命 -3，探灯寻宝 +6 金"));
        }
        match kind {
            "fish" => assert_eq!(&r.change[..2], &[0, 3]),
            "tower" => assert_eq!(&r.change[2..4], &[-2, -1]),
            "ruin" => assert_eq!((r.change[0], r.change[7]), (6, -3)),
            "village" => assert!(r.change[0] > 0),
            _ => {}
        }
        assert!(g.agents[1].activities.is_empty());
    }
}

#[test]
fn meal_and_harvest_are_separate_even_on_one_tick() {
    let mut g = ready("food");
    g.agents[0].energy = 5;
    g.step();
    let a = &g.agents[0];
    assert_eq!(a.activities.len(), 2);
    let (work, meal) = (&a.activities[0], &a.activities[1]);
    assert_eq!(
        (
            meal.kind.as_str(),
            meal.site,
            meal.change[1],
            meal.change[8]
        ),
        ("meal", None, -1, 52)
    );
    assert_eq!(
        (work.kind.as_str(), work.change[1], work.change[8]),
        ("food", 4, -4)
    );
    assert_eq!((a.bag.food, a.energy), (5, 53));
}

#[test]
fn camp_and_shortage_do_not_claim_work_rewards() {
    let mut g = ready("tower");
    g.agents[0].energy = 0;
    g.agents[0].bag.food = 0;
    g.step();
    assert_eq!(g.agents[0].activities[0].kind, "camp");
    assert_eq!(g.agents[0].activities[0].change[8], 57);
    for _ in 0..11 {
        g.step()
    }
    let a = &g.agents[0];
    assert_eq!(a.activities[0].kind, "shortage");
    assert_eq!(a.activities[0].change[0], 0);
    assert_eq!(a.activities.len(), 2);
}

#[test]
fn five_receipts_only_and_no_save_or_plan_leakage() {
    let mut g = Game::new(741);
    for _ in 0..750 {
        g.step()
    }
    assert!(g.agents.iter().all(|a| a.activities.len() == 5));
    let state = serde_json::to_string(&g).unwrap();
    assert!(!state.contains("activities"));
    let mut restored: Game = serde_json::from_str(&state).unwrap();
    assert!(restored.agents.iter().all(|a| a.activities.is_empty()));
    for _ in 0..250 {
        g.step();
        restored.step();
    }
    assert_eq!(
        serde_json::to_value(&g).unwrap(),
        serde_json::to_value(&restored).unwrap()
    );
}

#[test]
fn one_return_per_harvest_cooldown_kept_and_route_survives_reload() {
    for k in 0..5 {
        let mut g = ready("food");
        g.step();
        let from = g.agents[0].pos;
        let time = g.agents[0].tired;
        let before = g.agents[0].bag.gold;
        let mut edited=g.clone();
        edited.agents[0].revision+=1;
        assert!(!edited.return_to_port(0, k, 1, 0));
        assert!(!g.return_to_port(0, k, 1, 2));
        assert!(!g.return_to_port(0, k, 0, 0));
        assert!(!g.return_to_port(0, 5, 1, 0));
        assert!(g.return_to_port(0, k, 1, 0));
        assert_eq!(g.agents[0].tired, time);
        assert_eq!(g.agents[0].pos, from);
        assert_eq!(g.agents[0].bag.gold, before);
        assert_eq!(g.agents[0].bag.food, 6);
        assert!(!g.return_to_port(0, k, 1, 0));
        let mut copy: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
        assert!(!copy.return_to_port(0, k, 1, 0));
        let stop = copy.map.landmark(k as u8+1, "village").pos;
        assert_eq!(copy.agents[0].path.first(), Some(&stop));
        let mut landed = false;
        for _ in 0..500 {
            copy.step();
            if let Some(r) = copy.agents[0].activities.front().filter(|r| r.market.is_some()) {
                assert_eq!(r.pos, stop);
                landed = true;
                break;
            }
        }
        assert!(landed);
    }
}

#[test]
fn market_receipt_accounts_for_meals_shortages_capacity_and_gifts() {
    for (cash,stock,sold) in [(0,30,0),(2,30,2),(140,79,1),(140,30,3)] {
        let mut g=ready("village");
        let a=&mut g.agents[0];
        a.energy=1;
        a.bag.food=6;
        let k=g.map.sites[a.dest.unwrap()].island as usize-1;
        let p=&mut g.voyage.as_mut().unwrap().ports[k];
        p.cash=cash;
        p.stock[0]=stock;
        g.step();
        let a=&g.agents[0];
        let (trade,meal)=(&a.activities[0],&a.activities[1]);
        assert_eq!(meal.change[1],-1);
        assert_eq!(trade.change[1],-i64::from(sold));
        let result=serde_json::to_value(trade).unwrap();
        let m=&result["market"];
        assert_eq!(m["stock_before"][0],stock);
        assert_eq!(m["stock_after"][0],stock+sold as u32);
        assert_eq!(m["sold"][0],sold);
        assert_eq!(m["unsold"][0],3-sold);
        assert_eq!(m["sale"],sold);
        assert_eq!(a.bag.food,5-sold as u32);
    }
    let mut g=ready("village");
    let a=&mut g.agents[0];
    a.mind.aim="助人".into();
    a.bag.herb=4;
    g.step();
    let trade=&g.agents[0].activities[0];
    let result=serde_json::to_value(trade).unwrap();
    let m=&result["market"];
    assert_eq!(m["sold"][2],0);
    assert_eq!(m["gifts"],4);
    assert_eq!(m["trust"],2);
    assert_eq!(m["treated"],1);
    assert_eq!(m["stock_before"][2],12);
    assert_eq!(m["stock_after"][2],16);
    assert_eq!(m["grant"],8);
    assert_eq!(m["personal"],6);
    assert_eq!(m["public"],2);
    assert_eq!(trade.change[4],-4);
}
