use super::*;
use crate::{calling::Calling, storage};
fn win(rare: bool) -> (Game, Voyage) {
    let mut g = Game::new(741);
    g.schema = storage::LATEST;
    g.speed = 0;
    let mut v = Voyage::new("forge".into(), false, 1);
    v.callings = Some([0, 1, 2].map(Calling::new));
    v.harbors = Some(Default::default());
    let team = [0, v.partner(&g, 0).unwrap()];
    assert!(v.dive_order(&g, Action::Enter { site: 0, team }));
    for (turn, choice) in [1, u8::from(rare), 0, 3, 3, 4, 2].into_iter().enumerate() {
        assert!(v.dive_order(&g, Action::Move { turn, choice }));
    }
    assert_eq!(v.dives[0].outcome, Some(End::Won));
    (g, v)
}
#[test]
fn one_core_even_when_the_shared_prize_is_unclaimed() {
    for rare in [false, true] {
        let (mut g, v) = win(rare);
        for tool in TOOLS {
            let mut run = v.clone();
            let offer = run.recipe(&g, 0, 2, tool).unwrap();
            let mut expected = run.ledger.clone();
            expected.pay(&offer.cost);
            let order = || Action::Forge {
                offer: offer.clone(),
            };
            assert!(run.dive_order(&g, order()));
            assert!(!run.dive_order(&g, order()));
            assert_eq!(run.ledger, expected);
            assert_eq!(*tool.charges(&mut run.people[2]), if rare { 3 } else { 2 });
            assert!(run.dive_order(
                &g,
                Action::Claim {
                    run: 0,
                    split: Split::Sell
                }
            ));
            assert!(!run.dive_order(&g, order()));
            g.voyage = Some(run);
            let data = serde_json::to_value(&g).unwrap();
            let mut restored = storage::decode(&serde_json::to_vec(&data).unwrap()).unwrap();
            assert!(!restored
                .voyage
                .take()
                .unwrap()
                .dive_order(&restored, order()));
            for key in ["gain", "owner", "completed", "run", "before"] {
                let mut bad = data.clone();
                bad["voyage"]["dives"][0]["craft"][key] = json!(90);
                assert!(
                    storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err(),
                    "{key}"
                );
            }
        }
    }
}
#[test]
fn old_victory_can_be_forged_once_after_upgrade() {
    let (mut g, v) = win(false);
    g.schema = 16;
    g.voyage = Some(v);
    let mut loaded = storage::decode(&serde_json::to_vec(&g).unwrap()).unwrap();
    assert_eq!(loaded.schema, storage::LATEST);
    let mut v = loaded.voyage.take().unwrap();
    let offer = v.recipe(&loaded, 0, 1, Tool::Line).unwrap();
    let mut invalid = offer.clone();
    invalid.cost.gold = 0;
    assert!(!v.forge(&loaded, invalid));
    v.ledger.wood = 0;
    assert!(!v.forge(&loaded, offer.clone()));
    v.ledger.wood = 1;
    v.people[1].rope = 11;
    assert!(!v.forge(&loaded, offer.clone()));
    let cap = v.recipe(&loaded, 0, 1, Tool::Line).unwrap();
    assert!(!v.forge(&loaded, cap));
    v.people[1].rope = 0;
    assert!(v.forge(&loaded, offer));
    assert_eq!(v.ledger.wood, 0);
    assert!(!v.dives_valid(&g));
}
#[test]
fn lock_loadout_after_first_fork_and_replay_only_earlier_crafts() {
    for tool in TOOLS {
        let (g, mut v) = win(true);
        let offer = v.recipe(&g, 0, 0, tool).unwrap();
        assert!(v.forge(&g, offer));
        v.event = 9;
        let team = [0, v.partner(&g, 0).unwrap()];
        assert!(v.dive_order(&g, Action::Enter { site: 1, team }));
        assert!(!v.equip(Some(1)));
        assert!(v.equip(Some(0)));
        assert!(v.equip(None));
        assert!(v.equip(Some(0)));
        assert!(!v.equip(Some(0)));
        assert!(v.dive_order(&g, Action::Move { turn: 0, choice: 1 }));
        assert!(!v.equip(None));
        let b = v.replay(&g, &v.dives[1]).unwrap();
        assert_eq!(b.tool, Some(tool));
        assert!(b.rare);
        if tool == Tool::Lantern {
            assert_eq!(b.charge, 2);
        }
        if tool == Tool::Line {
            assert_eq!(b.life, 10);
        }
        let mut invalid = v.clone();
        invalid.dives[0].craft.as_mut().unwrap().completed = 2;
        assert!(!invalid.craft_valid(&g, 1, &invalid.dives[1]));
        let mut absent = v.clone();
        absent.dives[1].team = [1, 2];
        assert!(!absent.craft_valid(&g, 1, &absent.dives[1]));
        assert_eq!(v.replay(&g, &v.dives[0]).unwrap().tool, None);
    }
}
#[test]
fn plate_absorbs_only_first_unblocked_hit_and_line_only_first_dive() {
    for rare in [false, true] {
        let mut b = Board::new(19, 2, 2, [2, 3]);
        b.tool = Some(Tool::Line);
        b.rare = rare;
        b.tide = 3;
        assert!(b.advance(1));
        let left = if rare { 10 } else { 9 };
        assert_eq!(b.life, left);
        b.tide = 3;
        assert!(b.advance(1));
        assert_eq!(b.life, left - 3);
        let mut b = Board::new(19, 2, 2, [2, 3]);
        b.tool = Some(Tool::Plate);
        b.rare = rare;
        for _ in 0..3 {
            assert!(b.advance(0));
        }
        b.threat = 2;
        assert!(b.advance(3));
        assert!(!b.triggered);
        b.threat = 3;
        assert!(b.advance(2));
        assert_eq!(b.life, left);
        b.threat = 3;
        assert!(b.advance(2));
        assert_eq!(b.life, left - 3);
    }
}

