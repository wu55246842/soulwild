//! Compare a recommendation with every legal direct replacement on the same turn.
use crate::{
    sim::{Game, Mind, Persona},
    storage,
    voyage::Voyage,
};
use serde_json::{json, Value};
fn check(seed: u32, difficulty: u8, role: usize) -> Value {
    let (soul, prompt) = [
        ("curious explorer", "explore"),
        ("kind healer, never hunt", "help villagers"),
        ("cautious engineer", "build beacons"),
        ("smart trader", "trade"),
        ("brave ranger", "hunt then help"),
        ("cautious fisher, never hunt", "fish"),
    ][role];
    let mut g = Game::new(seed);
    let a = &mut g.agents[0];
    a.persona = Persona {
        name: "QA".into(),
        soul: soul.into(),
        prompt: prompt.into(),
    };
    a.mind = Mind::fallback(&a.persona);
    let mut v = Voyage::new("test-matrix".into(), true, difficulty);
    v.harbors = Some(Default::default());
    v.guild = Some(Default::default());
    v.pledges = Some(crate::pledges::Pledges {
        delegate: true,
        ..Default::default()
    });
    v.alerts = Some(vec![]);
    v.callings = Some([role, 1, 2].map(crate::calling::Calling::new));
    v.journal = Some(Default::default());
    v.rescues = Some(vec![]);
    g.voyage = Some(v);
    g.schema = storage::LATEST;
    let mut rows = vec![];
    while g.voyage.as_ref().unwrap().ending.is_none() {
        g.step();
        assert!(g.tick < 8000);
        let v = g.voyage.as_ref().unwrap();
        if let Some(m) = v.field() {
            if m.agent.is_none() && g.tick == m.opened + 19 {
                let mut baseline = g.clone();
                baseline.step();
                let chosen = baseline.voyage.as_ref().unwrap().field().unwrap();
                let actual = chosen.agent.unwrap();
                let detour = chosen.detour;
                let mut options = vec![];
                for i in 0..3 {
                    if v.busy(i) {
                        continue;
                    }
                    for via in [false, true] {
                        let mut branch = g.clone();
                        let mut command = branch.voyage.take().unwrap();
                        let info = command.field_info(&branch).unwrap();
                        let eta = branch.tick
                            + info["estimates"][i][if via { "detour" } else { "direct" }]
                                .as_u64()
                                .unwrap();
                        assert!(command.field_send(&mut branch, m.id, i, via));
                        branch.voyage = Some(command);
                        let arrival = loop {
                            branch.step();
                            assert!(branch.tick < g.tick + 900);
                            if let Some(t) =
                                branch.voyage.as_ref().unwrap().field().unwrap().arrived
                            {
                                break t;
                            }
                        };
                        options.push(json!([i, via, eta, arrival]));
                    }
                }
                rows.push(json!({"id":m.id,"tick":g.tick,"deadline":m.deadline,"actor":actual,"detour":detour,"alternatives":options}));
            }
        }
    }
    let v = g.voyage.as_ref().unwrap();
    for x in &mut rows {
        let m = &v.journal.as_ref().unwrap().missions[x["id"].as_u64().unwrap() as usize];
        x["arrival"] = json!(m.arrived.unwrap());
    }
    assert_eq!(rows.len(), 6);
    json!({"seed":seed,"difficulty":difficulty,"role":role,"missions":rows})
}
pub fn main() {
    let mut rows = vec![];
    for s in [0, 741, 49283, u32::MAX] {
        for d in 0..3 {
            for r in 0..6 {
                rows.push(check(s, d, r));
            }
        }
    }
    println!("{}", json!(rows));
}
