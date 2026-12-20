//! Rebuild six shared balances every tick from receipts, prices and public outcomes.
//! No changes to the world modules. Guided cases inject legal player choices.
use crate::{
    calling::Calling,
    pledges::Pledges,
    sim::{Game, Mind, Persona},
    storage,
    voyage::{Cargo, Voyage},
};
use serde_json::{json, Value};
type Row = [i64; 6]; // food, wood, herb, ore, gold, debt
fn items(b: &Cargo) -> Row {
    [b.food, b.wood, b.herb, b.ore, b.gold, 0].map(i64::from)
}
fn actual(v: &Voyage) -> Row {
    let mut n = items(&v.ledger);
    n[5] = v.debt.into();
    n
}
fn shipment(k: usize) -> Row {
    [
        [2, 0, 0, 0, 0, 0],
        [0, 0, 2, 0, 0, 0],
        [0, 1, 0, 0, 0, 0],
        [0, 0, 0, 1, 0, 0],
        [0, 0, 1, 0, 0, 0],
    ][k]
}
struct Journal {
    balance: Row,
    rows: Vec<Value>,
    tick: u64,
    market_wages: [u32; 3],
}
fn market(g: &Game, old: &Voyage, goods: [[u32; 5]; 3]) -> [u32; 3] {
    let mut stock = old.ports.clone();
    let mut wages = [0; 3];
    for off in 0..3 {
        let i = (off + g.tick as usize) % 3;
        let a = &g.agents[i];
        let Some(action) = a.last_action else {
            continue;
        };
        let site = &g.map.sites[action];
        let p = &mut stock[site.island as usize - 1];
        match site.kind.as_str() {
            "fish" if p.stock[0] < 20 => p.cash = p.cash.saturating_sub(1),
            "wolf" => {
                p.cash = p
                    .cash
                    .saturating_sub(4 + p.patients.min(3) + if p.route { 0 } else { 2 })
            }
            "village" => {
                let mut sale = goods[i];
                sale[0] = sale[0].saturating_sub(2);
                let gift = if a.mind.aim == "助人"
                    || a.mind.nature == "仁慈" && a.mind.aim != "赚钱"
                {
                    sale[2]
                } else {
                    0
                };
                sale[2] -= gift;
                let opening = p.cash;
                for (j, n) in sale.iter().enumerate() {
                    let unit = (p.quote[j] * 4 / 5).max(1);
                    let count = (*n)
                        .min(p.cash / unit)
                        .min(80u32.saturating_sub(p.stock[j]));
                    p.stock[j] += count;
                    p.cash -= unit * count;
                }
                p.stock[0] = p.stock[0].saturating_sub(2u32.saturating_sub(goods[i][0]));
                p.stock[2] += gift;
                if gift > 0 {
                    p.patients = p.patients.saturating_sub(1);
                }
                p.cash = p.cash.saturating_sub(gift * 2);
                wages[i] = opening - p.cash;
            }
            _ => {}
        }
    }
    wages
}
pub fn main() {
    let mut cases = vec![];
    let rolesets = [
        [0, 1, 2],
        [3, 3, 3],
        [5, 4, 0],
        [1, 1, 1],
        [2, 0, 1],
        [4, 5, 3],
    ];
    for seed in [741, 49283, 0, u32::MAX] {
        for difficulty in 0..3 {
            for (roles, plan) in rolesets.into_iter().map(|r| (r, 0)).chain([
                ([0, 0, 0], 1),
                ([0, 1, 2], 2),
                ([0, 1, 2], 3),
                ([0, 1, 2], 4),
            ]) {
                let mut g = Game::new(seed);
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
                let mut v = Voyage::new("ledger".into(), true, difficulty);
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
                let mut j = Journal {
                    balance: [8, 6, 2, 2, 15, 0],
                    rows: vec![],
                    tick: 0,
                    market_wages: [0; 3],
                };
                assert_eq!(actual(&v), j.balance);
                g.voyage = Some(v);
                g.schema = storage::LATEST;
                let mut events = vec![];
                while g.voyage.as_ref().unwrap().event != 25 {
                    assert!(g.tick < 8000);
                    let old = g.voyage.clone().unwrap();
                    let cash = std::array::from_fn(|i| g.agents[i].bag.gold);
                    let goods = std::array::from_fn(|i| {
                        let a = &g.agents[i];
                        let b = &a.bag;
                        let eaten =
                            u32::from(a.energy < if a.mind.nature == "谨慎" { 38 } else { 25 });
                        [b.food.saturating_sub(eaten), b.wood, b.herb, b.ore, b.relic]
                    });
                    g.step();
                    j.tick += 1;
                    assert_eq!(j.tick, g.tick);
                    j.market_wages = market(&g, &old, goods);
                    j.advance(&g, &old, cash);
                    // While waiting for the next decision, answer one tick before autopilot.
                    // Keep field assignments, trades and rescue rules identical to normal.
                    if plan >= 2 && old.waiting && j.tick == old.opened + 19 {
                        let mut v = g.voyage.take().unwrap();
                        let previous = v.clone();
                        let c = match v.event {
                            3 => 0,
                            5 | 12 | 15 | 21 | 22 => 1,
                            7 => [0, 1, 3][plan - 2],
                            10 => 1,
                            11 | 18 => 0,
                            _ => v.recommendation(&g),
                        };
                        if matches!(v.event, 3 | 5 | 7 | 10 | 11 | 12 | 15 | 18 | 21 | 22) {
                            if !v.allowed(c, &g) {
                                assert!(v.borrow(c));
                            }
                            let event = v.event;
                            let rev = v.revision;
                            let key = format!("test-{event}");
                            assert!(v.resolve(&mut g, rev, c, key.clone()));
                            let recorded = serde_json::to_vec(&v).unwrap();
                            assert!(v.resolve(&mut g, rev, c, key));
                            assert_eq!(serde_json::to_vec(&v).unwrap(), recorded);
                            j.story(&previous, &v);
                            assert_eq!(j.balance, actual(&v));
                        }
                        g.voyage = Some(v);
                    }
                    let v = g.voyage.as_ref().unwrap();
                    if v.event != old.event {
                        events.push(json!([
                            j.tick,
                            old.event,
                            v.history.last().unwrap().choice,
                            actual(v)
                        ]));
                    }
                }
                let loaded = storage::decode(&serde_json::to_vec(&g).unwrap()).unwrap();
                assert_eq!(actual(loaded.voyage.as_ref().unwrap()), j.balance);
                assert_eq!(events.len(), 24);
                cases.push(json!({"seed":seed,"difficulty":difficulty,"roles":roles,"plan":plan,"events":events,"rows":j.rows}));
            }
        }
    }
    println!("{}", Value::Array(cases));
}
impl Journal {
    fn apply(&mut self, tag: &str, detail: usize, delta: Row) {
        if delta == [0; 6] {
            return;
        }
        for (a, b) in self.balance.iter_mut().zip(delta) {
            *a += b;
            assert!(*a >= 0, "negative {:?} {} {}", delta, tag, self.tick);
        }
        self.rows.push(json!([self.tick, tag, detail, delta]));
    }
    fn debt(&mut self, tag: &str, k: usize, d: i64) {
        self.apply(tag, k, [0, 0, 0, 0, 0, d.max(-self.balance[5])]);
    }
    fn story(&mut self, old: &Voyage, v: &Voyage) {
        let r = v.history.last().unwrap();
        let (e, c) = (r.event, r.choice);
        assert_eq!(r.tick, self.tick);
        let k = e as usize;
        let ready = |i: usize| {
            let p = &v.pledges.as_ref().unwrap().entries[i];
            p.arrived.is_some() && p.missed.is_none() && p.event <= [12, 14, 10, 11, 9, 16][i]
        };
        let price = match (e, c) {
            (3, _) => [0, 4, 0, i64::from(c == 0), 0, 0],
            (5, 0) => [2, 0, 0, 0, 0, 0],
            (6 | 15 | 21, 0) => [
                0,
                0,
                0,
                0,
                (self.balance[5] - if e == 15 && ready(4) { 5 } else { 0 }).max(0),
                0,
            ],
            (7, _) => [0, 2, 2, 1, 0, 0],
            (10, 1) => [0, 3, 2, 0, 0, 0],
            (11, 0) => [0, 2, 0, 0, 0, 0],
            (17, 0) => [3, 0, 0, 0, 0, 0],
            (18, _) => [
                0,
                if c == 0 { 8 } else { 4 } - if ready(3) { 2 } else { 0 },
                0,
                if c == 0 { 4 } else { 3 },
                0,
                0,
            ],
            _ => [0; 6],
        };
        assert_eq!(items(&r.cost), price, "receipt E{e}");
        let mut reserve = [0; 6];
        for i in 0..4 {
            reserve[i] = (price[i] - self.balance[i]).max(0);
            reserve[5] += reserve[i] * [3, 5, 7, 9][i];
        }
        if reserve[5] > 0 {
            assert!(matches!(e, 3 | 5 | 7 | 10 | 11 | 17 | 18))
        }
        self.apply("credit", k, reserve);
        self.apply("choice", k, price.map(|x| -x));
        if matches!(e, 6 | 15 | 21) && c == 0 {
            self.debt("settle", k, -self.balance[5]);
        }
        let mut gain = [0; 6];
        match (e, c) {
            (1, 0) => gain = [4, 0, 0, 0, 0, 6],
            (1, 1) => gain[4] = 5,
            (4, 1) => gain[4] = 6,
            (5, 1) => gain[5] = 5,
            (6, 1) => gain = [0, 0, 0, 2, 0, 6],
            (9, 0) => gain = [0, 4, 0, 2, 0, if v.ports[0].route { 0 } else { 8 }],
            (9, 1) => gain[4] = if old.ports[0].route { 10 } else { 3 },
            (11, 1) => gain[1] = 4,
            (12, 0) => {
                let i = v.fleet.as_ref().unwrap().winner + 1;
                if old.people[i].favor[3 - i] > 0 {
                    gain[3] = 2;
                }
            }
            (12, 1) => gain[4] = 8,
            (13, 0) => gain[1] = if old.safe_woods { 8 } else { 5 },
            (15, _) => gain[3] = if c == 0 { 6 } else { 3 },
            (17, 1) => gain[4] = 18,
            (19, 1) => gain[2] = 2,
            (20, 1) => {
                gain[4] = 4
                    * (i64::from(v.charts)
                        - i64::from(
                            v.pledges.as_ref().unwrap().entries[1].benefit == Some(self.tick),
                        ))
            }
            (21, 1) => gain[4] = 12,
            (23, 0) if (v.charts < 3 && !v.dock) || v.encounters.last().unwrap().retreat => {
                gain[5] = 5
            }
            (23, 1) => gain[1] = 3,
            _ => {}
        }
        self.apply("award", k, gain);
        for (i, p) in v.pledges.as_ref().unwrap().entries.iter().enumerate() {
            if p.benefit == Some(self.tick) {
                assert_eq!(e, [21, 20, 19, 18, 15, 22][i]);
                assert!(p.arrived.is_some() && p.missed.is_none());
                if i == 2 {
                    self.apply("thanks", i, [0, 0, 2, 0, 0, 0]);
                }
                if i == 4 {
                    self.apply("thanks", i, [0, 0, 0, 2, 0, 0]);
                }
            }
        }
    }
    fn advance(&mut self, g: &Game, old: &Voyage, personal: [u32; 3]) {
        let v = g.voyage.as_ref().unwrap();
        let t = self.tick;
        for i in 0..3 {
            let a = &g.agents[i];
            if a.last_action
                .is_some_and(|s| g.map.sites[s].kind == "village")
            {
                // The traveler keeps wage - floor(wage / 4). Recover gross earnings
                // independently by pricing the inventory actually sold (see market()).
                let net = a.bag.gold - personal[i];
                let gross = self.market_wages[i];
                assert_eq!(gross - gross / 4, net, "wage at {t}");
                self.apply("dues", i, [0, 0, 0, 0, i64::from(gross / 4), 0]);
            }
        }
        if let Some(d) = v.contracts.past.first().filter(|d| d.delivered == Some(t)) {
            let before = old.contracts.current.as_ref().unwrap();
            assert_eq!(before.serial, d.serial);
            let reward = before.reward / if t > d.due { 2 } else { 1 };
            assert_eq!(d.reward, reward);
            self.apply(
                "order",
                d.serial as usize,
                [0, 0, 0, 0, (reward + d.deposit).into(), 0],
            );
        }
        for (i, p) in v.pledges.as_ref().unwrap().entries.iter().enumerate() {
            if p.arrived == Some(t) && p.missed.is_none() {
                if i == 3 {
                    self.apply("letter", i, [0, 2, 0, 0, 0, 0]);
                }
                if i == 4 {
                    self.apply("letter", i, [0, 0, 0, 1, 0, 0]);
                    self.debt("letterRelief", i, -5);
                }
            }
            if v.letters[i].tick == t && p.signed == Some(1) {
                self.apply("hire", i, [0, 0, 0, 0, -[4, 7, 6, 8, 5, 10][i], 0]);
            }
        }
        for d in v
            .contracts
            .current
            .iter()
            .chain(&v.contracts.past)
            .filter(|d| d.origin == t)
        {
            let mut delta = shipment(d.island);
            delta[4] = d.deposit.into();
            self.apply("send", d.serial as usize, delta.map(|x| -x));
        }
        for (i, c) in v.callings.as_ref().unwrap().iter().enumerate() {
            if let Some(r) = c.story.last().filter(|r| r.tick == t) {
                assert!(!r.sponsor && r.fee == 0);
                if c.role == 3 && r.choice == 1 {
                    self.debt("project", i, -2 * (c.story.len() as i64));
                }
            }
        }
        if t % 360 == 0 {
            self.apply(
                "daily",
                (t / 360) as usize,
                [
                    if old.warehouse
                        || v.callings.as_ref().unwrap().iter().any(|c| {
                            c.role == 5
                                && c.story.len() == 3
                                && c.story[2].tick == t
                                && c.story[2].choice == 1
                        })
                    {
                        2
                    } else {
                        0
                    },
                    0,
                    if old.garden || v.pledges.as_ref().unwrap().entries[2].arrived == Some(t) {
                        2
                    } else {
                        0
                    },
                    0,
                    0,
                    0,
                ],
            );
        }
        for w in v
            .alerts
            .as_ref()
            .unwrap()
            .iter()
            .filter(|w| w.closed == Some(t) && w.secured & 2 != 0)
        {
            if w.id == 2 {
                self.apply("watch", 2, [0, 0, 0, 2, 0, 0]);
            }
            if w.id == 3 {
                self.apply("watch", 3, [0, 3, 0, 0, 0, 0]);
            }
        }
        for (i, r) in v.rescues.as_ref().unwrap().iter().enumerate() {
            let prev = old.rescues.as_ref().unwrap().get(i);
            if r.food > prev.map_or(0, |x| x.food) {
                self.apply("ration", i, [-1, 0, 0, 0, 0, 0]);
            }
            // Ward care uses the clinic's stock. Only field treatment draws shared herbs.
            if r.treatment == Some(0) && r.herbs > prev.map_or(0, |x| x.herbs) {
                self.apply("medicine", i, [0, 0, -1, 0, 0, 0]);
            }
            if r.bill > prev.map_or(0, |x| x.bill) {
                self.debt("rescue", i, 9 + 3 * i64::from(v.difficulty));
            }
        }
        for m in v
            .journal
            .as_ref()
            .unwrap()
            .missions
            .iter()
            .filter(|x| x.closed == Some(t))
        {
            let mut q = [0; 6];
            match (m.id, m.answer.unwrap()) {
                (0, 1) => q[2] = 2,
                (1, 1) => q[1] = 3,
                (2, 0) => self.debt("surveyRelief", 2, -6),
                (2, 1) => q[3] = 2,
                (3, 0) => q[0] = 2,
                (5, 1) => q[4] = 6,
                _ => {}
            }
            if m.via.is_some() {
                match m.id {
                    0 => q[2] += 2,
                    1 => q[3] += 1,
                    2 => self.debt("evidence", 2, -4),
                    _ => {}
                }
            }
            self.apply("survey", m.id, q);
        }
        if v.event != old.event {
            self.story(old, v);
        }
        if let Some(d) =
            v.contracts.past.first().filter(|d| {
                d.canceled && d.serial > old.contracts.past.first().map_or(0, |p| p.serial)
            })
        {
            let mut delta = shipment(d.island);
            delta[4] = d.deposit.into();
            self.apply("recall", d.serial as usize, delta);
        }
        assert_eq!(
            self.balance,
            actual(v),
            "tick {t}, E{}, last {:?}",
            old.event,
            self.rows.last()
        );
    }
}
