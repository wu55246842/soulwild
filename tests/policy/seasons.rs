//! Active five-port construction and three successive inheritances using production rules.
use crate::{
    calling::Calling,
    sim::{Game, Mind},
    storage,
    voyage::Voyage,
    works::Works,
    world::hash,
};
use serde_json::{json, Value};

fn reload(g: &mut Game) {
    let bytes = serde_json::to_vec(g).unwrap();
    *g = storage::decode(&bytes).unwrap();
    assert_eq!(bytes, serde_json::to_vec(g).unwrap());
}
fn purchase(v: &mut Voyage, item: usize) -> Option<u32> {
    let (price, port) = v
        .ports
        .iter()
        .enumerate()
        .filter(|(_, p)| p.stock[item] > 0)
        .map(|(i, p)| (p.prices()[item] + u32::from(!p.route) * 3, i))
        .min()?;
    if price > v.ledger.gold {
        return None;
    }
    let money = v.ledger.gold;
    let cash = v.ports[port].cash;
    let count = v.ports[port].stock[item];
    assert!(v.trade(port, item, 0, price));
    assert_eq!(v.ledger.gold + price, money);
    assert_eq!(v.ports[port].cash, cash + price);
    assert_eq!(v.ports[port].stock[item] + 1, count);
    Some(price)
}
fn season(g: &mut Game, first: usize, n: u32) -> Value {
    while g.voyage.as_ref().unwrap().ending.is_none() {
        g.step();
        assert!(g.tick < 8000);
    }
    let end = g.tick;
    let start = g.voyage.as_ref().unwrap().ledger.clone();
    let before = g.voyage.as_ref().unwrap().supplies;
    let mut count = 0;
    let mut orders = 0;
    let mut spent = 0;
    let mut construction = 0;
    let catalog = Works::catalog();
    g.speed = 1;
    let mut delivered = [0; 20];
    while count < 20 {
        let k = count / 5;
        let port = count % 5;
        let v = g.voyage.as_mut().unwrap();
        let cost = &catalog[k]["cost"];
        if v.works[port].active.is_none() {
            for (i, key) in [(1, "wood"), (2, "herb"), (3, "ore")] {
                let have = match i {
                    1 => v.ledger.wood,
                    2 => v.ledger.herb,
                    _ => v.ledger.ore,
                };
                for _ in have..cost[key].as_u64().unwrap() as u32 {
                    let Some(price) = purchase(v, i) else { break };
                    orders += 1;
                    spent += price;
                }
            }
            let rev = v.works[port].revision;
            let old = v.ledger.clone();
            if v.commission(g.tick, port, k, rev) {
                let project = v.works[port].active.as_ref().unwrap();
                assert_eq!(json!(project.cost), *cost);
                assert_eq!(v.ledger.gold + project.cost.gold, old.gold);
                assert_eq!(v.ledger.wood + project.cost.wood, old.wood);
                assert_eq!(v.ledger.ore + project.cost.ore, old.ore);
                assert_eq!(v.ledger.herb + project.cost.herb, old.herb);
                construction += project.cost.gold;
                delivered[count] = project.ready;
                count += 1;
            } else {
                assert_eq!(v.ledger, old);
            }
        }
        g.step();
        assert!(g.tick - end < 90000, "stalled at project {count}");
    }
    while g.tick < delivered[19] {
        g.step();
    }
    reload(g);
    let tick = g.tick;
    let v = g.voyage.as_mut().unwrap();
    assert_eq!(v.supplies, before + orders);
    assert_eq!(construction, 105);
    for (i, t) in delivered.iter().enumerate() {
        assert_eq!(v.works[i % 5].buildings[i / 5], Some(*t));
    }
    let choice = if first == 5 {
        5
    } else {
        (first + n as usize - 1) % 5
    };
    if choice < 5 {
        assert!(v.subscribe(tick, tick / 360, 0, choice));
    }
    let mut empty = [0; 5];
    let mut max_empty = [0; 5];
    let mut balances = vec![];
    let mut actions = [0; 3];
    for step in 1..=43200 {
        g.step();
        let v = g.voyage.as_ref().unwrap();
        for (i, p) in v.ports.iter().enumerate() {
            empty[i] = if p.stock[0] == 0 { empty[i] + 1 } else { 0 };
            max_empty[i] = max_empty[i].max(empty[i]);
        }
        for (i, a) in g.agents.iter().enumerate() {
            assert!(a.hp > 0);
            actions[i] += u32::from(a.last_action.is_some());
        }
        if step % 10800 == 0 {
            balances.push([v.ledger.gold, v.ledger.food, v.ledger.herb]);
            reload(g);
        }
    }
    let v = g.voyage.as_ref().unwrap();
    let dues = v.guild.as_ref().unwrap();
    assert_eq!(dues.days, if choice == 5 { 0 } else { 120 });
    for w in &v.works {
        assert_eq!(w.upkeep, w.output.iter().sum::<u32>());
    }
    let fresh = v.carry_over(format!("season-{}", n + 1)).unwrap();
    let legacy = fresh.legacy.as_ref().unwrap();
    assert_eq!(legacy.season, n + 1);
    assert_eq!(legacy.patron, (choice < 5).then_some(choice));
    assert_eq!(legacy.witness, v.heir.unwrap());
    assert_eq!(legacy.ending, v.ending.unwrap());
    assert!(v.people[legacy.witness].facts.contains(&legacy.memory));
    let mut alternate = v.clone();
    alternate.guild.as_mut().unwrap().first = None;
    let base = alternate.carry_over("baseline".into()).unwrap();
    let gift = [
        fresh.ledger.food - base.ledger.food,
        fresh.ledger.herb - base.ledger.herb,
        fresh.ledger.ore - base.ledger.ore,
        fresh.ledger.wood - base.ledger.wood,
        u32::from(fresh.charts - base.charts),
    ];
    for (i, p) in fresh.ports.iter().enumerate() {
        assert_eq!(
            p.trust - base.ports[i].trust,
            if choice == i { 5 } else { 0 }
        );
    }
    let promises = v.pledges.as_ref().unwrap();
    let clean = fresh.pledges.as_ref().unwrap();
    assert_eq!(clean.delegate, promises.delegate);
    assert!(clean
        .entries
        .iter()
        .all(|p| p.signed.is_none() && p.arrived.is_none()));
    let row = json!({"season":n,"seed":g.map.seed,"difficulty":v.difficulty,"endingTick":end,"completed":tick,
        "delegate":promises.delegate,"promises":promises.entries.iter().map(|p|p.status()).collect::<Vec<_>>(),
        "elapsed":g.tick,"orders":orders,"spent":spent,"projects":count,"cost":construction,"actions":actions,
        "start":start,"balances":balances,"maxEmpty":max_empty,"choice":choice,"gift":gift,"legacy":legacy,
        "income":dues.total,"fees":v.works.iter().map(|w|w.upkeep).collect::<Vec<_>>(),
        "outputs":v.works.iter().map(|w|w.output).collect::<Vec<_>>()});
    let mut next = Game::new(hash(g.map.seed ^ legacy.season));
    for (a, old) in next.agents.iter_mut().zip(&g.agents) {
        a.persona = old.persona.clone();
        a.mind = Mind::fallback(&a.persona);
    }
    next.schema = storage::LATEST;
    next.voyage = Some(fresh);
    next.speed = 1;
    *g = next;
    reload(g);
    row
}
pub fn main() {
    let mut rows = vec![];
    for (seed, d) in [(741, 1), (49283, 2), (0, 0), (u32::MAX, 2)] {
        let mut g = Game::new(seed);
        let mut v = Voyage::new("season-1".into(), true, d);
        v.harbors = Some(Default::default());
        v.guild = Some(Default::default());
        v.pledges = Some(crate::pledges::Pledges {
            delegate: seed % 2 == 1,
            ..Default::default()
        });
        v.alerts = Some(vec![]);
        v.callings = Some([0, 1, 2].map(Calling::new));
        v.journal = Some(Default::default());
        v.rescues = Some(vec![]);
        g.voyage = Some(v);
        g.schema = storage::LATEST;
        for first in 0..6 {
            let mut game = g.clone();
            let runs: Vec<_> = (1..=3).map(|n| season(&mut game, first, n)).collect();
            rows.push(json!({"first":first,"seed":seed,"runs":runs}));
        }
    }
    println!("{}", json!(rows));
}
