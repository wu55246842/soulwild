//! Free-play stock accounting. The game runs unmodified, with no simulated clock shortcuts.
use crate::{sim::Game, storage, voyage::Voyage};
use serde_json::{json, Value};

// Total cash across all owners, plus the five physical goods in order.
// Spent items remain in the totals to expose unaccounted destruction.
fn balances(g: &Game) -> [i64; 6] {
    let v = g.voyage.as_ref().unwrap();
    let b = &v.ledger;
    let mut n = [b.food, b.wood, b.herb, b.ore, 0, b.gold].map(i64::from);
    n[0] += v
        .harbors
        .as_ref()
        .unwrap()
        .sailings
        .iter()
        .map(|s| i64::from(s.qty))
        .sum::<i64>();
    for a in &g.agents {
        let b = &a.bag;
        for (i, q) in [b.food, b.wood, b.herb, b.ore, b.relic, b.gold]
            .iter()
            .enumerate()
        {
            n[i] += i64::from(*q)
        }
    }
    for p in &v.ports {
        for i in 0..5 {
            n[i] += i64::from(p.stock[i]) + p.spent[i] as i64
        }
        n[5] += i64::from(p.cash)
    }
    n
}
fn episode(seed: u32, difficulty: u8, shortage: bool) -> Value {
    let mut g = Game::new(seed);
    let mut v = Voyage::new("stock-audit".into(), true, difficulty);
    v.harbors = Some(Default::default());
    v.alerts = Some(vec![]);
    v.guild = Some(Default::default());
    v.pledges = Some(Default::default());
    v.callings = Some([0, 1, 2].map(crate::calling::Calling::new));
    v.journal = Some(Default::default());
    v.rescues = Some(vec![]);
    g.voyage = Some(v);
    while g.voyage.as_ref().unwrap().event != 25 {
        assert!(g.tick < 6000);
        g.step()
    }
    let v = g.voyage.as_mut().unwrap();
    assert!(v.contracts.current.is_none());
    let begin = g.tick;
    assert!(v.subscribe(begin, begin / 360, 0, 1));
    if shortage {
        let fleet = v.harbors.as_mut().unwrap();
        for s in fleet.sailings.drain(..) {
            fleet.shipped -= u64::from(s.qty);
        }
        for p in &mut v.ports {
            p.stock = [0; 5];
            p.cash = 0;
            p.clinic = true;
            p.patients = 7;
        }
        for a in &mut g.agents {
            a.bag.food = 0;
            a.energy = 0;
            a.hp = 28;
            a.cancel()
        }
        v.ledger.food = 0;
        v.ledger.herb = 0;
    }
    g.speed = 1;
    let mut recovered = [None; 3];
    let mut food_at = None;
    let mut medicine_at = None;
    let mut eaten = 0;
    let mut lost_debits = vec![];
    let mut traded = 0;
    let mut harvests = 0;
    let mut last = [begin; 3];
    let mut gap = 0;
    let mut rows = vec![];
    let mut intake = [0i64; 6];
    let start = balances(&g);
    for elapsed in 1..=10000 {
        let v = g.voyage.as_ref().unwrap();
        let mut expected = balances(&g);
        let catch_before = v.harbors.as_ref().unwrap().catch;
        let pre: [_; 3] = std::array::from_fn(|i| {
            let a = &g.agents[i];
            (
                a.decisions,
                a.bag.food,
                a.energy,
                a.tired,
                a.mind.nature == "谨慎",
                a.bag.wood,
                a.bag.ore,
                v.people[i].lamp,
            )
        });
        let cash: [_; 5] = std::array::from_fn(|k| v.ports[k].cash);
        let total_before = expected;
        g.step();
        let v = g.voyage.as_ref().unwrap();
        let mut cash_change = [0i64; 5];
        for (i, a) in g.agents.iter().enumerate() {
            let (old, food, energy, tired, safe, wood, ore, lamp) = pre[i];
            if tired == 0 && food > 0 && energy < if safe { 38 } else { 25 } {
                expected[0] -= 1;
                eaten += 1
            }
            if recovered[i].is_none() && a.hp >= 70 && a.energy > 0 {
                recovered[i] = Some(elapsed)
            }
            gap = gap.max(g.tick - last[i]);
            if old == a.decisions {
                continue;
            }
            last[i] = g.tick;
            let s = g.map.sites.iter().find(|s| s.pos == a.pos).unwrap();
            let k = usize::from(s.island - 1);
            match s.kind.as_str() {
                "food" => expected[0] += 4,
                "fish" => expected[0] += 3,
                "wood" => expected[1] += 2,
                "herb" => expected[2] += 2,
                "ore" => expected[3] += 2,
                "ruin" => {
                    expected[4] += 1;
                    if lamp > 0 {
                        expected[5] += 6
                    }
                }
                "tower" if wood >= 2 && ore >= 1 => {
                    expected[1] -= 2;
                    expected[3] -= 1;
                    expected[5] += 20
                }
                "tower" | "wolf" => (),
                "village" => traded += 1,
                _ => panic!("unknown kind"),
            }
            if matches!(
                s.kind.as_str(),
                "food" | "fish" | "wood" | "herb" | "ore" | "ruin"
            ) {
                harvests += 1
            }
            cash_change[k] = 1;
        }
        if g.tick % 360 == 0 {
            let landed = v.harbors.as_ref().unwrap().catch - catch_before;
            assert!(matches!(landed, 6 | 10));
            expected[0] += landed as i64;
            for k in 0..5 {
                expected[k] += 9;
                if cash_change[k] == 0 {
                    expected[5] += i64::from(v.ports[k].cash) - i64::from(cash[k])
                } else {
                    // NPC payouts precede daily replenishment. The first 10k-step
                    // test cases start below the cap, then may saturate.
                    let now = v.ports[k].cash;
                    if now < 360 {
                        expected[5] += 18
                    } else {
                        let prev = cash[k];
                        assert!(prev >= 342);
                        if prev < 360 {
                            expected[5] += i64::from(360 - prev)
                        }
                    }
                }
            }
            if v.garden {
                expected[2] += 4
            }
            if v.warehouse {
                expected[0] += 2
            }
        }
        if g.tick % 360 == 0 {
            let r = v.guild.as_ref().unwrap().recent.last().unwrap();
            assert_eq!(r.tick, g.tick);
            assert_eq!(r.port, 1);
            let paid = r.amount;
            let assets = [
                v.ledger.gold,
                v.ledger.food,
                v.ledger.herb,
                g.agents[0].bag.gold,
                g.agents[1].bag.gold,
                g.agents[2].bag.gold,
            ];
            for j in 0..6 {
                let excess = (assets[j] + paid[j]).saturating_sub([90, 24, 12, 48, 48, 48][j]);
                assert_eq!(paid[j], excess.div_ceil([4, 3, 3, 4, 4, 4][j]));
                expected[[5, 0, 2, 5, 5, 5][j]] -= i64::from(paid[j]);
            }
        }
        let actual = balances(&g);
        for (i, a) in g.agents.iter().enumerate() {
            let (old, food, energy, tired, safe, ..) = pre[i];
            if old != a.decisions
                && tired == 0
                && food > 0
                && energy < if safe { 38 } else { 25 }
                && g.map
                    .sites
                    .iter()
                    .any(|s| s.pos == a.pos && s.kind == "village")
            {
                if actual[0] > expected[0] {
                    lost_debits.push((g.tick, i, food, a.bag.food));
                    expected[0] += 1;
                }
            }
        }
        for i in 0..6 {
            assert_eq!(
                actual[i], expected[i],
                "seed {seed}, shortage {shortage}, step {}, asset {i}",
                g.tick
            );
            intake[i] += expected[i] - total_before[i];
        }
        if food_at.is_none() && v.ports.iter().any(|p| p.stock[0] > 0) {
            food_at = Some(elapsed)
        }
        if medicine_at.is_none() && v.ports.iter().any(|p| p.stock[2] > 0) {
            medicine_at = Some(elapsed)
        }
        if elapsed % 500 == 0 {
            rows.push(json!([elapsed, actual]));
            g = storage::decode(&serde_json::to_vec(&g).unwrap()).unwrap();
        }
    }
    let end = balances(&g);
    assert!(
        lost_debits.is_empty(),
        "Village meal charged from stale inventory"
    );
    for i in 0..6 {
        assert_eq!(start[i] + intake[i], end[i])
    }
    assert!(recovered.iter().all(Option::is_some) && food_at.is_some() && medicine_at.is_some());
    json!({"seed":seed,"difficulty":difficulty,"shortage":shortage,"start":start,"net":intake,"end":end,"stockSnapshots":rows,
        "maxActionGap":gap,"lostDebits":lost_debits,"ate":eaten,"villageActions":traded,"harvests":harvests,
        "recoveredAt":recovered,"portFoodAt":food_at,"portHerbAt":medicine_at,"guild":g.voyage.unwrap().guild})
}
pub fn audit() -> Vec<Value> {
    let mut rows = vec![];
    for seed in [0, 741, 49283, u32::MAX] {
        for difficulty in 0..3 {
            for shortage in [false, true] {
                rows.push(episode(seed, difficulty, shortage))
            }
        }
    }
    rows
}
