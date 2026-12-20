//! Replay identical crews across dispatch policies and check save boundaries.
use crate::{
    sim::{Game, Mind, Persona},
    storage,
    voyage::Voyage,
};
use serde_json::{json, Value};
fn check(seed: u32, difficulty: u8, role: usize, arm: u8) -> Value {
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
    if arm > 0 {
        v.journal.as_mut().unwrap().strategy = Some(crate::field::Strategy {
            priority: 1 + (arm - 1) % 2,
            lamps: matches!(arm, 3 | 4 | 7 | 8),
            revision: 0,
        });
    }
    let cost = if arm >= 5 {
        let (port, price) = v
            .ports
            .iter()
            .enumerate()
            .map(|(i, p)| (i, p.prices()[2] + 4 + 3 * u32::from(!p.route)))
            .min_by_key(|p| p.1)
            .unwrap();
        assert!(v.trade(port, 6, 0, price));
        price
    } else {
        0
    };
    g.voyage = Some(v);
    g.schema = storage::LATEST;
    while g.voyage.as_ref().unwrap().ending.is_none() {
        g.step();
        assert!(g.tick < 8000);
        if g.tick % 500 == 0 {
            g = storage::decode(&serde_json::to_vec(&g).unwrap()).unwrap();
        }
    }
    let v = g.voyage.as_ref().unwrap();
    let ps = &v.pledges.as_ref().unwrap().entries;
    let missions: Vec<_> = v
        .journal
        .as_ref()
        .unwrap()
        .missions
        .iter()
        .map(|m| {
            let d = m.departure.as_ref().unwrap();
            assert!(d.automatic && m.rubbing.is_none());
            let t = m.arrived.unwrap();
            json!({"survey":[m.agent,m.detour,m.answer,t<=m.deadline,t-m.opened],
        "opened":m.opened,"arrived":t,"deadline":m.deadline,"departure":d})
        })
        .collect();
    json!({"seed":seed,"difficulty":difficulty,"role":role,"arm":arm,"missions":missions,
    "cost":cost,"ending":v.ending,"jobs":v.jobs,"ticks":g.tick,"rescues":v.rescues.as_ref().unwrap().len(),
    "delivered":ps.iter().filter(|p|p.arrived.is_some()).count(),
    "missed":ps.iter().filter(|p|p.missed.is_some()).count()})
}
pub fn main() {
    let mut rows = vec![];
    for s in [0, 741, 49283, u32::MAX] {
        for d in 0..3 {
            for r in 0..6 {
                for arm in 0..9 {
                    rows.push(check(s, d, r, arm));
                }
            }
        }
    }
    println!("{}", json!(rows));
}
