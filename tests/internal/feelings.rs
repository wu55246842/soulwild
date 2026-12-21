use super::*;
use crate::{
    agents::{TurnKey, View},
    sim::Persona,
    storage,
    voyage::Voyage,
};
fn load(g: &Game) -> Game {
    storage::decode(&serde_json::to_vec(g).unwrap()).unwrap()
}
fn state() -> Game {
    let mut g = Game::new(741);
    g.speed = 1;
    let a = &mut g.agents[0];
    a.energy = 53;
    a.hp = 77;
    a.feelings.update(Cause::Injury, 0);
    a.feelings.update(Cause::Storm, 0);
    a.feelings.update(Cause::Breach, 0);
    g
}

#[test]
fn same_goal_safe_stop_or_rest() {
    let base = state();
    let mut g = load(&base);
    let mut h = load(&base);
    let p = g.agents[0].persona.clone();
    let preview = g.agents[0].wish_preview(p.clone(), &g);
    assert_eq!(preview["first"]["kind"], "village");
    let key = TurnKey::issue(&h, 0, 123);
    assert!(h.request_break(0, 0));
    assert!(!key.accepts(&h, 0, 123));
    let preview2 = h.agents[0].wish_preview(p.clone(), &h);
    assert_eq!(preview2["first"]["kind"], "ruin");
    assert_eq!(preview2["departure"], 19);
    g.step();
    assert_eq!(g.agents[0].feelings.detour, Some(1));
    for t in 1..=BREAK {
        h.step();
        h = load(&h);
        assert_eq!(h.agents[0].decisions, 0);
        assert_eq!(h.agents[0].pos, base.agents[0].pos);
        assert_eq!(h.agents[0].energy, if t == BREAK { 85 } else { 53 });
    }
    assert!(!h.request_break(0, 1));
    h.step();
    assert_eq!(
        h.map.sites[h.agents[0].dest.unwrap()].id,
        preview2["first"]["site"]
    );
    assert!(h.agents[0].feelings.detour.is_none());
    assert_eq!(h.agents[0].persona.prompt, p.prompt);
    assert_eq!(g.agents[0].persona.prompt, p.prompt);
    for _ in 0..320 {
        g.step();
        if g.agents[0].bag.relic > 0 {
            break;
        }
    }
    assert!(g.agents[0].bag.relic > 0);
}

#[test]
fn private_state_decay_and_old_saves() {
    let mut g = state();
    for regional in [true, false] {
        assert!(View::build(&g, 0, 1, regional)
            .observation
            .contains("压力62"));
        assert!(!View::build(&g, 1, 1, regional)
            .observation
            .contains("压力62"));
    }
    let mut raw = serde_json::to_value(&g).unwrap();
    raw["agents"][0]["feelings"]["remaining"] = 19.into();
    assert!(storage::decode(&serde_json::to_vec(&raw).unwrap()).is_err());
    for a in raw["agents"].as_array_mut().unwrap() {
        a.as_object_mut().unwrap().remove("feelings");
    }
    let old = storage::decode(&serde_json::to_vec(&raw).unwrap()).unwrap();
    assert!(old.agents.iter().all(|a| a.feelings == Feelings::default()));
    let f = &mut g.agents[0].feelings;
    f.update(Cause::Storm, 89);
    assert_eq!(f.pressure, 62);
    f.update(Cause::Storm, 90);
    assert_eq!(f.pressure, 76);
    for t in 91..4000 {
        f.settle(t);
    }
    assert_eq!((f.pressure, f.safety), (0, 55));
    for t in 4000..4040 {
        f.update(Cause::Injury, t);
    }
    assert_eq!((f.pressure, f.safety), (100, 0));
    assert_eq!(f.recent.len(), 5);
}

#[test]
fn organic_fork_after_damage() {
    let mut g = Game::new(741);
    g.speed = 1;
    // Wait for a natural planning boundary on dry ground. Do not inject
    // feelings, change the wish, edit the map or change any resources.
    for _ in 0..5000 {
        g.step();
        let a = &g.agents[0];
        if !a.wary()
            || a.dest.is_some()
            || a.tired > 0
            || a.bag.relic >= 3
            || g.map.tiles[a.pos] < 2
        {
            continue;
        }
        let mut straight = load(&g);
        let mut rested = load(&g);
        if !rested.request_break(0, a.revision) {
            continue;
        }
        straight.step();
        for _ in 0..=BREAK {
            rested.step();
        }
        let goal = |x: &Game| x.agents[0].dest.map(|id| x.map.sites[id].kind.clone());
        if straight.agents[0].feelings.detour != Some(g.tick + 1)
            || goal(&straight).as_deref() != Some("village")
            || goal(&rested).as_deref() != Some("ruin")
        {
            continue;
        }
        let record = |x: &Game| {
            json!({"tick":x.tick,"person":x.agents[0].persona,"state":x.agents[0].feelings,
            "energy":x.agents[0].energy,"hp":x.agents[0].hp,"next":goal(x),"reason":x.agents[0].reason,
            "strain":x.agents[0].strain(),"threshold":x.agents[0].threshold()})
        };
        assert_eq!(
            straight.agents[0].persona.prompt,
            rested.agents[0].persona.prompt
        );
        assert!(rested.agents[0].strain() < straight.agents[0].strain());
        if std::env::var_os("SW_FEELINGS_REPORT").is_some() {
            let data = json!({"seed":741,"start":record(&g),"straight":record(&straight),"rested":record(&rested)});
            std::fs::write("feelings.json", serde_json::to_vec_pretty(&data).unwrap()).unwrap();
            std::fs::write("fork.json", serde_json::to_vec(&g).unwrap()).unwrap();
        }
        return;
    }
    panic!("No natural stress diversion in 5000 steps");
}

#[test]
fn busy_sea_stale_and_paused() {
    let mut g = state();
    assert!(!g.request_break(3, 0));
    assert!(!g.request_break(0, 99));
    assert!(!g.request_break(1, 0));
    g.agents[1].energy = 40;
    g.agents[1].pos = g.map.tiles.iter().position(|&t| t < 2).unwrap();
    assert!(!g.request_break(1, 0));
    let mut v = Voyage::new("paused".into(), false, 0);
    v.event = 7;
    g.agents[2].energy = 45;
    g.voyage = Some(v);
    assert!(!g.request_break(2, 0));
    assert!(g.request_break(0, 0));
    assert!(!g.request_break(0, 0));
    assert!(!g.request_break(0, 1));
    let before = serde_json::to_value(&g).unwrap();
    for _ in 0..35 {
        g.step();
    }
    assert_eq!(before, serde_json::to_value(&g).unwrap());
}

#[test]
fn no_duplication_and_no_forbidden_risk() {
    let mut g = state();
    assert!(g.request_break(0, 0));
    let a = &mut g.agents[0];
    a.change(
        Persona {
            name: "A".into(),
            soul: "勇敢，绝不狩猎".into(),
            prompt: "狩猎再采药".into(),
        },
        0,
    );
    assert_eq!(a.feelings.remaining, BREAK);
    let mut restored = load(&g);
    for _ in 0..460 {
        g.step();
        restored.step();
        if g.tick % 23 == 0 {
            restored = load(&restored);
        }
    }
    assert_eq!(
        serde_json::to_value(&g).unwrap(),
        serde_json::to_value(&restored).unwrap()
    );
    assert_eq!(g.agents[0].bag.hunts, 0);
    assert_eq!(g.agents[0].feelings.rested, Some(18));
}
