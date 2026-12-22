use super::*;
use crate::{calling::Calling, storage};

fn game(seed: u32, d: u8) -> Game {
    let mut g = Game::new(seed);
    let mut v = Voyage::new("voices".into(), true, d);
    v.journal = Some(Default::default());
    v.rescues = Some(vec![]);
    v.callings = Some([0, 1, 2].map(Calling::new));
    v.harbors = Some(Default::default());
    v.alerts = Some(vec![]);
    v.guild = Some(Default::default());
    v.pledges = Some(crate::pledges::Pledges {
        delegate: true,
        ..Default::default()
    });
    g.voyage = Some(v);
    g.schema = storage::LATEST;
    g
}
fn advance(g: &mut Game, until: impl Fn(&Voyage) -> bool) {
    while !until(g.voyage.as_ref().unwrap()) {
        g.step();
        assert!(g.tick < 6500);
    }
}
fn ready(g: &mut Game) {
    advance(g, |v| v.waiting && v.event == 24);
}
fn read(g: &Game) -> Council {
    g.voyage.as_ref().unwrap().council(g).unwrap()
}
fn reload(g: &Game) -> Game {
    storage::decode(&serde_json::to_vec(g).unwrap()).unwrap()
}

#[test]
fn only_witnesses_and_settled_promises_count() {
    let mut g = game(741, 1);
    ready(&mut g);
    let c = read(&g);
    let v = g.voyage.as_ref().unwrap();
    for (i, voice) in c.voices.iter().enumerate() {
        for r in &voice.reasons {
            match r.kind {
                "survey" | "delayed" => {
                    let m = &v.journal.as_ref().unwrap().missions[r.id - 1];
                    assert_eq!(m.agent, Some(i));
                    assert_eq!(m.arrived, Some(r.tick));
                    assert_eq!(m.deadline >= r.tick, r.kind == "survey");
                }
                "late" | "village" | "helped" | "rescued" | "ward_gap" | "mobile_care" => {
                    assert!(v
                        .rescues
                        .as_ref()
                        .unwrap()
                        .iter()
                        .any(|e| e.event as usize == r.id
                            && e.finished == Some(r.tick)
                            && e.involved(i)));
                }
                "kept" | "missed" => {
                    assert_eq!(THREADS[r.id - 1].3, i);
                    let p = &v.pledges.as_ref().unwrap().entries[r.id - 1];
                    assert_eq!(
                        if r.kind == "kept" {
                            p.benefit
                        } else {
                            p.missed
                        },
                        Some(r.tick)
                    );
                }
                "nature" | "queue" => {}
                _ => panic!(),
            }
        }
    }
    assert!(c
        .voices
        .iter()
        .any(|v| v.reasons.iter().any(|r| r.kind == "kept")));
    assert_eq!(c, read(&reload(&g)));
}

#[test]
fn free_choice_legacy_and_frozen_review() {
    let mut g = game(741, 0);
    ready(&mut g);
    let c = read(&g);
    let mut v = g.voyage.take().unwrap();
    v.auto = false;
    assert_eq!(c.available, [0, 1, 2].map(|i| v.allowed(i, &g)));
    let chosen = (0..3).find(|&i| i != c.pick && v.allowed(i, &g)).unwrap();
    assert!(v.resolve(&mut g, v.revision, chosen, "my-choice".into()));
    assert_eq!(v.ending, Some(chosen));
    g.voyage = Some(v);
    g.agents[0].mind.nature = "仁慈".into();
    g.speed = 1;
    for _ in 0..740 {
        g.step();
    }
    assert_eq!(c, read(&reload(&g)));
    let mut data = serde_json::to_value(&g).unwrap();
    data["voyage"]["minutes"]["traits"][0] = 99.into();
    assert!(storage::decode(&serde_json::to_vec(&data).unwrap()).is_err());
    g.voyage.as_mut().unwrap().minutes = None;
    let old = reload(&g);
    assert!(old.voyage.as_ref().unwrap().council(&old).is_none());
    assert_eq!(old.voyage.as_ref().unwrap().ending, Some(chosen));
}

