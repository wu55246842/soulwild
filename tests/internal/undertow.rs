//! Scripted runs use production moves, including resource costs and lethal turns.
use super::*;

fn simulate(mut b: Board, route: [u8; 3], skills: bool) -> (bool, u8, u8) {
    for m in route {
        assert!(b.advance(m));
    }
    while b.end().is_none() {
        let mut m = if b.exposed {
            2
        } else if b.charge == 2 {
            4
        } else {
            3
        };
        if skills && !b.exposed {
            for slot in 0..2 {
                let ready = match b.roles[slot] {
                    0 => b.charge == 0,
                    1 => b.life <= 6,
                    2 | 5 => b.threat >= 3,
                    3 => b.life > b.threat,
                    _ => b.foe <= 5 || b.threat <= 1,
                };
                if !b.used[slot] && ready {
                    m = 5 + slot as u8;
                    break;
                }
            }
        }
        assert!(b.advance(m));
    }
    (b.end() == Some(End::Won), b.life, b.pearls)
}

#[test]
fn compare_loadouts_and_roles() {
    const N: usize = 32 * 21;
    for route in [[0, 0, 0], [1, 1, 0], [1, 1, 1]] {
        let mut wins = [[0; 2]; 7];
        let mut pairs = [0; 21];
        for seed in 0..32 {
            let mut pair = 0;
            for a in 0..6 {
                for b in a..6 {
                    for (kit, result) in wins.iter_mut().enumerate() {
                        let mut board = Board::new(seed, 2, 2, [a, b]);
                        if kit != 0 {
                            board.tool =
                                Some([Tool::Plate, Tool::Line, Tool::Lantern][(kit - 1) / 2]);
                            board.rare = kit % 2 == 0;
                            if board.tool == Some(Tool::Lantern) {
                                board.charge = 1 + u8::from(board.rare);
                            }
                        }
                        for (i, entry) in result.iter_mut().enumerate() {
                            let (won, life, pearls) = simulate(board.clone(), route, i == 1);
                            assert!(life <= 10 && pearls <= 12);
                            *entry += usize::from(won);
                            if i == 1 && kit == 0 {
                                pairs[pair] += usize::from(won);
                            }
                        }
                    }
                    pair += 1;
                }
            }
        }
        println!("loadout {route:?} of {N} {wins:?} unarmed skills {pairs:?}");
        if route != [1, 1, 1] {
            assert_eq!(wins[0][0], N);
        }
        for i in [1, 3, 5] {
            assert!(wins[i + 1][0] >= wins[i][0]);
        }
        if route == [1, 1, 1] {
            assert!(wins[4][0] > wins[0][0]);
            assert!(pairs.iter().max() > pairs.iter().min());
        }
    }
}

fn arena(seed: u32, site: usize, roles: [usize; 2]) -> Board {
    let mut b = Board::new(seed, site, 2, roles);
    b.ring();
    for _ in 0..3 {
        assert!(b.advance(0));
    }
    b
}
#[test]
fn elite_traits_match_the_telegraph() {
    for site in 0..3 {
        let mut fired = 0;
        for seed in 0..32 {
            let mut b = arena(seed, site, [0, 1]);
            if site == 2 {
                assert!(b.advance(3) && b.advance(3));
            }
            if !b.hazard {
                continue;
            }
            fired += 1;
            let strength = b.foe;
            b.charge = 1;
            let mut guard = b.clone();
            let preview = b.options().into_iter().find(|p| p["id"] == 2).unwrap();
            assert!(b.advance(2));
            assert_eq!(preview["life"], b.life);
            assert_eq!(preview["charge"], b.charge);
            assert_eq!(preview["foe"], b.foe);
            match site {
                0 => assert_eq!(b.foe, strength - 1),
                1 => {
                    assert_eq!(b.charge, 0);
                    assert!(guard.advance(3));
                    assert_eq!(guard.charge, 2);
                }
                _ => {
                    assert!(guard.threat >= 2);
                    assert_eq!(b.life, 10 - guard.threat);
                }
            }
        }
        assert!(fired > 0);
    }
}

