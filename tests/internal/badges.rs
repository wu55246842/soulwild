//! Follow normal journey commands without granting goods, XP or achievements.
//! A timestamp is the first sampled tick, not necessarily the unlock tick.
use super::*;
use crate::frontier::Order as Trip;
use crate::grotto::{Action, Split};
fn awards(g: &Game) -> Vec<&'static str> {
    g.voyage.as_ref().unwrap().achievements()
}
fn travel(g: &mut Game, action: Trip) -> bool {
    let mut v = g.voyage.take().unwrap();
    let done = v.explore_outer(g, v.frontier.revision, action);
    g.voyage = Some(v);
    done
}
fn caves(g: &mut Game) {
    let mut v = g.voyage.take().unwrap();
    for site in 0..3 {
        for i in 0..3 {
            let info = v.grotto_info(g).unwrap();
            let Some(j) = info["crew"][i]["invite"].as_u64() else {
                continue;
            };
            if !v.dive_order(
                g,
                Action::Enter {
                    site,
                    team: [i, j as usize],
                },
            ) {
                continue;
            }
            for turn in 0..40 {
                if !v.diving() {
                    break;
                }
                let state = v.grotto_info(g).unwrap();
                let choice = state["advice"].as_u64().unwrap_or(0) as u8;
                assert!(v.dive_order(g, Action::Move { choice, turn }));
            }
            assert!(!v.diving());
            let state = v.grotto_info(g).unwrap();
            if let Some(run) = state["claims"][0]["run"].as_u64() {
                assert!(v.dive_order(
                    g,
                    Action::Claim {
                        run: run as usize,
                        split: Split::Gift
                    }
                ));
                let info = v.grotto_info(g).unwrap();
                for row in info["cores"].as_array().unwrap() {
                    if row["plans"].as_array().unwrap().iter().any(|p| {
                        v.dive_order(
                            g,
                            Action::Forge {
                                offer: serde_json::from_value(p.clone()).unwrap(),
                            },
                        )
                    }) {
                        break;
                    }
                }
                break;
            }
        }
    }
    g.voyage = Some(v);
}
#[test]
fn career_badges() {
    let mut g = crate::server::full_campaign(741, 1);
    g.speed = 0;
    let mut seen = std::collections::BTreeMap::new();
    let mut shop = None;
    let mut wills = 0;
    let mut bought = [0u32; 4];
    for day in 0..=190 {
        for _ in 0..8 {
            for _ in 0..45 {
                g.step()
            }
            g.speed = 0;
            let tick = g.tick;
            if !seen.contains_key("FIELD_MEDIC") && data(&g).era.quest.party.is_some() {
                let p = json!(data(&g).era.quest.party);
                let started = p["started"].as_u64().unwrap();
                let round = p["round"].as_u64().unwrap() as u32;
                order(
                    &mut g,
                    Order::AidTeam {
                        tick,
                        started,
                        round,
                        retreat: false,
                    },
                );
            }
        }
        let tick = g.tick;
        if day >= 12 {
            if day >= 50 && (!seen.contains_key("MASTERWORK") || !seen.contains_key("BUILDER")) {
                let v = g.voyage.as_mut().unwrap();
                for (good, count) in [(3, v.ledger.ore), (1, v.ledger.wood), (2, v.ledger.herb)] {
                    if count >= 6 || v.ledger.gold < 25 {
                        continue;
                    }
                    let mut quotes = (0..5)
                        .map(|i| {
                            (
                                v.ports[i].prices()[good] + u32::from(!v.ports[i].route) * 3,
                                i,
                            )
                        })
                        .collect::<Vec<_>>();
                    quotes.sort_unstable();
                    for (quote, k) in quotes {
                        if v.trade(k, good, 0, quote) {
                            bought[good] += 1;
                            break;
                        }
                    }
                }
            }
            for pair in 0..3 {
                if !seen.contains_key("EMBASSY") {
                    order(&mut g, Order::Compact { tick, pair });
                }
            }
            if !seen.contains_key("MASTERWORK") {
                order(
                    &mut g,
                    Order::Train {
                        tick,
                        hero: 0,
                        role: 1,
                    },
                );
                for grade in 0..3 {
                    order(
                        &mut g,
                        Order::Temper {
                            tick,
                            hero: 0,
                            grade,
                        },
                    );
                }
            }
            if !seen.contains_key("REFUGE") {
                for port in 0..5 {
                    order(&mut g, Order::Protect { tick, port });
                }
            }
            if day % 12 == 0 && !seen.contains_key("HEIR") {
                let partners: Vec<_> = data(&g)
                    .citizens
                    .iter()
                    .enumerate()
                    .filter_map(|(i, p)| p.partner.map(|j| (i, j)))
                    .collect();
                for (person, j) in partners {
                    wills += u32::from(order(
                        &mut g,
                        Order::Will {
                            tick,
                            person,
                            heir: Some(j),
                        },
                    ));
                }
            }
            if !seen.contains_key("BUILDER") {
                let v = g.voyage.as_mut().unwrap();
                let rev = v.works[0].revision;
                for kind in 0..4 {
                    if v.commission(tick, 0, kind, rev) {
                        break;
                    }
                }
            }
            if !seen.contains_key("REOPEN") {
                let v = g.voyage.as_ref().unwrap();
                if let Some((i, p)) = shop.take() {
                    if !v.busy(i) {
                        g.agents[i].change(p, tick);
                    } else {
                        shop = Some((i, p))
                    }
                } else if day % 4 == 0 {
                    let lives = json!(v.living.as_ref().unwrap().people);
                    if let Some(i) = (0..3).find(|&i| !v.busy(i) && !lives[i]["stall"].is_null()) {
                        let mut p = g.agents[i].persona.clone();
                        shop = Some((i, p.clone()));
                        p.soul.push_str("，绝不经商");
                        assert!(p.valid());
                        g.agents[i].change(p, tick);
                    }
                }
            }
            if day == 42 || day == 120 {
                caves(&mut g);
            }
        }
        matrix::choose(&mut g, 2, 741, day + 1);
        for id in awards(&g) {
            seen.entry(id).or_insert(tick);
        }
    }
    assert!(wills > 0 && bought[1] > 0 && bought[3] > 0);
    assert!(seen.contains_key("HEIR") && seen.contains_key("MASTERWORK"));
    g = reload(&g);
    for island in 0..3 {
        assert!(travel(&mut g, Trip::Sail { island }));
        for _ in 0..500 {
            g.step()
        }
        g.speed = 0;
        for cell in [28, 13, 34] {
            assert!(travel(&mut g, Trip::Walk { cell }));
            assert!(travel(&mut g, Trip::Investigate { choice: 0 }));
        }
        assert!(travel(&mut g, Trip::Return));
        for _ in 0..500 {
            g.step()
        }
        g.speed = 0;
    }
    g = reload(&g);
    let final_ids = awards(&g);
    for &id in &final_ids {
        seen.entry(id).or_insert(g.tick);
    }
    assert!(seen.keys().all(|key| final_ids.contains(key)));
    assert!(final_ids.contains(&"NINE_BEACONS"));
    assert!(final_ids.contains(&"REOPEN"));
    let v = g.voyage.as_ref().unwrap();
    let mut next = v.carry_over("season-two".into()).unwrap();
    let mut season = Game::new(hash(g.map.seed ^ next.legacy.as_ref().unwrap().season));
    for (a, old) in season.agents.iter_mut().zip(&g.agents) {
        a.persona = old.persona.clone();
        a.mind = crate::sim::Mind::fallback(&a.persona);
    }
    next.living_legacy(v, &season);
    season.speed = u32::from(next.auto);
    season.schema = storage::LATEST;
    season.voyage = Some(next);
    assert!(awards(&reload(&season)).contains(&"NEW_SEASON"));
    let mut paper = crate::server::full_campaign(741, 1);
    paper.speed = 0;
    paper.voyage.as_mut().unwrap().auto = false;
    for _ in 0..2 {
        for _ in 0..600 {
            if paper.voyage.as_ref().unwrap().waiting {
                break;
            }
            paper.step()
        }
        let mut book = paper.voyage.take().unwrap();
        let rev = book.revision;
        assert!(book.resolve(&mut paper, rev, 0, format!("cmd-{rev}")));
        paper.voyage = Some(book);
    }
    let mut book = paper.voyage.take().unwrap();
    assert!(book.field_send(&mut paper, 0, 0, false));
    paper.voyage = Some(book);
    for _ in 0..500 {
        if paper.voyage.as_ref().unwrap().field_wait() {
            break;
        }
        paper.step()
    }
    let mut book = paper.voyage.take().unwrap();
    for (revision, cell) in [2, 7, 10, 11, 12, 13, 14, 17, 22].into_iter().enumerate() {
        assert!(book.restore_print(&mut paper, 0, revision as u32, 1, cell));
    }
    assert!(book.restore_print(&mut paper, 0, 9, 5, 0));
    paper.voyage = Some(book);
    assert!(awards(&reload(&paper)).contains(&"RUBBING"));
    println!(
        "CAREER {}",
        json!({"seed":741,"difficulty":1,"firstObserved":seen,"marketUnits":bought,"acceptedWills":wills,
 "reloadedAt":g.tick,"secondSeason":awards(&reload(&season)),"manualSurvey":awards(&reload(&paper)),"surveyTick":paper.tick})
    );
}