#[test]
fn locked_endings_and_personal_bans_are_respected() {
    let mut g = game(0, 2);
    ready(&mut g);
    assert!(g.agents[0].set_ban(0, true, g.tick));
    let mut v = g.voyage.take().unwrap();
    v.treaty = false;
    for port in &mut v.ports {
        port.route = false;
    }
    let c = v.council(&g).unwrap();
    assert_eq!(c.available, [false, false, true]);
    assert_eq!(c.routes, 0);
    assert!(!c.treaty);
    assert_eq!(c.helped as usize, v.helped_ports());
    assert_eq!(c.clinics as usize, v.ports.iter().filter(|p| p.clinic).count());
    assert!(c.voices.iter().all(|x| x.choice == Some(2)));
    g.agents[0].persona.soul.push_str("，绝不探险");
    let declined = v.council(&g).unwrap();
    assert_eq!(declined.voices[0].choice, None);
    assert_eq!(declined.voices[1..], c.voices[1..]);
    assert!(!v.resolve(&mut g, v.revision, 0, "locked".into()));
    assert!(!v.resolve(&mut g, v.revision, 1, "locked".into()));
    assert!(v.minutes.is_none());
    assert!(g.agents[0].bans_hunting());
    assert_eq!(v.recommendation(&g), 2);
}

#[test]
fn split_last_expedition() {
    // Same world, same leader, same unlocked endings. All changes after
    // the fork must follow from one actual dispatch decision.
    // With the new personal rest stops, the previous MAX-seed checkpoint
    // misses the tide on both paths. Keep the same strict split on seed 0.
    let seed = 0;
    let difficulty = 2;
    let mut g = game(seed, difficulty);
    advance(&mut g, |v| {
        v.field().is_some_and(|m| m.id == 5 && m.agent.is_none())
    });
    let pair = [false, true].map(|detour| {
        let mut h = reload(&g);
        let mut v = h.voyage.take().unwrap();
        assert!(v.field_send(&mut h, 5, 0, detour));
        h.voyage = Some(v);
        ready(&mut h);
        let c = read(&reload(&h));
        let m = &h
            .voyage
            .as_ref()
            .unwrap()
            .journal
            .as_ref()
            .unwrap()
            .missions[5];
        assert_eq!(m.arrived.unwrap() > m.deadline, detour);
        let entry = serde_json::json!({"mission":m,"council":c});
        advance(&mut h, |v| v.ending.is_some());
        assert_eq!(h.voyage.as_ref().unwrap().ending, Some(c.pick));
        assert_eq!(read(&reload(&h)), c);
        (c, entry)
    });
    let [(a, x), (b, y)] = pair;
    assert_eq!(a.available, b.available);
    assert_eq!((a.pick, b.pick), (2, 0));
    assert_eq!((a.voices[0].choice, b.voices[0].choice), (Some(2), Some(0)));
    for i in 0..3 {
        assert_eq!(a.voices[i].nature, b.voices[i].nature);
        let evidence = |v: &Voice| {
            v.reasons
                .iter()
                .filter(|r| !matches!(r.kind, "survey" | "delayed") || r.id != 6)
                .map(|r| (r.kind, r.id, r.weight))
                .collect::<Vec<_>>()
        };
        assert_eq!(evidence(&a.voices[i]), evidence(&b.voices[i]));
    }
    if std::env::var_os("SOULWILD_COUNCIL_REPORT").is_some() {
        let result = serde_json::json!({"seed":seed,"difficulty":difficulty,"fork":g.tick,"direct":x,"detour":y});
        std::fs::write(
            "council-pair.json",
            serde_json::to_vec_pretty(&result).unwrap(),
        )
        .unwrap();
    }
}

#[test]
fn queues_and_restrictions_change_only_feasible_recommendations() {
    let mut g = game(741, 1);
    ready(&mut g);
    let mut v = g.voyage.take().unwrap();
    for p in &mut v.ports {
        p.patients = 0;
    }
    let calm = v.council(&g).unwrap();
    v.ports[1].patients = 4;
    let busy = v.council(&g).unwrap();
    for i in 0..3 {
        assert_eq!(busy.voices[i].scores[0], calm.voices[i].scores[0] + 2);
        assert_eq!(busy.voices[i].scores[1..], calm.voices[i].scores[1..]);
    }
    for i in 0..3 {
        assert_eq!(v.allowed(i, &g), busy.available[i as usize]);
    }
}
