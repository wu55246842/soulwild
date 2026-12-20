use crate::{sim::Game, storage, voyage::Voyage};

fn distress_game() -> Game {
    let mut g = storm(false);
    g.voyage.as_mut().unwrap().rescues = Some(vec![]);
    choose(&mut g, 2);
    until(&mut g);
    choose(&mut g, 0);
    wait_for_help(&mut g);
    assert_eq!(v(&g).distress().unwrap().scout, 2);
    g
}
fn wait_for_help(g: &mut Game) {
    for _ in 0..700 {
        if v(g).rescue_wait() || v(g).distress().is_none() {
            return;
        }
        g.step();
        if g.tick % 7 == 0 {
            *g = restore(g)
        }
    }
    panic!("rescue stalled")
}
fn assist(g: &mut Game, stage: crate::rescue::Stage, n: usize) -> bool {
    let mut s = g.voyage.take().unwrap();
    let ok = s.assist(g, 8, stage, n);
    g.voyage = Some(s);
    *g = restore(g);
    ok
}
#[test]
fn rescue_carry_repay_once_only_after_discharge() {
    use crate::rescue::Stage::*;
    let mut g = distress_game();
    assert_eq!(g.speed, 0);
    assert_eq!(
        v(&g).rescue_info(&g).unwrap()["offered"][1]["term"],
        "favor"
    );
    assert!(!assist(&mut g, Signal, 2));
    assert!(assist(&mut g, Signal, 1));
    assert!(!assist(&mut g, Signal, 1));
    assert!(v(&g).busy(2) && v(&g).busy(1) && !v(&g).busy(0));
    wait_for_help(&mut g);
    assert_eq!(g.agents[1].pos, g.agents[2].pos);
    assert_eq!(g.speed, 0);
    assert!(assist(&mut g, Triage, 1));
    assert!(!assist(&mut g, Triage, 1));
    while v(&g).distress().is_some() {
        assert_eq!(v(&g).people[1].favor[2], 1);
        assert_eq!(g.agents[1].pos, g.agents[2].pos);
        assert!(g.tick < 4000);
        g.step();
        if g.tick % 5 == 0 {
            g = restore(&g)
        }
    }
    assert_eq!(v(&g).people[1].favor[2], 0);
    assert!(v(&g).recall(1).contains("已还人情true"));
    assert!(!v(&g).recall(0).contains("后救援"));
    assert!(!assist(&mut g, Triage, 0));
    until(&mut g);
    for _ in 9..12 {
        choose(&mut g, 0);
        until(&mut g);
    }
    let ore = v(&g).ledger.ore;
    choose(&mut g, 0);
    assert_eq!(v(&g).ledger.ore, ore);
}
#[test]
fn rescue_refusal_credit_and_corrupt_receipt() {
    use crate::rescue::Stage::*;
    let mut g = distress_game();
    g.agents[0].hp = 30;
    g.agents[1].persona.soul = "never help".into();
    assert_eq!(v(&g).rescue_info(&g).unwrap()["suggested"], 3);
    for i in 0..3 {
        assert!(!assist(&mut g, Signal, i))
    }
    let before = v(&g).debt;
    assert!(assist(&mut g, Signal, 3));
    assert!(!assist(&mut g, Signal, 3));
    wait_for_help(&mut g);
    assert_eq!(v(&g).debt, before + 12);
    assert_eq!(v(&g).people[1].favor[2], 1);
    g.voyage.as_mut().unwrap().rescues.as_mut().unwrap()[0].bill = 0;
    assert!(storage::decode(&serde_json::to_vec(&g).unwrap()).is_err());
}
#[test]
fn field_care_spends_one_herb_and_no_extra_food() {
    use crate::rescue::Stage::*;
    let mut g = distress_game();
    let food = v(&g).ledger.food;
    assert!(assist(&mut g, Signal, 1));
    assert_eq!(v(&g).ledger.food, food);
    wait_for_help(&mut g);
    g.voyage.as_mut().unwrap().ledger.herb = 0;
    assert!(!assist(&mut g, Triage, 0));
    g.voyage.as_mut().unwrap().ledger.herb = 1;
    assert!(assist(&mut g, Triage, 0));
    assert!(!assist(&mut g, Triage, 0));
    assert_eq!(v(&g).ledger.herb, 0);
    assert_eq!(v(&g).people[1].favor[2], 0);
}

