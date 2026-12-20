use crate::{brain, sim::*, start_model, world::*};
use std::path::Path;

fn persona(soul: &str, prompt: &str) -> Persona {
    Persona {
        name: "旅人".into(),
        soul: soul.into(),
        prompt: prompt.into(),
    }
}
fn destination(game: &Game, index: usize) -> &str {
    &game.map.sites[game.agents[index].dest.unwrap()].kind
}

#[test]
fn named_destination_crosses_water() {
    let mut g = Game::new(741);
    g.agents[0].change(persona("好奇", "去松针湾探索遗迹"), 0);
    g.step();
    let a = &g.agents[0];
    assert_eq!(g.map.sites[a.dest.unwrap()].name, "失落花园");
    assert!(a.path.iter().any(|&p| g.map.tiles[p] < 2));
    for _ in 0..200 {
        g.step();
    }
    assert!(g.agents[0].log.iter().any(|e| e.text.contains("失落花园")));
}

#[test]
fn gameplay_report() {
    let mut g = Game::new(741);
    let mut counts = vec![std::collections::BTreeMap::new(); 3];
    let mut idle = [0; 3];
    let mut last = [0; 3];
    for _ in 0..50000 {
        let before = g
            .agents
            .iter()
            .map(|a| (a.dest, a.decisions))
            .collect::<Vec<_>>();
        g.step();
        for (i, a) in g.agents.iter().enumerate() {
            if a.decisions > before[i].1 {
                let key = before[i]
                    .0
                    .map(|id| g.map.sites[id].kind.clone())
                    .unwrap_or_else(|| "same".into());
                *counts[i].entry(key).or_insert(0u32) += 1;
                idle[i] = idle[i].max(g.tick - last[i]);
                last[i] = g.tick;
            }
        }
    }
    for (i, a) in g.agents.iter().enumerate() {
        println!(
            "{} {:?} max_gap={} gold={} renown={}",
            a.persona.name, counts[i], idle[i], a.bag.gold, a.bag.renown
        );
        if i == 1 {
            assert!(g
                .map
                .sites
                .iter()
                .filter(|s| s.kind == "village")
                .all(|s| s.level > 300));
        }
        if i == 0 {
            assert!(counts[i]["ruin"] > 500 && counts[i]["fish"] < 100);
        }
        assert!(idle[i] < 350);
    }
}

#[test]
fn islands_are_reachable() {
    let m = Map::generate(741);
    assert_eq!(m.tiles.len(), N);
    assert_eq!(m.sites.iter().filter(|s| s.kind == "village").count(), 5);
    assert_eq!(m.sites.len(), 147);
    let start = m.sites[0].pos;
    for site in &m.sites {
        let mut p = start;
        for q in m.path(p, site.pos).into_iter().rev() {
            assert_eq!(distance(p, q), 1);
            p = q;
        }
        assert_eq!(p, site.pos);
    }
}

#[test]
fn income_strategy_depends_on_soul() {
    let mut g = Game::new(741);
    for (a, s) in g.agents.iter_mut().zip(["谨慎", "勇敢", "精明"]) {
        a.change(persona(s, "赚钱"), 0);
    }
    g.step();
    assert_eq!(
        [destination(&g, 0), destination(&g, 1), destination(&g, 2)],
        ["fish", "wolf", "ore"]
    );
    for _ in 0..500 {
        g.step();
    }
    assert!(g.agents.iter().all(|a| a.bag.gold > 0));
    assert!(g.agents[1].bag.hunts > 0);
    assert_eq!(g.agents[0].bag.hunts, 0);
}

#[test]
fn editing_changes_the_route_immediately() {
    let mut g = Game::new(1234);
    g.step();
    assert_eq!(destination(&g, 0), "ruin");
    let a = &mut g.agents[0];
    a.change(persona("勇敢", "别去打猎，改去捕鱼"), 1);
    assert!(a.path.is_empty() && a.dest.is_none());
    g.step();
    assert_eq!(destination(&g, 0), "fish");
    assert_eq!(g.agents[0].revision, 1);
}