#[test]
fn link_needs_both_skills_once_and_is_symmetric() {
    for a in 0..6 {
        for c in a..6 {
            let mut b = arena(12, 2, [a, c]);
            assert_eq!(b.link(), arena(12, 2, [c, a]).link());
            assert!(!b.advance(7));
            assert!(b.advance(5));
            assert!(!b.advance(7));
            assert!(b.advance(6));
            let [hit, _, _, _, pearls] = b.link();
            let old = b.clone();
            assert!(b.advance(7));
            assert_eq!(b.pearls, old.pearls + pearls);
            assert_eq!(b.foe, old.foe - hit);
            assert!(b.linked && !b.advance(7));
            let mut plain = old;
            plain.bell = false;
            assert!(!plain.advance(7));
        }
    }
}

#[test]
fn gear_actions_do_not_spend_passive_charges() {
    for tool in [Tool::Plate, Tool::Line, Tool::Lantern] {
        for rare in [false, true] {
            let mut b = arena(741, 2, [0, 3]);
            assert!(!b.advance(8));
            b.tool = Some(tool);
            b.rare = rare;
            b.life = 5;
            b.threat = 1;
            let foe = b.foe;
            let n = 2 + u8::from(rare);
            let mut normal = b.clone();
            normal.bell = false;
            assert!(!normal.advance(8));
            assert!(b.advance(8));
            assert!(b.invoked && !b.triggered);
            assert!(!b.advance(8));
            match tool {
                Tool::Plate => assert_eq!((b.life, b.foe), (5, foe - n)),
                Tool::Line => assert_eq!((b.life, b.foe), (5 + n, foe - 2)),
                Tool::Lantern => assert_eq!((b.charge, b.foe), (2, foe - 1 - n)),
            }
        }
    }
}

#[test]
fn three_turn_advice_is_legal_repeatable_and_optional() {
    assert_eq!(Board::new(741, 0, 1, [1, 2]).advice(), None);
    for site in 0..3 {
        for seed in 0..8 {
            let mut b = arena(seed, site, [1, 4]);
            while b.end().is_none() {
                let before = b.clone();
                let choice = b.advice().unwrap();
                assert_eq!(Some(choice), b.advice());
                assert_eq!(before, b);
                assert!(b.advance(choice));
            }
            assert_eq!(b.advice(), None);
        }
    }
}

#[test]
fn deep_tide_matrix_checks_all_pairs_with_and_without_gear() {
    let mut clears = [0; 7];
    let mut fixed = [0; 7];
    let mut safe = [0; 3];
    let mut used = [0; 10];
    for seed in 0..32 {
        for a in 0..6 {
            for c in a..6 {
                for site in 0..3 {
                    let mut b = arena(seed, site, [a, c]);
                    while let Some(m) = b.advice() {
                        assert!(b.advance(m));
                    }
                    safe[site] += usize::from(b.end() == Some(End::Won));
                }
                for kit in 0..7 {
                    let mut b = Board::new(seed, 2, 2, [a, c]);
                    b.ring();
                    if kit != 0 {
                        b.tool = Some([Tool::Plate, Tool::Line, Tool::Lantern][(kit - 1) / 2]);
                        b.rare = kit % 2 == 0;
                        if b.tool == Some(Tool::Lantern) {
                            b.charge = 1 + u8::from(b.rare);
                        }
                    }
                    fixed[kit] += usize::from(simulate(b.clone(), [1, 1, 1], false).0);
                    for _ in 0..3 {
                        assert!(b.advance(1));
                    }
                    while let Some(m) = b.advice() {
                        assert!(b.advance(m));
                        used[m as usize] += 1;
                    }
                    clears[kit] += usize::from(b.end() == Some(End::Won));
                }
            }
        }
    }
    println!("elite matrix of 672 high {safe:?} deep fixed {fixed:?} deep advisor {clears:?} moves {used:?}");
    assert!(safe.iter().all(|&n| n >= 600));
    assert!(clears[0] > fixed[0]);
    assert!(used[7] > 0 && used[8] > 0 && used[9] > 0);
}