#[test]
fn ag01_private_witness_and_stale_reply() {
    use crate::agents::View;
    for choice in [0, 2] {
        let mut g = storm(false);
        choose(&mut g, choice);
        while v(&g).event < 12 {
            until(&mut g);
            choose(&mut g, 0);
        }
        until(&mut g);
        for n in 0..45 {
            g.agents[1].note(g.tick, format!("other {n}"));
        }
        g.agents[0].note(g.tick, "PRIVATE-LAN");
        let mut g = restore(&g);
        for regional in [true, false] {
            let view = View::build(&g, 1, 33, regional);
            assert_eq!(view.observation.contains("主动让船"), choice == 2);
            assert_eq!(view.observation.contains("优先支援"), choice == 2);
            assert!(!view.observation.contains("PRIVATE-LAN"));
            assert!(!View::build(&g, 0, 33, regional)
                .observation
                .contains("主动让船"));
        }
        choose(&mut g, 0);
        let view = View::build(&g, 1, 33, true);
        assert!(view.key.accepts(&g, 1, 33));
        assert!(!view.key.accepts(&g, 1, 34));
        assert!(!view.key.accepts(&g, 0, 33));
        assert!(!view.key.accepts(&new(), 1, 33));
        assert!(!view.observation.contains("优先支援"));
        g.agents[1].revision += 1;
        assert!(!view.key.accepts(&g, 1, 33));
        let key = View::build(&g, 1, 33, false).key;
        g.tick += 101;
        assert!(!key.accepts(&g, 1, 33));
    }
}
#[test]
fn poor_buyer_redirects_an_ore_trader() {
    let mut g = new();
    let mut v = g.voyage.take().unwrap();
    v.ports[0].cash = 0;
    let a = &mut g.agents[0];
    a.bag.ore = 6;
    a.persona.prompt = "trade".into();
    a.persona.soul = "smart".into();
    a.mind = crate::sim::Mind::fallback(&a.persona);
    assert!(v.market_penalty(a, 1) > v.market_penalty(a, 2));
    g.voyage = Some(v);
    g.voyage.as_mut().unwrap().auto = true;
    g.speed = 1;
    g.step();
    assert_ne!(g.agents[0].dest, Some(0));
}
#[test]
fn arrival_food_is_never_sold_or_refunded_after_eating() {
    for stock in [0, 30] {
        for carried in 1..=5 {
            let mut g = new();
            let v = g.voyage.as_mut().unwrap();
            v.auto = true;
            v.ports[0].stock[0] = stock;
            for a in &mut g.agents {
                a.tired = 2
            }
            let a = &mut g.agents[0];
            a.tired = 0;
            a.energy = 10;
            a.dest = Some(0);
            a.pos = g.map.sites[0].pos;
            a.bag.food = carried;
            g.step();
            let a = &g.agents[0];
            let v = g.voyage.as_ref().unwrap();
            assert_eq!(a.decisions, 1);
            assert_eq!(a.bag.food + v.ports[0].stock[0], stock + carried - 1);
            assert_eq!(140 - v.ports[0].cash, carried.saturating_sub(3));
        }
    }
}
#[test]
fn market_cannot_discard_or_duplicate_goods() {
    let mut g = new();
    let p = g.map.landmark(1, "village").pos;
    let a = &mut g.agents[0];
    a.pos = p;
    a.dest = Some(0);
    a.bag.wood = 10;
    let mut v = g.voyage.take().unwrap();
    v.ports[0].cash = 4;
    let prev = a.bag.clone();
    a.bag.wood = 0;
    a.decisions = 1;
    a.note(0, "");
    v.after_action(0, a, &g.map, 1, (0, prev, 100));
    assert_eq!(a.bag.wood, 8);
    assert_eq!(a.bag.gold + v.ledger.gold, 19);
    assert_eq!(v.ports[0].stock[1], 18);
    assert_eq!(v.ports[0].cash, 0);
    assert!(!v.trade(0, 1, 0, 2));
    assert!(v.trade(0, 1, 0, 3));
    assert_eq!(v.ports[0].stock[1], 17);
    assert_eq!(v.ports[0].cash + v.ledger.gold + a.bag.gold, 19);
}
#[test]
fn dock_schedule_reservations_and_delivery() {
    let mut g = new();
    let mut v = g.voyage.take().unwrap();
    assert!(!v.dispatch(&mut g, 0, 4, 1));
    assert!(v.dispatch(&mut g, 0, 1, 1));
    assert_eq!(v.ledger.herb, 0);
    assert!(!v.dispatch(&mut g, 0, 1, 2));
    assert!(v.recall_delivery(&mut g, 1));
    assert!(!v.recall_delivery(&mut g, 1));
    assert_eq!(v.ledger.herb, 2);
    assert!(v.dispatch(&mut g, 1, 1, 1));
    g.voyage = Some(v);
    choose(&mut g, 1);
    for _ in 0..250 {
        if g.voyage.as_ref().unwrap().contracts.current.is_none() {
            break;
        }
        if g.speed == 0 {
            choose(&mut g, 0);
        }
        g.step();
        if g.tick % 13 == 0 {
            g = restore(&g);
        }
    }
    let v = g.voyage.as_ref().unwrap();
    assert_eq!(v.contracts.completed[1], 1);
    assert_eq!(v.contracts.past.len(), 2);
    assert_eq!(g.agents[1].pos, g.map.landmark(2, "village").pos);
    assert!(!v.offers(&g)[1]["available"].as_bool().unwrap());
}

