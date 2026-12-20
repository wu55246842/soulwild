//! Offline, read-only counterfactual for island hints. Never loads the network client.
#![allow(dead_code)]
#[path = "../../src/bonds.rs"]
mod bonds;
#[path = "../../src/calling.rs"]
mod calling;
#[path = "../../src/challenge.rs"]
mod challenge;
#[path = "../../src/contracts.rs"]
mod contracts;
mod economy;
#[path = "../../src/field.rs"]
mod field;
#[path = "../../src/guild.rs"]
mod guild;
#[path = "../../src/harbors.rs"]
mod harbors;
mod long_run;
#[path = "../../src/pledges.rs"]
mod pledges;
#[path = "../../src/rescue.rs"]
mod rescue;
#[path = "../../src/sim.rs"]
mod sim;
#[path = "../../src/storage.rs"]
mod storage;
#[path = "../../src/voyage.rs"]
mod voyage;
#[path = "../../src/watch.rs"]
mod watch;
#[path = "../../src/works.rs"]
mod works;
#[path = "../../src/world.rs"]
mod world;
use serde_json::{json, Value};
use sim::Game;
use std::io::Read;
use std::path::Path;

fn first(g: &mut Game, i: usize, duration: u64) -> Option<(u32, u8, u64)> {
    let start = g.tick;
    let count = g.agents[i].decisions;
    for _ in 0..duration {
        g.step();
        let a = &g.agents[i];
        if a.decisions != count {
            let site = g.map.sites.iter().find(|s| s.pos == a.pos).unwrap();
            return Some((site.id, site.island, g.tick - start));
        }
    }
    None
}
fn outcome(start: &Game, i: usize, island: u8, hint: bool) -> Value {
    let mut g = start.clone();
    let deferred = hint && g.agents[i].suggest(&g.map, usize::from(island - 1), g.tick);
    let mut arrival = None;
    let mut delivery = None;
    let mut count = 0;
    let mut jobs = 0;
    let mut next = None;
    while g.tick < start.tick + 300 {
        let left = 300 - (g.tick - start.tick);
        let old_renown = g.agents[i].bag.renown;
        let Some((site, actual, elapsed)) = first(&mut g, i, left) else {
            break;
        };
        count += 1;
        if next.is_none() {
            next = Some(json!({"site":site,"island":actual,"after":elapsed}))
        }
        if actual == island && arrival.is_none() {
            arrival = Some(g.tick - start.tick)
        }
        let s = g.map.sites.iter().find(|s| s.id == site).unwrap();
        if s.kind == ["ruin", "village", "tower"][i] && g.agents[i].bag.renown > old_renown {
            jobs += 1;
            if actual == island && delivery.is_none() {
                delivery = Some(g.tick - start.tick)
            }
        }
    }
    json!({"first":next,"arrival":arrival,"deferred":deferred,"actions":count,
        "roleTask":delivery,"jobs":jobs,
        "renown":g.agents[i].bag.renown-start.agents[i].bag.renown})
}
fn compare(g: &Game, i: usize, island: u8) -> Value {
    assert!(i < 3 && (1..=5).contains(&island));
    let a = outcome(g, i, island, false);
    let b = outcome(g, i, island, true);
    let agent = &g.agents[i];
    let stocked = match i {
        0 => agent.bag.relic < 3,
        1 => agent.bag.herb > 0,
        _ => agent.bag.wood >= 2 && agent.bag.ore > 0,
    };
    let need = agent.hp < 70 || agent.energy < 19 && agent.bag.food == 0;
    let near = agent.dest.is_some() && agent.path.len() <= 12;
    json!({"agent":i,"target":island,"changed":a["first"]["site"]!=b["first"]["site"],
        "stocked":stocked,"near":near,"need":need,
        "earlier":!b["arrival"].is_null() && (a["arrival"].is_null() || b["arrival"].as_u64()<a["arrival"].as_u64()),
        "baseline":a,"suggested":b})
}
fn fixtures() -> Vec<Value> {
    let mut rows = vec![];
    for seed in [0, 741, 49283, u32::MAX] {
        for i in 0..3 {
            for kind in ["ready", "finishing", "injured", "hungry"] {
                let mut g = Game::new(seed);
                let a = &mut g.agents[i];
                if i == 1 {
                    a.bag.herb = 2
                }
                if i == 2 {
                    a.bag.wood = 2;
                    a.bag.ore = 1
                }
                let goal = ["ruin", "village", "tower"][i];
                let site = g.map.landmark(1, goal);
                if kind != "ready" {
                    a.pos = site.pos + 4;
                    a.dest = g.map.sites.iter().position(|s| s.id == site.id);
                    a.path = g.map.path(a.pos, site.pos);
                }
                if kind == "injured" {
                    a.hp = 31;
                    a.cancel()
                }
                if kind == "hungry" {
                    a.energy = 8;
                    a.bag.food = 0;
                    a.cancel()
                }
                let mut row = compare(&g, i, 5);
                row["seed"] = json!(seed);
                row["kind"] = json!(kind);
                if kind == "finishing" {
                    assert_eq!(row["suggested"]["deferred"], true);
                    assert_eq!(row["changed"], false)
                }
                if kind == "injured" || kind == "hungry" {
                    assert_eq!(row["changed"], false)
                }
                rows.push(row);
            }
        }
    }
    rows
}
fn main() {
    if std::env::args().any(|x| x == "--capacity") {
        println!("{}", json!(long_run::capacity()));
        return;
    }
    if std::env::args().any(|x| x == "--long-run") {
        println!("{}", long_run::audit());
        return;
    }
    if std::env::args().any(|x| x == "--economy") {
        println!("{}", json!(economy::audit()));
        return;
    }
    if std::env::args().any(|x| x == "--fixtures") {
        println!("{}", json!(fixtures()));
        return;
    }
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    let hints: Vec<(u64, usize, u8)> = serde_json::from_str(&input).unwrap();
    let mut g = storage::read(Path::new("saves/before-flash.json")).unwrap();
    assert!(g.voyage.is_none());
    let start = g.tick;
    let mut rows = vec![];
    for (tick, i, island) in hints {
        assert!(tick >= g.tick && tick - start <= 100000);
        while g.tick < tick {
            g.step()
        }
        rows.push(compare(&g, i, island));
    }
    println!("{}", json!(rows))
}
