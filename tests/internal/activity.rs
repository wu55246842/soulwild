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