#[test]
fn explicit_ban_survives_model_and_secondary_planning() {
    let mut m = Mind {
        aim: "狩猎".into(),
        nature: "勇敢".into(),
        model: true,
    };
    m.align(&persona("勇敢", "不要打猎"), 0);
    assert_ne!(m.aim, "狩猎");
    let mut g = Game::new(117);
    g.agents[1].change(persona("勇敢", "赚钱，但别打猎"), 0);
    for _ in 0..600 {
        g.step();
    }
    assert_eq!(g.agents[1].bag.hunts, 0);
    assert!(g.agents[1].bag.gold > 0);
}

#[test]
fn ordered_goals_cycle() {
    let p = persona("勇敢", "先狩猎再助人");
    let mut m = Mind::fallback(&p);
    for (actions, aim) in [(0, "狩猎"), (2, "狩猎"), (3, "助人"), (6, "狩猎")] {
        m.align(&p, actions);
        assert_eq!(m.aim, aim);
    }
}

#[test]
fn building_and_village_gifts() {
    let mut g = Game::new(741);
    assert_eq!(g.agents[1].mind.aim, "助人");
    for _ in 0..400 {
        g.step();
        if g.agents[2].bag.renown == 8 {
            break;
        }
    }
    let b = &g.agents[2].bag;
    assert_eq!((b.wood, b.ore, b.renown, b.gold), (0, 1, 8, 20));
    assert!(g
        .map
        .sites
        .iter()
        .any(|s| s.kind == "tower" && s.level == 1 && s.ready > g.tick));
    for _ in 0..160 {
        g.step()
    }
    assert!(g
        .map
        .sites
        .iter()
        .any(|s| s.kind == "village" && s.level > 0));
    assert!(g.agents[1].bag.renown >= 6);
}

#[test]
fn resources_are_shared() {
    let mut g = Game::new(12);
    let p = g.map.sites.iter().find(|s| s.kind == "wood").unwrap().pos;
    for a in &mut g.agents {
        *a = Agent::new(persona("好奇", "伐木"), p)
    }
    g.step();
    assert_eq!(g.agents.iter().map(|a| a.bag.wood).sum::<u32>(), 2);
    assert!(g.agents[1].dest.is_some());
}

#[test]
fn save_restores_all_simulation_state() {
    let mut g = Game::new(222);
    for _ in 0..154 {
        g.step();
    }
    let mut resumed: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
    for _ in 0..400 {
        g.step();
        resumed.step();
    }
    assert_eq!(
        serde_json::to_vec(&g).unwrap(),
        serde_json::to_vec(&resumed).unwrap()
    );
}

#[test]
fn long_running_travelers_keep_playing() {
    for seed in [0, 741, 49283, u32::MAX] {
        let mut g = Game::new(seed);
        let mut sea = false;
        for _ in 0..3000 {
            g.step();
            for a in &g.agents {
                sea |= g.map.tiles[a.pos] < 2;
                assert!((0..=100).contains(&a.energy));
                assert!((1..=100).contains(&a.hp));
                assert!(a.log.len() <= 40);
            }
        }
        assert!(sea);
        for a in &g.agents {
            assert!(
                a.decisions > 25 && a.visited.len() > 5,
                "{seed} {}",
                a.persona.name
            )
        }
        assert!(
            g.map
                .sites
                .iter()
                .filter(|s| s.kind == "tower" && s.level > 0)
                .count()
                >= 3
        );
    }
}
#[test]
fn input_bounds() {
    assert!(!persona(" ", "赚钱").valid());
    assert!(!persona("谨慎", &"鱼".repeat(301)).valid());
    assert!(persona("好奇", "探索").valid());
}

#[tokio::test]
#[ignore = "requires installed local model"]
async fn real_model() {
    let model = start_model(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("model failed to start");
    let a = Agent::new(persona("我是一名商人", "想让自己的荷包越来越鼓"), 0);
    let m = brain::think(model.1, brain::observation(&a)).await.unwrap();
    println!("{m:?}");
    assert!(m.model);
    assert_eq!(m.aim, "赚钱");
}