fn new() -> Game {
    let mut g = Game::new(741);
    g.voyage = Some(Voyage::new("test".into(), false, 1));
    g.speed = 0;
    g
}
#[test]
fn scout_lamp_saves_time_once_and_survives_two_legs() {
    let mut g = new();
    g.voyage.as_mut().unwrap().journal = Some(Default::default());
    choose(&mut g, 0);
    until(&mut g);
    choose(&mut g, 0);
    let mut story = g.voyage.take().unwrap();
    assert!(!story.set_strategy(0, 0, 3, false));
    assert!(story.set_strategy(0, 0, 2, true));
    assert!(!story.set_strategy(0, 0, 1, true));
    let preview = story.field_info(&g).unwrap();
    let i = (0..3)
        .find(|&i: &usize| {
            let e = &preview["estimates"][i];
            e["lit_detour"].as_u64() < e["detour"].as_u64()
        })
        .unwrap();
    story.people[i].lamp = 0;
    assert!(!story.scout(&mut g, 0, i, true, true));
    story.people[i].lamp = 2;
    assert!(story.scout(&mut g, 0, i, true, true));
    assert!(!story.scout(&mut g, 0, i, true, true));
    assert!(!story.set_strategy(0, 1, 1, true));
    let record = story.field().unwrap().departure.as_ref().unwrap().clone();
    assert!(record.lamp && record.saved > 0 && !record.automatic);
    assert_eq!(story.people[i].lamp, 1);
    g.voyage = Some(story);
    g = restore(&g);
    let mut invalid = g.clone();
    invalid
        .voyage
        .as_mut()
        .unwrap()
        .journal
        .as_mut()
        .unwrap()
        .missions[0]
        .departure
        .as_mut()
        .unwrap()
        .saved = 0;
    assert!(storage::decode(&serde_json::to_vec(&invalid).unwrap()).is_err());
    for _ in 0..900 {
        g.step();
        if g.tick % 17 == 0 {
            g = restore(&g);
        }
        if v(&g).field_wait() {
            break;
        }
    }
    let mut story = g.voyage.take().unwrap();
    let m = story.field().unwrap();
    assert_eq!(m.arrived, Some(record.expected));
    assert!(m.via.is_some());
    assert_eq!(story.people[i].lamp, 1);
    let xp = story.people[i].xp;
    assert!(story.field_answer(&mut g, 0, 1));
    assert!(!story.field_answer(&mut g, 0, 1));
    assert_eq!(story.people[i].xp, xp + 2);
}
#[test]
fn tide_and_evidence_preserve_legacy_and_respect_charges() {
    for priority in 0..=2 {
        let mut g = new();
        let story = g.voyage.as_mut().unwrap();
        story.auto = true;
        story.journal = Some(crate::field::Journal {
            strategy: Some(crate::field::Strategy {
                priority,
                lamps: false,
                revision: 7,
            }),
            ..Default::default()
        });
        g.speed = 1;
        for _ in 0..8000 {
            g.step();
            let story = v(&g);
            if story.ending.is_some() {
                break;
            }
            if let Some(m) = story.field().filter(|m| m.agent.is_none()) {
                let info = story.field_info(&g).unwrap();
                let who = info["suggested"].as_u64().unwrap() as usize;
                let via = info["detour"].as_bool().unwrap();
                let e = &info["estimates"][who];
                assert!(e["free"].as_bool().unwrap() && info["lamp"] == false);
                if priority == 0 {
                    assert_eq!(info["favorite"], info["suggested"]);
                    assert_eq!(info["preferred"], info["detour"]);
                } else {
                    let due = |p: &serde_json::Value, via: bool| {
                        p["free"] == true
                            && g.tick + p[if via { "detour" } else { "direct" }].as_u64().unwrap()
                                <= m.deadline
                    };
                    let options = info["estimates"].as_array().unwrap();
                    if options.iter().any(|p| due(p, false) || due(p, true)) {
                        assert!(due(e, via));
                    }
                    if priority == 2 && options.iter().any(|p| due(p, true)) {
                        assert!(via);
                    }
                }
            }
        }
        let story = v(&g);
        assert_eq!(story.event, 25);
        for m in &story.journal.as_ref().unwrap().missions {
            let d = m.departure.as_ref().unwrap();
            assert!(d.automatic && !d.lamp);
            assert_eq!(d.tick, m.opened + 20);
            assert_eq!(d.priority, priority);
        }
        let book = story.carry_over("second".into()).unwrap().journal.unwrap();
        let strategy = book.strategy.unwrap();
        assert_eq!((strategy.priority, strategy.revision), (priority, 0));
        assert!(book.missions.is_empty());
    }
}
#[test]
fn prints_are_optional_persistent_and_reward_once() {
    let mut g = new();
    g.voyage.as_mut().unwrap().journal = Some(Default::default());
    choose(&mut g, 0);
    until(&mut g);
    choose(&mut g, 0);
    let mut story = g.voyage.take().unwrap();
    assert!(!story.restore_print(&mut g, 0, 0, 1, 0));
    assert!(story.field_send(&mut g, 0, 0, false));
    g.voyage = Some(story);
    for _ in 0..500 {
        g.step();
        if v(&g).field_wait() {
            break;
        }
    }
    let t = g.tick;
    let mut story = g.voyage.take().unwrap();
    assert!(!story.restore_print(&mut g, 0, 0, 1, 25));
    assert!(story.restore_print(&mut g, 0, 0, 1, 0));
    assert!(!story.restore_print(&mut g, 0, 0, 1, 1));
    assert!(story.restore_print(&mut g, 0, 1, 5, 0));
    assert!(story.restore_print(&mut g, 0, 2, 4, 0));
    assert_eq!(story.field().unwrap().rubbing.as_ref().unwrap().cells[0], 2);
    for n in 3..5 {
        assert!(story.restore_print(&mut g, 0, n, 4, 0));
    }
    assert!(!story.restore_print(&mut g, 0, 5, 4, 0));
    assert!(story.restore_print(&mut g, 0, 5, 3, 0));
    for (n, cell) in [2, 7, 10, 11, 12, 13, 14, 17, 22].into_iter().enumerate() {
        assert!(story.restore_print(&mut g, 0, n as u32 + 6, 1, cell));
    }
    g.voyage = Some(story);
    g = restore(&g);
    let mut story = g.voyage.take().unwrap();
    let old = (
        story.people[0].xp,
        story.people[0].rope,
        g.agents[0].bag.renown,
    );
    assert!(story.restore_print(&mut g, 0, 15, 5, 0));
    assert!(!story.restore_print(&mut g, 0, 16, 5, 0));
    assert_eq!(
        (
            story.people[0].xp,
            story.people[0].rope,
            g.agents[0].bag.renown
        ),
        (old.0 + 1, old.1 + 1, old.2 + 1)
    );
    g.voyage = Some(story);
    let mut bad = serde_json::to_value(&g).unwrap();
    bad["voyage"]["journal"]["missions"][0]["rubbing"]["cells"][0] = serde_json::json!(1);
    assert!(storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err());
    g = restore(&g);
    assert_eq!(g.tick, t);
    let mut story = g.voyage.take().unwrap();
    assert!(story.field_answer(&mut g, 0, 1));
    assert!(!story.restore_print(&mut g, 0, 16, 5, 0));
}
#[test]
fn field_reservation_and_receipt_resume() {
    let mut g = new();
    g.voyage.as_mut().unwrap().journal = Some(Default::default());
    choose(&mut g, 0);
    until(&mut g);
    choose(&mut g, 0);
    assert!(v(&g).field_wait());
    let first_tick = g.tick;
    g.step();
    assert_eq!(g.tick, first_tick);
    let mut story = g.voyage.take().unwrap();
    assert!(story.dispatch(&mut g, 0, 0, 2));
    assert!(!story.field_send(&mut g, 0, 2, true));
    assert!(story.field_send(&mut g, 0, 1, true));
    assert!(story.recall_delivery(&mut g, 1));
    assert!(!story.dispatch(&mut g, 1, 0, 1));
    assert!(!story.field_answer(&mut g, 0, 1));
    assert!(!story.field_send(&mut g, 0, 2, true));
    g.voyage = Some(story);
    for _ in 0..800 {
        g.step();
        if g.tick % 9 == 0 {
            g = restore(&g)
        }
        if v(&g).field_wait() {
            break;
        }
    }
    assert_eq!(g.speed, 0);
    let mut g = restore(&g);
    let mut story = g.voyage.take().unwrap();
    assert!(story.field().unwrap().via.is_some());
    assert_eq!(g.agents[1].pos, g.map.landmark(2, "village").pos);
    let herbs = story.ledger.herb;
    assert!(story.field_answer(&mut g, 0, 1));
    assert!(!story.field_answer(&mut g, 0, 1));
    assert_eq!(story.ledger.herb, herbs + 4);
    assert!(story.recall(1).contains("调查 S01"));
    assert!(!story.recall(0).contains("调查 S01"));
    g.voyage = Some(story);
    until(&mut g);
    assert_eq!(v(&g).event, 3);
    let mut bad = g.clone();
    bad.voyage
        .as_mut()
        .unwrap()
        .journal
        .as_mut()
        .unwrap()
        .missions[0]
        .id = 33;
    assert!(storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err());
}
#[test]
fn full_voyage_two_responses_per_stop() {
    for choice in 0..2 {
        let mut g = new();
        g.voyage.as_mut().unwrap().journal = Some(Default::default());
        for e in 1..=24 {
            choose(&mut g, if e == 24 { 2 } else { choice });
            if let Some(m) = v(&g).field() {
                let id = m.id;
                let mut story = g.voyage.take().unwrap();
                assert!(story.field_send(&mut g, id, id % 3, choice == 1));
                g.voyage = Some(story);
                for _ in 0..1200 {
                    g.step();
                    if g.tick % 23 == 0 {
                        g = restore(&g)
                    }
                    if v(&g).field_wait() {
                        break;
                    }
                }
                let mut story = g.voyage.take().unwrap();
                assert!(story.field_answer(&mut g, id, choice));
                g.voyage = Some(story);
            }
            until(&mut g);
        }
        let v = restore(&g).voyage.unwrap();
        assert_eq!(v.journal.as_ref().unwrap().missions.len(), 6);
        assert_eq!(
            v.carry_over("next".into())
                .unwrap()
                .journal
                .unwrap()
                .missions
                .len(),
            0
        );
    }
}
fn v(g: &Game) -> &Voyage {
    g.voyage.as_ref().unwrap()
}
fn restore(g: &Game) -> Game {
    storage::decode(&serde_json::to_vec(g).unwrap())
        .unwrap_or_else(|_| panic!("rejected E{} at tick {}", v(g).event, g.tick))
}
fn until(g: &mut Game) {
    for _ in 0..600 {
        if v(g).waiting || v(g).event == 25 {
            return;
        }
        g.step();
        if g.tick % 31 == 0 {
            *g = restore(g);
        }
    }
    panic!("stuck at E{}", v(g).event)
}
fn choose(g: &mut Game, c: u8) {
    let mut story = g.voyage.take().unwrap();
    story.autopilot_challenge(g);
    let rev = story.revision;
    if !story.ledger.enough(&story.cost(story.event, c)) {
        story.borrow(c);
    }
    assert!(
        story.resolve(g, rev, c, format!("cmd-{rev}")),
        "E{} choice {}",
        story.event,
        c
    );
    g.voyage = Some(story);
    *g = restore(g);
}
fn storm(repair: bool) -> Game {
    let mut g = new();
    for c in [0, 0, u8::from(!repair), 0, 0, 1] {
        choose(&mut g, c);
        until(&mut g);
    }
    assert_eq!(v(&g).event, 7);
    assert_eq!(g.speed, 0);
    for a in &g.agents[1..] {
        assert_eq!(a.pos, g.map.landmark(1, "village").pos);
    }
    g
}
#[test]
fn st01_st07_locked_cargo_and_late_arrival() {
    for c in 0..=1 {
        let mut g = storm(true);
        choose(&mut g, c);
        let ledger = &v(&g).ledger;
        assert_eq!((ledger.wood, ledger.herb, ledger.ore), (0, 0, 2));
        let a = &mut g.agents[0];
        a.cancel();
        a.pos = g.map.landmark(1, "village").pos;
        a.dest = Some(0);
        a.bag.wood = 2;
        a.bag.herb = 5;
        for _ in 0..90 {
            g.step();
        }
        let f = v(&g).fleet.as_ref().unwrap();
        assert_eq!(f.on_time, Some([c == 0, c == 1]));
        assert_eq!(f.cargo.herb, 2 * c as u32);
        assert_eq!(f.cargo.wood, 2 * (1 - c as u32));
        until(&mut g);
        let f = v(&g).fleet.as_ref().unwrap();
        assert_eq!(f.delivered, [true, true]);
        assert_eq!(f.cargo.herb + f.cargo.wood + f.cargo.ore, 0);
        assert_eq!(f.on_time, Some([c == 0, c == 1]));
    }
}
#[test]
fn st02_st04_single_commit_and_durability() {
    let mut g = storm(false);
    let mut story = g.voyage.take().unwrap();
    let before = serde_json::to_string(&story).unwrap();
    assert!(!story.resolve(&mut g, 6, 3, "no".into()));
    assert_eq!(before, serde_json::to_string(&story).unwrap());
    let mut g = storm(true);
    choose(&mut g, 3);
    let mut story = g.voyage.take().unwrap();
    let before = serde_json::to_string(&story).unwrap();
    assert!(story.resolve(&mut g, 6, 3, "cmd-6".into()));
    assert!(!story.resolve(&mut g, 6, 0, "other".into()));
    assert!(!story.resolve(&mut g, u32::MAX, 3, "cmd-6".into()));
    assert_eq!(before, serde_json::to_string(&story).unwrap());
    g.voyage = Some(story);
    until(&mut g);
    assert_eq!(v(&g).boats, 0);
    assert_eq!(v(&g).fleet.as_ref().unwrap().on_time, Some([true, true]));
}
#[test]
fn st03_old_favor_and_fresh_yield() {
    for debtor in [0, 1, 2] {
        let mut g = storm(false);
        if debtor > 0 {
            g.voyage.as_mut().unwrap().people[debtor].favor[3 - debtor] = 1;
        }
        choose(&mut g, 2);
        let f = v(&g).fleet.as_ref().unwrap();
        assert_eq!(f.winner, usize::from(debtor == 1));
        assert_eq!(f.yielded, debtor == 0);
        assert_eq!(v(&g).people[1].favor[2], u8::from(debtor == 0));
        assert_eq!(v(&g).people[2].favor[1], 0);
    }
}
#[test]
fn st05_st06_resume_auto_and_deadline() {
    let mut g = storm(true);
    g.voyage.as_mut().unwrap().auto = true;
    g.speed = 8;
    let mut control = g.clone();
    for t in 1..=149 {
        g.step();
        control.step();
        if [19, 20, 89, 90, 91].contains(&t) {
            g = restore(&g);
            assert_eq!(
                serde_json::to_string(&g).unwrap(),
                serde_json::to_string(&control).unwrap()
            );
        }
    }
    let f = v(&g).fleet.as_ref().unwrap();
    assert_eq!(f.depart, v(&g).opened + 20);
    assert_eq!(f.on_time, Some([true, false]));
    assert_eq!(f.delivered, [true, true]);
    let mut g = storm(true);
    choose(&mut g, 3);
    let deadline = g.tick + 90;
    g.voyage.as_mut().unwrap().fleet.as_mut().unwrap().eta[1] = deadline;
    for _ in 0..90 {
        g.step();
    }
    assert_eq!(v(&g).fleet.as_ref().unwrap().on_time, Some([true, true]));
}
#[test]
fn st08_four_visits_and_epilogues() {
    for branch in 0..4 {
        let mut g = storm(true);
        choose(&mut g, branch);
        until(&mut g);
        choose(&mut g, 0);
        until(&mut g);
        assert_eq!(v(&g).ports[0].route, matches!(branch, 1 | 3));
        assert_eq!(v(&g).ports[1].clinic, branch != 1);
        assert_eq!(v(&g).boats, u8::from(branch != 3));
        assert_eq!(v(&g).people[1].favor[2], u8::from(branch == 2));
        for _ in 9..=23 {
            choose(&mut g, 0);
            until(&mut g);
        }
        assert_eq!(v(&g).people[1].favor[2], 0);
        assert!(v(&g).people[1].facts.contains(&7));
        assert!(!v(&g).people[0].facts.contains(&7));
        for c in 0..3 {
            let mut end = g.clone();
            choose(&mut end, c);
            assert_eq!(v(&end).ending, Some(c));
            end.speed = 8;
            for _ in 0..400 {
                end.step();
            }
            assert_eq!(v(&restore(&end)).history.len(), 24);
        }
    }
}
#[test]
fn six_private_letters_with_evidence_and_unique_rewards() {
    let mut g = storm(false);
    choose(&mut g, 2);
    until(&mut g);
    choose(&mut g, 1);
    until(&mut g);
    let mut v = g.voyage.take().unwrap();
    for (id, &(_, _, port, agent)) in crate::bonds::THREADS.iter().enumerate() {
        assert!(v.correspond(&mut g, id, 0));
        assert!(!v.correspond(&mut g, id, 1));
        let xp = v.people[agent].xp;
        v.on_delivery((agent + 1) % 3, port);
        assert!(!v.letters[id].fulfilled);
        v.on_delivery(agent, port);
        v.on_delivery(agent, port);
        assert!(v.letters[id].fulfilled);
        assert_eq!(v.people[agent].xp, xp + 3);
    }
    g.voyage = Some(v);
    assert!(restore(&g)
        .voyage
        .unwrap()
        .letters
        .iter()
        .all(|l| l.fulfilled));
}
#[test]
fn spectator_consumed_cargo_still_reaches_the_ending() {
    let mut g = new();
    let v = g.voyage.as_mut().unwrap();
    v.auto = true;
    g.speed = 8;
    assert!(v.commission(0, 1, 0, 0));
    for _ in 0..5000 {
        // The garden costs three timber, so both E03 alternatives need credit.
        g.step();
        if g.voyage.as_ref().unwrap().ending.is_some() {
            break;
        }
    }
    let state = g.voyage.unwrap();
    assert_eq!(state.history.len(), 24);
    assert_eq!(state.history[6].choice, 2);
    assert_eq!(state.history[6].cost.herb, 2);
}
#[test]
fn project_cancel_reload_maintenance() {
    let mut g = new();
    let mut v = g.voyage.take().unwrap();
    let start = v.ledger.clone();
    assert!(v.commission(0, 0, 0, 0));
    assert!(!v.commission(0, 0, 0, 0));
    assert!(v.commission(0, 0, 4, 1));
    assert_eq!(v.ledger, start);
    assert!(v.commission(0, 0, 0, 2));
    g.voyage = Some(v);
    choose(&mut g, 1);
    for _ in 0..44 {
        g.step();
    }
    g = restore(&g);
    assert!(g.voyage.as_ref().unwrap().works[0].active.is_some());
    g.step();
    assert_eq!(g.voyage.as_ref().unwrap().works[0].buildings[0], Some(45));
    assert!(!g.voyage.as_mut().unwrap().commission(45, 0, 4, 4));
    g.voyage.as_mut().unwrap().auto = true;
    for _ in 45..360 {
        g.step();
    }
    let v = g.voyage.unwrap();
    assert_eq!(v.works[0].output[0], 1);
    assert_eq!(v.ledger.herb, 1);
}
#[test]
fn hard_bans_take_priority_and_perks_change_costs() {
    let mut g = new();
    let a = &mut g.agents[0];
    a.persona.prompt = "hunt".into();
    assert!(a.set_ban(0, true, 0));
    assert!(a.bans_hunting());
    assert_ne!(a.mind.aim, "狩猎");
    assert!(a.set_ban(0, false, 0));
    assert_eq!(a.mind.aim, "狩猎");
    let v = g.voyage.as_mut().unwrap();
    assert!(!v.trade(0, 4, 0, 13));
    v.people[0].xp = 5;
    assert!(v.trade(0, 4, 0, 13));
    assert_eq!(v.ledger.gold, 2);
}
#[test]
fn full_auto_and_alternate_routes() {
    for difficulty in 0..=2 {
        let mut g = new();
        g.voyage.as_mut().unwrap().difficulty = difficulty;
        g.voyage.as_mut().unwrap().auto = true;
        g.speed = 8;
        for _ in 0..5000 {
            g.step();
            if g.tick % 100 == 0 {
                g = restore(&g);
            }
            if v(&g).ending.is_some() {
                break;
            }
        }
        assert_eq!(v(&g).history.len(), 24);
    }
    let mut g = new();
    for _ in 1..24 {
        choose(&mut g, 1);
        until(&mut g);
    }
    choose(&mut g, 2);
    assert_eq!(v(&g).ending, Some(2));
}
#[test]
fn tactics_restore_and_refuse_duplicate_or_illegal_commands() {
    let mut g = new();
    for _ in 1..17 {
        choose(&mut g, 0);
        until(&mut g);
    }
    g.schema = storage::LATEST;
    let mut story = g.voyage.take().unwrap();
    assert!(story.maneuver(&mut g, 0, 11));
    assert!(!story.maneuver(&mut g, 0, 11));
    assert!(!story.maneuver(&mut g, 0, 3));
    assert!(!story.respond(&mut g, 0, 3));
    assert!(story.maneuver(&mut g, 0, 5));
    assert!(!story.maneuver(&mut g, 0, 0));
    assert!(!story.maneuver(&mut g, 1, 9));
    let before = story.tactics_info(&g).unwrap();
    g.voyage = Some(story);
    let mut loaded = restore(&g);
    assert_eq!(v(&loaded).tactics_info(&loaded), Some(before));
    let mut broken = g.clone();
    broken.voyage.as_mut().unwrap().encounters[0].tactics = Some(vec![9, 9]);
    assert!(storage::decode(&serde_json::to_vec(&broken).unwrap()).is_err());
    let mut story = loaded.voyage.take().unwrap();
    assert!(story.maneuver(&mut loaded, 1, 10));
    assert!(!story.maneuver(&mut loaded, 2, 10));
    assert!(!story.allowed(1, &loaded));
    loaded.voyage = Some(story);
    let mut loaded = restore(&loaded);
    choose(&mut loaded, 0);
    until(&mut loaded);
    assert_eq!(v(&loaded).event, 18);
}
#[test]
fn retreat_recovery_and_successor() {
    let mut g = new();
    for _ in 1..17 {
        choose(&mut g, 0);
        until(&mut g);
    }
    let mut episode = g.voyage.take().unwrap();
    assert!(episode.challenging());
    assert!(!episode.resolve(&mut g, 16, 1, "early".into()));
    assert!(episode.respond(&mut g, 0, 3));
    assert!(!episode.respond(&mut g, 0, 3));
    assert!(!episode.allowed(1, &g));
    g.voyage = Some(episode);
    for _ in 17..23 {
        choose(&mut g, 0);
        until(&mut g);
    }
    let mut episode = g.voyage.take().unwrap();
    assert!(episode.challenging());
    for round in 0..4 {
        let miss = (episode.encounters.last().unwrap().pattern[round] + 1) % 3;
        if !episode.challenging() {
            break;
        }
        assert!(episode.respond(&mut g, round, miss));
    }
    assert!(episode.encounters.last().unwrap().retreat);
    g.voyage = Some(episode);
    choose(&mut g, 0);
    until(&mut g);
    assert!(v(&g).debt >= 5);
    choose(&mut g, 2);
    let next = v(&g).carry_over("fresh".into()).unwrap();
    assert_eq!(next.legacy.as_ref().unwrap().season, 2);
    assert_eq!(next.ledger.herb, 4);
    assert!(next.carry_over("retry".into()).is_none());
    assert!(next.people.iter().all(|p| p.facts.is_empty()));
}
