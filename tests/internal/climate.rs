use super::*;
use crate::{
    sim::{Game, Persona},
    storage,
    voyage::Voyage,
};

#[test]
fn forecast_crosses_day_season_and_year_boundaries() {
    for seed in [0, 741, u32::MAX] {
        for t in [0, 89, 359, 719, 720, 1439, 2159, 2879, 2880, 5760] {
            let c = almanac(seed, t, false);
            assert_eq!(c["index"], (t / SPAN) % 4);
            assert_eq!(c["change"], (t / SPAN + 1) * SPAN);
            assert_eq!(c["day"], 1 + t / DAY % 2);
            assert_eq!(c["year"], 1 + t / (SPAN * 4));
            for (j, w) in c["outlook"].as_array().unwrap().iter().enumerate() {
                let at_tick = (t / 90 + j as u64 + 1) * 90;
                assert_eq!(w["tick"], at_tick);
                assert_eq!(w["index"], at(at_tick).index);
                assert_eq!(w["storm"], storm(seed, at_tick));
                assert_eq!(storm(seed, at_tick + 89), storm(seed, at_tick));
            }
        }
        for t in 0..SPAN {
            assert_eq!(storm(seed, t), hash(seed ^ (t / 90) as u32) % 5 == 0);
        }
    }
    assert_eq!(at(4 * SPAN), at(0));
}

#[test]
fn actual_yields_and_receipts_use_the_arrival_season() {
    for (index, amounts) in [[4, 3, 2], [3, 4, 2], [6, 3, 3], [2, 2, 1]]
        .iter()
        .enumerate()
    {
        for (j, kind) in ["food", "fish", "herb"].iter().enumerate() {
            let mut g = Game::new(741);
            g.tick = (4 + index as u64) * SPAN - 1;
            g.voyage = Some(Voyage::new("catch".into(), true, 1));
            let id = g.map.sites.iter().position(|s| s.kind == *kind).unwrap();
            g.agents[0].pos = g.map.sites[id].pos;
            g.agents[0].dest = Some(id);
            g.step();
            let a = &g.agents[0];
            let r = &a.activities[0];
            assert_eq!(r.kind, *kind);
            assert_eq!(r.change[if j == 2 { 4 } else { 1 }], amounts[j]);
            assert!(a.log[0].text.contains(&format!(" {} ", amounts[j])));
        }
    }
}

#[test]
fn reedwind_daily_supply_is_balanced_over_a_year() {
    let mut total = 0;
    for (day, amount) in [5, 5, 7, 3].into_iter().enumerate() {
        let mut g = Game::new(741);
        let mut v = Voyage::new("daily".into(), true, 1);
        g.tick = SPAN * (day as u64 + 4);
        let before = v.ports[0].stock[0];
        v.advance(&mut g);
        let p = &v.ports[0];
        assert_eq!(p.spent[0], 2);
        assert_eq!(p.stock[0] + 2, before + amount);
        total += amount;
    }
    assert_eq!(total * 2, 40);
}

#[test]
fn seasonal_traders_obey_limits_and_keep_explicit_jobs() {
    let mut g = Game::new(741);
    for (t, soul, prompt, kind) in [
        (0, "谨慎", "赚钱", "fish"),
        (720, "精明", "赚钱", "fish"),
        (720, "精明，绝不钓鱼", "赚钱", "ore"),
        (1440, "Cautious", "Trade", "food"),
        (1440, "Cautious, no picking berries", "Trade", "fish"),
        (1440, "谨慎，绝不采果", "赚钱", "fish"),
        (2160, "谨慎", "赚钱", "ore"),
        (2160, "Cautious, no mining", "Trade", "fish"),
        (2160, "谨慎", "钓鱼", "fish"),
    ] {
        g.tick = t;
        let persona = Persona {
            name: "Lan".into(),
            soul: soul.into(),
            prompt: prompt.into(),
        };
        let v = g.agents[0].wish_preview(persona, &g);
        assert_eq!(v["first"]["kind"], kind, "{t} {soul}");
    }
}

#[test]
fn boundary_save_and_replay_do_not_grant_a_second_harvest() {
    let mut g = Game::new(741);
    for _ in 0..4 {
        for _ in 0..SPAN - 1 {
            g.step()
        }
        let bytes = serde_json::to_vec(&g).unwrap();
        assert!(!String::from_utf8_lossy(&bytes).contains("climate"));
        let mut copy = storage::decode(&bytes).unwrap();
        g.step();
        copy.step();
        assert_eq!(g.storm(), copy.storm());
        assert_eq!(
            serde_json::to_value(&g).unwrap(),
            serde_json::to_value(&copy).unwrap()
        );
    }
}