#[test]
fn bell_requires_current_save_and_locks_at_first_fork() {
    let (mut g, mut v) = win(false);
    v.dives.clear();
    let team = [0, v.partner(&g, 0).unwrap()];
    assert!(v.dive_order(&g, Action::Enter { team, site: 0 }));
    let toggle = |enabled| Action::Bell { enabled };
    assert!(v.dive_order(&g, toggle(true)));
    assert!(!v.dive_order(&g, toggle(true)));
    g.schema = 17;
    assert!(!v.dives_valid(&g));
    g.schema = 18;
    assert!(v.dive_order(&g, toggle(false)));
    let base = v.replay(&g, &v.dives[0]).unwrap();
    assert!(v.dive_order(&g, toggle(true)));
    let raised = v.replay(&g, &v.dives[0]).unwrap();
    assert_eq!(raised.foe, base.foe + 3);
    assert_eq!(
        raised.prize(741, Split::Sell).gold,
        base.prize(741, Split::Sell).gold + 4
    );
    assert!(v.dive_order(&g, Action::Move { turn: 0, choice: 0 }));
    assert!(!v.dive_order(&g, toggle(false)));
    assert!(v.dives_valid(&g));
}

#[test]
fn pearl_offering_spends_only_earned_pearls_and_reduces_actual_prize() {
    let mut b = Board::new(19, 1, 1, [3, 3]);
    b.ring();
    for _ in 0..3 {
        assert!(b.advance(0));
    }
    assert!(!b.advance(9));
    assert!(b.advance(5));
    let mut plain = b.clone();
    plain.bell = false;
    assert!(!plain.advance(9));
    let old = b.clone();
    let expected = b.options().into_iter().find(|p| p["id"] == 9).unwrap();
    assert!(b.advance(9));
    assert_eq!(expected["pearls"], 0);
    assert_eq!(b.pearls, 0);
    assert_eq!(
        b.prize(19, Split::Sell).gold + 3,
        old.prize(19, Split::Sell).gold
    );
    assert_eq!(
        b.prize(19, Split::Supply).herbs + 1,
        old.prize(19, Split::Supply).herbs
    );
    assert!(b.advance(6));
    assert_eq!(b.pearls, 3);
    assert!(!b.advance(9));
}

#[test]
fn frame_replay_has_no_side_effects() {
    let (g, v) = win(true);
    let request = |step| {
        serde_json::from_value::<Study>(json!({"generation":1,"instance":v.id,"run":0,"step":step}))
            .unwrap()
    };
    let before = serde_json::to_value(&v).unwrap();
    let moves = &v.dives[0].moves;
    for step in 0..=moves.len() {
        let frame = v.study(&g, request(step)).unwrap();
        assert_eq!(frame["next"], json!(moves.get(step)));
        assert_eq!(frame["board"]["turn"], step);
    }
    assert_eq!(v.study(&g, request(moves.len())).unwrap()["end"], "won");
    assert!(v.study(&g, request(moves.len() + 1)).is_none());
    assert_eq!(serde_json::to_value(&v).unwrap(), before);
}

#[test]
fn practice_branches_cannot_rewrite_a_completed_run() {
    let (g, v) = win(true);
    let mut q = Study {
        generation: 1,
        instance: v.id.clone(),
        run: 0,
        step: 0,
        branch: Some(vec![2]),
        auto: false,
    };
    assert!(v.study(&g, q).is_none());
    let before = serde_json::to_value(&v).unwrap();
    q = Study {
        generation: 1,
        instance: v.id.clone(),
        run: 0,
        step: 0,
        branch: Some(vec![0, 0, 0]),
        auto: true,
    };
    let report = v.study(&g, q).unwrap();
    assert_eq!(report["end"], "won");
    assert_eq!(report["board"]["pearls"], 0);
    let mut check = v.dives[0].clone();
    check.moves = serde_json::from_value(report["branch"].clone()).unwrap();
    assert_eq!(json!(v.replay(&g, &check).unwrap()), report["board"]);
    assert_eq!(serde_json::to_value(&v).unwrap(), before);
}

#[test]
fn medals_are_earned_only_on_actual_elite_wins() {
    let (g, mut v) = win(true);
    assert_eq!(v.honors(&g)["points"], 0);
    v.dives.clear();
    let team = [0, v.partner(&g, 0).unwrap()];
    assert!(v.dive_order(&g, Action::Enter { team, site: 0 }));
    assert!(v.dive_order(&g, Action::Bell { enabled: true }));
    for (turn, choice) in [1, 1, 1, 5, 6, 7].into_iter().enumerate() {
        assert_eq!(v.honors(&g)["clears"], 0);
        assert!(v.dive_order(&g, Action::Move { turn, choice }));
    }
    while v.diving() {
        let b = v.replay(&g, &v.dives[0]).unwrap();
        assert!(v.dive_order(
            &g,
            Action::Move {
                turn: b.turn,
                choice: b.advice().unwrap()
            }
        ));
    }
    let h = v.honors(&g);
    assert_eq!(h["clears"], 1);
    let b = v.replay(&g, &v.dives[0]).unwrap();
    assert_eq!(h["scores"][0]["goals"], json!([true, true, b.life >= 7]));
    let points = 125
        + 20 * (2 + usize::from(b.life >= 7))
        + 5 * b.turns_left
        + usize::from(b.life + b.pearls);
    assert_eq!(h["points"], points);
    assert!(v.dive_order(
        &g,
        Action::Claim {
            run: 0,
            split: Split::Sell
        }
    ));
    assert_eq!(v.honors(&g), h);
}
