//! Exhaustively rotate all three travelers. Store independent order evidence.
use crate::{
    calling::Calling,
    pledges::Pledges,
    sim::{Game, Mind, Persona},
    storage,
    voyage::Voyage,
};
use serde_json::{json, Value};
pub fn study() -> Value {
    let experiment = std::env::args().any(|s| s == "--restock");
    let mut purchases = vec![];
    let mut cases = vec![];
    let mut shortages = vec![];
    for seed in [741, 49283] {
        for difficulty in 0..3 {
            for n in 0..216 {
                let roles = [n % 6, n / 6 % 6, n / 36];
                let mut g = Game::new(seed);
                let mut v = Voyage::new("teams".into(), true, difficulty);
                for (i, &role) in roles.iter().enumerate() {
                    let (s, p) = [
                        ("curious explorer", "explore"),
                        ("kind healer, never hunt", "help villagers"),
                        ("cautious engineer", "build beacons"),
                        ("smart trader", "trade"),
                        ("brave ranger", "hunt then help"),
                        ("cautious fisher, never hunt", "fish"),
                    ][role];
                    let a = &mut g.agents[i];
                    a.persona = Persona {
                        name: format!("QA{i}"),
                        soul: s.into(),
                        prompt: p.into(),
                    };
                    a.mind = Mind::fallback(&a.persona);
                }
                v.callings = Some(roles.map(Calling::new));
                v.harbors = Some(Default::default());
                v.alerts = Some(vec![]);
                v.rescues = Some(vec![]);
                v.journal = Some(Default::default());
                v.guild = Some(Default::default());
                v.pledges = Some(Pledges {
                    delegate: true,
                    ..Default::default()
                });
                g.voyage = Some(v);
                g.schema = storage::LATEST;
                let mut last = 0;
                let mut supply = [0u32; 4];
                let mut bought = false;
                while g.voyage.as_ref().unwrap().ending.is_none() && g.tick < 8000 {
                    g.step();
                    if experiment && !bought && g.tick % 10 == 0 {
                        if let Some(r) = restock(&mut g) {
                            bought = true;
                            purchases.push(json!([seed, difficulty, roles, r]));
                        }
                    }
                    let v = g.voyage.as_ref().unwrap();
                    let version = v.promise_version().unwrap();
                    let p = &v.pledges.as_ref().unwrap().entries[2];
                    if p.signed == Some(0) && p.arrived.is_none() && p.missed.is_none() {
                        supply[0] += 1;
                        supply[1] = supply[1].max(v.ledger.herb);
                        supply[2] = supply[2].max(v.ledger.gold);
                        if g.tick % 10 == 0 && !v.busy(1) && v.offers(&g)[1]["available"] == true {
                            supply[3] += 1;
                        }
                    }
                    if version != last {
                        assert!(
                            v.valid(&g),
                            "invalid {seed} {roles:?} {difficulty} {}",
                            g.tick
                        );
                        last = version;
                    }
                }
                let v = g.voyage.as_ref().unwrap();
                assert!(
                    v.ending.is_some(),
                    "stuck {seed} {roles:?} {difficulty} {} {:?}",
                    v.event,
                    v.ledger
                );
                let restored = storage::decode(&serde_json::to_vec(&g).unwrap()).unwrap();
                let v = restored.voyage.unwrap();
                let book = v.pledges.unwrap();
                if book.entries[2].missed.is_some() {
                    shortages.push(json!([seed, difficulty, roles, supply]));
                }
                let stamps: Vec<_> = v.history.iter().map(|r| r.tick).collect();
                let letters: Vec<_> = book
                    .entries
                    .iter()
                    .zip(v.letters)
                    .map(|(p, l)| {
                        json!([
                            p.signed,
                            p.event,
                            l.tick,
                            p.notice,
                            p.missed,
                            p.arrived,
                            p.benefit,
                            p.order,
                            p.via_agent,
                            l.fulfilled
                        ])
                    })
                    .collect();
                let trips: Vec<_> = v
                    .contracts
                    .past
                    .iter()
                    .map(|d| {
                        json!([
                            d.serial,
                            d.agent,
                            d.island,
                            d.origin,
                            d.delivered,
                            d.deposit,
                            d.canceled
                        ])
                    })
                    .collect();
                cases.push(json!([
                    seed,
                    difficulty,
                    roles,
                    v.ending,
                    stamps,
                    letters,
                    trips,
                    book.version
                ]));
            }
        }
    }
    json!({"paidCalls":0,"rows":cases,"clinic":shortages,"purchases":purchases})
}

// Counterfactual only. One purchase for the urgent clinic via the ordinary
// market. Accept the purchase only if the same transaction can also dispatch.
fn restock(g: &mut Game) -> Option<Value> {
    let v = g.voyage.as_ref()?;
    if v.event <= 10
        || v.event >= 17
        || v.waiting
        || v.busy(1)
        || v.watch().is_some()
        || v.field().is_some()
        || v.distress().is_some()
        || v.ledger.herb >= 2
        || v.pledges.as_ref()?.entries[2].status() != "notice"
        || v.offers(g)[1]["available"] != true
    {
        return None;
    }
    let need = 2 - v.ledger.herb;
    let (cost, k) = v
        .ports
        .iter()
        .enumerate()
        .filter(|(k, p)| *k != 1 && p.stock[2] >= need + 4)
        .map(|(k, p)| (p.prices()[2] + 3 * u32::from(!p.route), k))
        .min()?;
    if need * cost > 12 || v.ledger.gold < 25 + v.debt + need * cost {
        return None;
    }
    let mut copy = g.clone();
    let mut v = copy.voyage.take()?;
    let gold = v.ledger.gold;
    let owed = v.debt;
    let stock = v.ports[k].stock[2];
    let cash = v.ports[k].cash;
    for _ in 0..need {
        if !v.trade(k, 2, 1, cost) {
            return None;
        }
    }
    if !v.dispatch(&mut copy, v.contracts.serial, 1, 1) {
        return None;
    }
    assert_eq!(v.ledger.gold + cost * need, gold);
    assert_eq!(v.ports[k].stock[2] + need, stock);
    assert_eq!(v.ports[k].cash, cash + cost * need);
    let result = json!([g.tick, k, cost, need, gold, owed, stock, v.contracts.serial]);
    copy.voyage = Some(v);
    *g = copy;
    Some(result)
}
