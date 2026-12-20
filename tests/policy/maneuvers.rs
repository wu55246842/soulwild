//! Feed public board data to the independent JS planner. Validate paths through the game.
use crate::{sim::Game, voyage::Voyage, world::hash};
use serde_json::{json, Value};
use std::io::Read;
fn trial(event: u8, difficulty: u8, phase: u8, plan: Option<&Value>) -> Value {
    let seed = (0..10000u32)
        .find(|n| hash(*n ^ u32::from(event)) % 12 == u32::from(phase))
        .unwrap();
    let mut g = Game::new(seed);
    let mut v = Voyage::new("matrix".into(), false, difficulty);
    v.event = event;
    v.waiting = true;
    v.begin_encounter(&g);
    let i = if event == 17 { 0 } else { 2 };
    g.agents[i].hp = 100;
    let xp = v.people[i].xp;
    let renown = g.agents[i].bag.renown;
    assert!(v.maneuver(&mut g, 0, 11));
    let initial = v.tactics_info(&g).unwrap();
    let Some(path) = plan else {
        return json!({"event":event,"difficulty":difficulty,"phase":phase,"seed":seed,"initial":initial});
    };
    let mut lose = v.clone();
    let mut copy = g.clone();
    let mut waits = 0;
    while lose.challenging() {
        assert!(lose.maneuver(&mut copy, waits, 4));
        waits += 1;
        assert!(waits <= 32);
    }
    let fail = lose.tactics_info(&copy).unwrap();
    assert!(fail["board"]["lost"].as_bool().unwrap());
    let damage = lose.encounters[0].damage;
    assert_eq!(100 - copy.agents[i].hp, damage);
    assert_eq!(copy.agents[i].bag.renown, renown);
    assert_eq!(lose.people[i].xp, xp);
    assert!(!lose.maneuver(&mut copy, waits, 10));
    let moves = path.as_array().unwrap();
    let mut drift = 0;
    let mut rejected = 0;
    for (turn, op) in moves.iter().enumerate() {
        let op = op.as_u64().unwrap() as u8;
        let info = v.tactics_info(&g).unwrap();
        let start = info["board"]["pos"].as_i64().unwrap();
        let candidates = info["options"].as_array().unwrap();
        for (code, option) in candidates.iter().enumerate() {
            if option.is_null() {
                assert!(!v.maneuver(&mut g, turn, code as u8));
                rejected += 1;
            }
        }
        let expected = &candidates[op as usize];
        assert_eq!(expected["hurt"], false);
        assert!(v.maneuver(&mut g, turn, op));
        assert!(!v.maneuver(&mut g, turn, op));
        let after = v.tactics_info(&g).unwrap();
        let p = after["board"]["pos"].as_i64().unwrap();
        drift += u32::from(p != start + [-6, 1, 6, -1, 0][(op % 5) as usize]);
        assert_eq!(expected["pos"], p);
        assert!(v.encounters[0].tactical_valid(seed, difficulty));
    }
    let end = v.tactics_info(&g).unwrap();
    assert_eq!(end["board"]["won"], true);
    assert_eq!(end["board"]["bonus"], true);
    assert_eq!(g.agents[i].hp, 100);
    assert_eq!(v.people[i].xp, xp + 2);
    assert_eq!(g.agents[i].bag.renown, renown + 7);
    assert!(!v.maneuver(&mut g, moves.len(), 10));
    json!({"event":event,"difficulty":difficulty,"phase":phase,"seed":seed,"path":moves,"waitLoss":waits,
           "damage":damage,"blocked":rejected,"drift":drift,"reward":g.agents[i].bag.renown-renown,"xp":v.people[i].xp-xp})
}
pub fn main() {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    let paths: Vec<Value> = serde_json::from_str(&input).unwrap();
    let mut rows = vec![];
    for event in [17, 23] {
        for d in 0..3 {
            for p in 0..12 {
                rows.push(trial(event, d, p, paths.get(rows.len())));
            }
        }
    }
    println!("{}", json!(rows));
}
