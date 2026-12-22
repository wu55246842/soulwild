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
fn preview_is_read_only_and_matches_the_first_move() {
    for (s, p, expected, kind) in [
        ("勇敢，绝不狩猎", "先狩猎再去松针湾送药", "助人", "herb"),
        (
            "Brave, no hunting",
            "Hunt then help Pine Bay",
            "助人",
            "herb",
        ),
        ("谨慎，绝不伐木", "修灯塔再钓鱼", "钓鱼", "fish"),
        ("Cautious, no mining", "Build then fish", "钓鱼", "fish"),
        ("谨慎", "不要狩猎再钓鱼", "钓鱼", "fish"),
        ("谨慎", "不再狩猎再钓鱼", "钓鱼", "fish"),
        ("Kind", "Never hunt then help", "助人", "herb"),
    ] {
        let mut g = Game::new(741);
        let before = serde_json::to_vec(&g).unwrap();
        let data = persona(s, p);
        let result = g.agents[0].wish_preview(data.clone(), &g);
        assert_eq!(serde_json::to_vec(&g).unwrap(), before);
        assert_eq!(result["mind"]["aim"], expected);
        assert_eq!(result["first"]["kind"], kind);
        assert_eq!(result["stages"][1]["state"], "active");
        assert_ne!(result["stages"][0]["state"], "active");
        g.agents[0].change(data, 0);
        g.step();
        let a = &g.agents[0];
        let id = a.dest.or(a.last_action).unwrap();
        assert_eq!(result["first"]["site"], g.map.sites[id].id);
    }
}

#[test]
fn unknown_and_forbidden_stages_are_not_promised() {
    let g = Game::new(741);
    let p = persona(
        "Cautious, no fishing",
        "Sing then fish then explore Lost Garden",
    );
    let v = g.agents[0].wish_preview(p, &g);
    assert_eq!(v["stages"][0]["state"], "unknown");
    assert_eq!(v["stages"][1]["state"], "blocked");
    assert_eq!(v["stages"][2]["focus"], "失落花园");
    assert_eq!(v["first"]["name"], "失落花园");
    let mut wounded = g.agents[0].clone();
    wounded.hp = 15;
    let v = wounded.wish_preview(persona("勇敢", "赚钱"), &g);
    assert_eq!(v["mind"]["aim"], "赚钱");
    assert_eq!(v["first"]["kind"], "village");
    assert_eq!(v["reason"], "回村疗伤");
}

#[test]
fn finish_nearby_delivery_first() {
    let mut g = Game::new(741);
    let a = &mut g.agents[1];
    a.bag.herb = 2;
    a.pos = g.map.sites[0].pos + 4;
    a.dest = Some(0);
    a.path = g.map.path(a.pos, g.map.sites[0].pos);
    assert!(a.suggest(&g.map, 1, 0));
    assert_eq!(a.dest, Some(0));
    for _ in 0..5 {
        g.step();
    }
    assert_eq!(g.map.sites[0].level, 2);
    assert_eq!(g.agents[1].priority, Some(1));
    for _ in 0..250 {
        g.step();
    }
    assert!(g.map.sites[3].level >= 2);
}

// Inspect structured transactions at settlement. The human log is bounded and
// herb yields depend on the season at harvest.
fn gift_receipts(g: &mut Game, hints: bool) -> Vec<(u64, u8, u32)> {
    let mut deliveries = vec![];
    let mut harvest = g.agents[1].bag.herb;
    for step in 1..=240 {
        g.step();
        if hints {
            for (index, when, island) in [(0, 3, 3), (1, 5, 1), (2, 8, 4)] {
                if step == when {
                    let queued = g.agents[index].suggest(&g.map, island, g.tick);
                    if index == 1 {
                        assert!(queued, "The delivery already in progress has priority");
                    }
                }
            }
        }
        let a = &g.agents[1];
        for act in a.activities.iter().rev().filter(|r| r.tick == g.tick) {
            if act.kind == "herb" {
                let amount = crate::climate::at(g.tick).herbs;
                assert_eq!(act.change[4], i64::from(amount));
                harvest += amount;
            } else if act.kind == "village" && act.change[4] < 0 {
                let port = &g.map.sites[act.site.unwrap()];
                assert_eq!(port.kind, "village");
                assert_eq!(act.change[4], -i64::from(harvest));
                assert_eq!(act.change[6], i64::from(harvest) * 3);
                assert_eq!(a.bag.herb, 0);
                deliveries.push((step, port.island, harvest));
                harvest = 0;
            }
        }
        assert_eq!(a.bag.herb, harvest);
    }
    deliveries
}

