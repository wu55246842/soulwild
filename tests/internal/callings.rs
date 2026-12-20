use crate::{agents::View, calling::Calling, sim::Game, storage, voyage::Voyage};
fn play(role: usize) -> Game {
    let mut g = Game::new(741);
    let mut v = Voyage::new("milestones".into(), true, 1);
    v.journal = Some(Default::default());
    v.rescues = Some(vec![]);
    g.voyage = Some(v);
    g.schema = storage::LATEST;
    while g.voyage.as_ref().unwrap().ending.is_none() {
        g.step();
        assert!(g.tick < 5000)
    }
    let v = g.voyage.as_mut().unwrap();
    v.auto = false;
    v.ledger.gold = 60;
    v.callings = Some([role, 1, 2].map(Calling::new));
    g
}
#[test]
fn milestones_require_work_no_double_award_and_transfer_once() {
    let mut g = play(0);
    let mut v = g.voyage.take().unwrap();
    assert!(!v.milestone(&mut g, 0, 0, 0, true, 6));
    let k = v.callings.as_ref().unwrap()[0].home();
    let (cash, gold, xp) = (v.ports[k].cash, v.ledger.gold, v.people[0].xp);
    let a = &mut g.agents[0];
    let b = a.bag.clone();
    let site = g.map.landmark(1, "ruin");
    a.bag.renown += 2;
    for _ in 0..10 {
        v.callings.as_mut().unwrap()[0].record(site, a, &b, g.tick);
    }
    assert!(v.milestone(&mut g, 0, 0, 0, false, 0));
    assert!(!v.milestone(&mut g, 0, 0, 1, false, 0));
    assert!(!v.milestone(&mut g, 0, 1, 1, false, 0));
    assert!(!v.milestone(&mut g, 0, 1, 1, true, 12));
    assert!(v.milestone(&mut g, 0, 1, 1, true, 6));
    assert!(v.milestone(&mut g, 0, 2, 1, true, 12));
    assert_eq!(
        (v.ledger.gold, v.ports[k].cash, v.people[0].xp),
        (gold - 18, cash + 18, xp + 4)
    );
    v.heir = Some(0);
    g.voyage = Some(v);
    let mut loaded = storage::decode(&serde_json::to_vec(&g).unwrap()).unwrap();
    let mut v = loaded.voyage.take().unwrap();
    assert!(!v.milestone(&mut loaded, 0, 2, 1, true, 12));
    let next = v.carry_over("next".into()).unwrap();
    assert_eq!(next.callings.as_ref().unwrap()[0].heirloom, Some(1));
    assert!(next
        .callings
        .unwrap()
        .iter()
        .all(|c| c.story.is_empty() && c.evidence.iter().all(Option::is_none)));
    let mut data = serde_json::to_value(g).unwrap();
    data["voyage"]["callings"][0]["story"][1]["fee"] = serde_json::json!(0);
    assert!(storage::decode(&serde_json::to_vec(&data).unwrap()).is_err());
}
#[test]
fn every_calling_has_two_paths_and_private_recall() {
    let base = play(0);
    for role in 0..6 {
        for choice in 0..=1 {
            let mut g = base.clone();
            let mut v = g.voyage.take().unwrap();
            v.callings = Some([role, 1, 2].map(Calling::new));
            let a = &mut g.agents[0];
            let b = a.bag.clone();
            a.bag.gold += 1;
            a.bag.renown += 2;
            a.bag.food += 3;
            for island in 1..=3 {
                let kind = ["ruin", "village", "tower", "village", "wolf", "fish"][role];
                let s = g
                    .map
                    .sites
                    .iter()
                    .find(|s| s.island == island && s.kind == kind)
                    .unwrap();
                v.callings.as_mut().unwrap()[0].record(s, a, &b, g.tick);
            }
            for j in 0..3 {
                assert!(v.milestone(&mut g, 0, j, choice, false, 0));
            }
            g.voyage = Some(v);
            let view = View::build(&g, 0, 1, true);
            assert!(view.observation.contains("已在3座岛"));
            assert!(!View::build(&g, 1, 1, true)
                .observation
                .contains("已在3座岛"));
            assert!(storage::decode(&serde_json::to_vec(&g).unwrap()).is_ok());
        }
    }
}
#[test]
fn no_retroactive_awards_for_older_saves() {
    let mut data = serde_json::to_value(play(2)).unwrap();
    data["schema"] = serde_json::json!(3);
    data["voyage"].as_object_mut().unwrap().remove("callings");
    let g = storage::decode(&serde_json::to_vec(&data).unwrap()).unwrap();
    assert_eq!(g.schema, storage::LATEST);
    let v = g.voyage.unwrap();
    assert!(v.callings.is_none() && v.milestones().is_none());
}
