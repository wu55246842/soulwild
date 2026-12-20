//! End-to-end strategy sweep with the real aftercare effects enabled.
use crate::{calling::Calling, sim::Game, storage, voyage::Voyage};
use serde_json::{json, Value};
fn play(mut g: Game, choice: usize) -> Value {
    let start = g.tick;
    g.speed = 1;
    if choice < 5 {
        assert!(g
            .voyage
            .as_mut()
            .unwrap()
            .subscribe(start, start / 360, 0, choice));
    }
    let mut last = [start; 3];
    let mut gap = 0;
    let mut empty = [0; 5];
    let mut queue = [0; 5];
    let mut peaks = [0; 6];
    let mut max_hunger = 0;
    let mut hungry = [0; 3];
    let mut samples = vec![];
    for t in 1..=216000 {
        g.step();
        let v = g.voyage.as_ref().unwrap();
        for (i, a) in g.agents.iter().enumerate() {
            if a.last_action.is_some() {
                last[i] = g.tick;
            }
            gap = gap.max(g.tick - last[i]);
            if a.energy < 25 && a.bag.food == 0 {
                hungry[i] += 1;
            } else {
                hungry[i] = 0;
            }
            max_hunger = max_hunger.max(hungry[i]);
            assert!(a.hp > 0);
        }
        let current = [
            v.ledger.gold,
            v.ledger.food,
            v.ledger.herb,
            g.agents[0].bag.gold,
            g.agents[1].bag.gold,
            g.agents[2].bag.gold,
        ];
        if t > 36000 {
            for (i, x) in current.iter().enumerate() {
                peaks[i] = peaks[i].max(*x);
            }
        }
        for (i, p) in v.ports.iter().enumerate() {
            if p.stock[0] == 0 {
                empty[i] += 1;
            }
            if p.patients >= 10 {
                queue[i] += 1;
            }
        }
        if t % 36000 == 0 {
            samples.push(current);
            let bytes = serde_json::to_vec(&g).unwrap();
            g = storage::decode(&bytes).unwrap();
            assert_eq!(bytes, serde_json::to_vec(&g).unwrap());
        }
    }
    let v = g.voyage.unwrap();
    let h = v.guild.as_ref().unwrap();
    let next = v.carry_over("next".into()).unwrap();
    assert_eq!(
        next.legacy.as_ref().unwrap().patron,
        (choice < 5).then_some(choice)
    );
    assert_eq!(h.days, if choice < 5 { 600 } else { 0 });
    json!({"choice":choice,"elapsed":g.tick-start,"jobs":v.jobs,"maxGap":gap,"empty":empty,"queue":queue,
        "lowEnergyNoFood":max_hunger,"peakAfter100Days":peaks,"samples":samples,"funding":h.funding,
        "debits":h.total,"gift":next.legacy.unwrap().patron,"days":h.days})
}
pub fn study() -> Value {
    let mut rows = vec![];
    for (seed, d) in [(741, 1), (49283, 2), (0, 0)] {
        let mut g = Game::new(seed);
        let mut v = Voyage::new("aftercare".into(), true, d);
        v.harbors = Some(Default::default());
        v.guild = Some(Default::default());
        v.pledges = Some(Default::default());
        v.alerts = Some(vec![]);
        v.callings = Some([0, 1, 2].map(Calling::new));
        v.journal = Some(Default::default());
        v.rescues = Some(vec![]);
        g.voyage = Some(v);
        g.schema = storage::LATEST;
        while g.voyage.as_ref().unwrap().ending.is_none() {
            g.step();
            assert!(g.tick < 8000);
        }
        let options: Vec<_> = (0..=5).map(|p| play(g.clone(), p)).collect();
        rows.push(json!({"seed":seed,"difficulty":d,"begin":g.tick,"options":options}));
    }
    json!({"mode":"real guild gameplay in isolated offline simulation","paidCalls":0,"rows":rows})
}