#[test]
fn seasonal_gifts_are_credited_once_at_actual_yield() {
    for (season, expected) in [2, 2, 3, 1].into_iter().enumerate() {
        let mut g = Game::new(741);
        g.tick = season as u64 * crate::climate::SPAN;
        let initial = g.agents[1].bag.renown;
        let trips = gift_receipts(&mut g, false);
        assert!(!trips.is_empty(), "No delivery in season {season}");
        assert!(trips.iter().all(|r| r.2 == expected));
        assert_eq!(g.agents[1].bag.renown - initial, expected * trips.len() as u32 * 3);
    }
}

#[test]
#[ignore = "requires a local pre-trial save"]
fn replay_trial() {
    let mut g = crate::storage::read(Path::new("saves/before-flash.json")).unwrap();
    let events = gift_receipts(&mut g, true);
    assert!(events.len() >= 2, "Need both port deliveries, got {events:?}");
    assert!(events[0].0 < 15);
    assert_eq!((events[0].1, events[0].2), (3, 2)); // Cloud Cape
    assert_eq!((events[1].1, events[1].2), (2, 3)); // Pine Bay, autumn
    if std::env::var_os("SW_TEST_ISLANDS").is_some() {
        compare_recorded_islands();
    }
}

// Opt-in, local, test-only comparison. Never reads a key or submits a request.
// Input is only [tick, agent index, 1-based island]. No names or message bodies.
fn compare_recorded_islands() {
    use serde_json::json;
    let raw = std::env::var("SW_TEST_ISLANDS").unwrap();
    let hints: Vec<(u64, usize, u8)> = serde_json::from_str(&raw).unwrap();
    assert!(!hints.is_empty() && hints.len() <= 90);
    let mut common = crate::storage::read(Path::new("saves/before-flash.json")).unwrap();
    assert!(common.voyage.is_none());
    let start = common.tick;
    for (n, (tick, who, target)) in hints.into_iter().enumerate() {
        assert!(who < 3 && (1..=5).contains(&target) && tick >= common.tick && tick - start <= 100000);
        while common.tick < tick {
            common.step();
        }
        let mut samples = Vec::new();
        for island in [0, target, ((crate::world::hash(n as u32 ^ 741) % 5) + 1) as u8] {
            let mut g = common.clone();
            let deferred = island > 0 && g.agents[who].suggest(&g.map, (island - 1) as usize, tick);
            let mut first = None;
            let mut jobs = 0;
            let mut actions = 0;
            let mut arrival = None;
            let mut delivery = None;
            let mut goods = 0;
            for step in 1..=300 {
                g.step();
                for act in g.agents[who].activities.iter().filter(|a| a.tick == g.tick) {
                    let Some(site) = act.site else { continue };
                    actions += 1;
                    let place = &g.map.sites[site];
                    first.get_or_insert((site, step));
                    if place.island == target {
                        arrival.get_or_insert(step);
                    }
                    if act.kind == ["ruin", "village", "tower"][who] && act.change[6] > 0 {
                        jobs += 1;
                        if who == 1 {
                            assert_eq!(act.change[6], -act.change[4] * 3);
                            goods -= act.change[4];
                        }
                        if place.island == target {
                            delivery.get_or_insert(step);
                        }
                    }
                }
            }
            samples.push(json!({
                "first":first, "actions":actions, "jobs":jobs, "deferred":deferred,
                "arrival":arrival, "delivery":delivery, "gifts":goods
            }));
        }
        println!("ISLAND_PAIR {}", json!([who, samples]));
    }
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
