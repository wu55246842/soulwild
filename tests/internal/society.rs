use super::*;
use crate::{calling::Calling, storage};
pub(super) fn world(seed: u32) -> Game {
    let mut g = Game::new(seed);
    g.schema = storage::LATEST;
    let mut v = Voyage::new("society".into(), true, 1);
    v.callings = Some([0, 1, 2].map(Calling::new));
    v.harbors = Some(Default::default());
    v.start_living(&g);
    assert!(v.start_villages(&g));
    assert!(v.start_society(&g));
    g.voyage = Some(v);
    g.speed = 0;
    g
}
fn census(g: &Game) -> &Villages {
    g.voyage
        .as_ref()
        .unwrap()
        .living
        .as_ref()
        .unwrap()
        .villages
        .as_ref()
        .unwrap()
}
fn data(g: &Game) -> &Society {
    census(g).society.as_ref().unwrap()
}
fn reload(g: &Game) -> Game {
    storage::decode(&serde_json::to_vec(g).unwrap()).unwrap()
}
fn order(g: &mut Game, order: Order) -> bool {
    let mut v = g.voyage.take().unwrap();
    let ok = v.enterprise(g, order);
    g.voyage = Some(v);
    ok
}
#[test]
fn sixty_days() {
    for seed in [741, 19, 49283] {
        let mut g = world(seed);
        for day in 1..=60 {
            for _ in 0..360 {
                g.step();
            }
            let c = census(&g);
            let s = data(&g);
            assert!(s.valid_people(c, g.tick), "people {day}");
            assert!(s.valid_trade(g.tick), "trade {day}");
            assert!(s.valid_heroes(&g), "heroes {day}");
            assert!(g.voyage.as_ref().unwrap().valid(&g), "voyage {day}");
            if (day == 3 || day == 16) && seed == 741 {
                let mut a = reload(&g);
                let mut b = g.clone();
                for _ in 0..720 {
                    a.step();
                    b.step();
                }
                let x = json!(data(&a));
                let y = json!(data(&b));
                for (key, val) in x.as_object().unwrap() {
                    assert!(val == &y[key], "diverged: {key} on day {day}");
                }
            }
        }
        let g = reload(&g);
        let s = data(&g);
        let deficits = std::array::from_fn::<_, 4, _>(|n| {
            s.era
                .market
                .iter()
                .map(|row| json!(row[n])["shortages"].as_u64().unwrap())
                .sum::<u64>()
        });
        println!(
            "balance seed={seed} shortages={deficits:?} deliveries={}",
            s.delivered
        );
        let relief = s.era.market.iter().flatten().map(|m| m.relief).sum::<u32>();
        println!("rotations {relief}");
        assert!(relief > 0 && relief <= 300);
        assert!(deficits.iter().all(|&n| n <= 60) && s.delivered >= 150);
        let n = s.citizens.len();
        let married = s.citizens.iter().filter(|a| a.married).count() / 2;
        let cities = s.offices.iter().filter(|o| o.town).count();
        let friends = s
            .ties
            .iter()
            .filter(|p| p.trust.iter().all(|&n| n >= 5))
            .count();
        let revenue = s.offices.iter().map(|o| o.taxes).sum::<u32>();
        println!("society seed={seed} residents={n} married={married} births={} friends={friends} disputes={} cities={cities} ballots={:?} taxes={revenue} freight={} wins={:?} production={:?}",s.births,s.debates,s.parties,s.delivered,s.companies.clone().map(|b|b.wins),s.offices.clone().map(|o|o.processed));
        println!(
            "activity {:?} service {:?}",
            s.heroes
                .iter()
                .map(|h| h.agent.decisions)
                .collect::<Vec<_>>(),
            s.heroes
                .iter()
                .map(|h| h.service.iter().sum::<u32>())
                .collect::<Vec<_>>()
        );
        assert_eq!(g.voyage.as_ref().unwrap().event, 25);
        assert!(
            s.heroes.len() == 9
                && s.heroes
                    .iter()
                    .all(|h| h.agent.decisions > 20 && !h.diary.is_empty())
        );
        assert!(married > 0 && s.births > 0 && friends > 10 && s.debates > 0);
        assert!(cities > 0 && revenue > 0 && s.delivered > 20);
        assert!(s.companies.iter().all(|b| b.wins > 0 && b.losses > 0));
        println!(
            "routes {:?} repairs {:?} raw {:?}",
            g.voyage.as_ref().unwrap().ports.clone().map(|p| p.route),
            s.offices.clone().map(|o| o.repairs),
            g.voyage.as_ref().unwrap().ports.clone().map(|p| p.stock)
        );
        assert!(s.offices.iter().all(|o| o.processed > 5));
    }
}

#[test]
fn branch_wishes() {
    let mut a = world(741);
    let mut b = a.clone();
    assert!(order(
        &mut a,
        Order::Wish {
            tick: 0,
            agent: 0,
            aim: 7,
            nature: 4
        }
    ));
    assert!(!order(
        &mut a,
        Order::Wish {
            tick: 0,
            agent: 0,
            aim: 7,
            nature: 4
        }
    ));
    for _ in 0..60 {
        a.step();
        b.step();
    }
    assert_ne!(
        data(&a).heroes[0].agent.visited,
        data(&b).heroes[0].agent.visited
    );
    assert_eq!(data(&reload(&a)).heroes[0].purpose, 7);
}

#[test]
fn elections_transfers_and_cooling_off() {
    let mut g = world(741);
    for _ in 0..30 * DAY {
        g.step();
    }
    let t = g.tick;
    let s = data(&g);
    let k = s.offices.iter().position(|o| o.town).unwrap();
    let policy = (s.offices[k].policy + 1) % 3;
    let tie = s
        .ties
        .iter()
        .find(|e| e.trust.iter().any(|&n| n <= -4))
        .unwrap();
    let (a, b) = (tie.a, tie.b);
    g.voyage.as_mut().unwrap().ledger.gold = 5;
    let issue = |tick| Order::Mandate {
        tick,
        port: k,
        policy,
    };
    let offer = || Order::Mediate { tick: t, a, b };
    assert!(!order(&mut g, issue(t - 1)));
    assert!(order(&mut g, issue(t)));
    assert!(!order(&mut g, issue(t)));
    assert!(order(&mut g, offer()));
    assert!(!order(&mut g, offer()));
    assert_eq!(g.voyage.as_ref().unwrap().ledger.gold, 0);
    let mut g = reload(&g);
    for _ in 0..5 * DAY - 1 {
        g.step();
    }
    assert_eq!(data(&g).offices[k].policy, policy);
    assert!(data(&g).offices[k].mandate.is_some());
    g.step();
    let o = &data(&g).offices[k];
    assert_eq!(o.policy, o.leader);
    assert!(o.mandate.is_none());
    assert_eq!(o.grants, 3);
    assert!(data(&g)
        .ties
        .iter()
        .find(|e| e.a == a && e.b == b)
        .unwrap()
        .trust
        .iter()
        .all(|&n| n > 0));
    reload(&g);
}
#[test]
fn no_unearned_goods_or_family() {
    let mut g = world(19);
    for _ in 0..30 * DAY {
        g.step();
    }
    let s = data(&g);
    let (child, p) = s
        .citizens
        .iter()
        .enumerate()
        .find(|(_, a)| a.parents.is_some())
        .unwrap();
    let [a, b] = p.parents.unwrap();
    assert!(s.related(a, child) && s.related(b, child));
    let original = json!(g);
    for (path, bad) in [
        (format!("citizens/{child}/parents"), json!([a, child])),
        (format!("citizens/{a}/partner"), json!(a)),
        (format!("citizens/{b}/willing"), json!(false)),
        ("escrow".into(), json!(999)),
        ("offices/0/received".into(), json!(8888)),
        ("companies/1/funds".into(), json!(1)),
        ("heroes/2/agent/pos".into(), json!(N)),
        ("heroes/2/agent/dest".into(), json!(N)),
        ("ties/0/b".into(), json!(999)),
        ("offices/2/governor".into(), json!(100)),
    ] {
        let mut x = original.clone();
        *x.pointer_mut(&format!("/voyage/living/villages/society/{path}"))
            .unwrap() = bad;
        assert!(
            storage::decode(&serde_json::to_vec(&x).unwrap()).is_err(),
            "{path}"
        );
    }
}
#[test]
fn auction_delay_and_exactly_once_payment() {
    let mut g = world(19);
    for _ in 0..DAY {
        g.step();
    }
    let mut v = g.voyage.take().unwrap();
    let s = v
        .living
        .as_mut()
        .unwrap()
        .villages
        .as_mut()
        .unwrap()
        .society
        .as_mut()
        .unwrap();
    assert!(s.fleet.len() >= 3);
    let cash = s.companies.iter().map(|b| b.funds).sum::<u32>();
    let hold = s.escrow;
    assert!(hold > 0);
    let count = s.fleet.len() as u32;
    s.arrive(&mut v.ports, 600, true);
    assert_eq!(hold, s.escrow);
    assert_eq!(s.delivered, 0);
    s.arrive(&mut v.ports, 660, false);
    s.arrive(&mut v.ports, 670, false);
    assert_eq!(s.delivered, count);
    assert_eq!(s.escrow, 0);
    assert_eq!(
        s.companies.iter().map(|b| b.funds).sum::<u32>(),
        cash + hold
    );
    assert!(s.valid_trade(670));
}

#[test]
fn apprentices_are_adults_and_households_require_consent() {
    let mut g = world(19);
    let mut v = g.voyage.take().unwrap();
    let mut l = v.living.take().unwrap();
    let c = l.villages.as_mut().unwrap();
    let mut s = c.society.take().unwrap();
    for a in &mut s.citizens {
        a.willing = false;
    }
    for day in 1..20 {
        s.community(c, &mut l.towns, &mut v.ports, day * DAY, 19);
    }
    assert!(s.citizens.iter().all(|a| a.partner.is_none()));
    assert_eq!(s.births, 0);
    let mut adult = Resident::new(0, 0, 0);
    adult.experience = 11;
    adult.rapport = 9;
    adult.friend = Some(1);
    let mut young = Resident::new(0, 0, 0);
    young.child = Some(14);
    young.rapport = 9;
    young.friend = Some(0);
    c.residents = vec![adult, young];
    c.socialize(20 * DAY);
    assert_eq!(c.residents[1].experience, 0);
    c.residents[1].child = None;
    c.socialize(21 * DAY);
    assert_eq!(c.residents[1].experience, 1);
}

#[test]
fn generations_and_campaigns() {
    let mut g = world(741);
    let strategy = || Order::Strategy { tick: 0, stance: 1 };
    assert!(order(&mut g, strategy()));
    assert!(!order(&mut g, strategy()));
    let mut summit = false;
    let mut battle_reload = false;
    for d in 1..=180 {
        for _ in 0..DAY {
            g.step();
            if !battle_reload && data(&g).era.quest.party.is_some() {
                battle_reload = true;
                let mut x = reload(&g);
                let mut y = g.clone();
                for _ in 0..540 {
                    x.step();
                    y.step();
                }
                assert!(json!(data(&x)) == json!(data(&y)));
            }
        }
        let s = data(&g);
        assert!(s.valid(census(&g), &g), "society day {d}");
        assert!(g.voyage.as_ref().unwrap().valid(&g), "voyage day {d}");
        if d % 30 == 0 {
            let e = json!(s.era);
            let q = &e["quest"];
            let l = g.voyage.as_ref().unwrap().living.as_ref().unwrap();
            println!("day {d} living {} births {} deaths {} inherited {} trips {} margin {} talks {} goals {} raids {} bosses {} retreats {} wars {} allies {}",
                census(&g).living_count(),s.births,e["deaths"],e["inherited"],
                l.people.iter().map(|a|a.trips).sum::<u32>(),
                l.people.iter().map(|a|a.sales as i64-a.purchases as i64-a.paid as i64).sum::<i64>(),
                s.heroes.iter().map(|h|json!(h.brain)["talks"].as_u64().unwrap()).sum::<u64>(),
                s.heroes.iter().map(|h|json!(h.brain)["completed"].as_u64().unwrap()).sum::<u64>(),
                q["cleared"],q["bosses"],q["retreats"],e["relations"].as_array().unwrap().iter().map(|r|r["wars"].as_u64().unwrap()).sum::<u64>(),
                e["relations"].as_array().unwrap().iter().filter(|r|r["allied"]==true).count());
            g = reload(&g);
        }
        if !summit {
            if let Some(pair) = data(&g).era.relations.iter().position(|r| r.war > 0) {
                let tick = g.tick;
                let gold = g.voyage.as_ref().unwrap().ledger.gold;
                if gold >= 4 {
                    g.speed = 0;
                    assert!(order(&mut g, Order::Summit { tick, pair }));
                    assert!(!order(&mut g, Order::Summit { tick, pair }));
                    assert_eq!(g.voyage.as_ref().unwrap().ledger.gold, gold - 4);
                    summit = true;
                }
            }
        }
    }
    assert!(battle_reload && summit);
    let s = data(&g);
    let e = json!(s.era);
    assert!(e["inherited"].as_u64().unwrap() > 0 && e["deaths"].as_u64().unwrap() > 0);
    assert!(e["quest"]["bosses"]
        .as_array()
        .unwrap()
        .iter()
        .any(|n| n.as_u64().unwrap() > 0));
    assert!(s.citizens.iter().any(|p| p
        .parents
        .is_some_and(|[a, b]| s.citizens[a].parents.is_some() || s.citizens[b].parents.is_some())));
    assert!(s
        .heroes
        .iter()
        .all(|h| h.brain.xp > 0 && h.brain.last_chat > 0));
    for (path, bad) in [
        ("era/inherited", json!(77777)),
        ("era/relations/0/zone", json!(99)),
        ("heroes/0/brain/focus", json!(8)),
        ("heroes/0/brain/gear", json!(80)),
    ] {
        let mut x = json!(g);
        *x.pointer_mut(&format!("/voyage/living/villages/society/{path}"))
            .unwrap() = bad;
        assert!(storage::decode(&serde_json::to_vec(&x).unwrap()).is_err());
    }
}
#[test]
fn upgrade_island_ages() {
    let g = world(19);
    let mut x = json!(g);
    x["schema"] = json!(21);
    let c = &mut x["voyage"]["living"]["villages"];
    for r in c["residents"].as_array_mut().unwrap() {
        r.as_object_mut().unwrap().remove("dead");
        r.as_object_mut().unwrap().remove("age");
    }
    let s = &mut c["society"];
    s.as_object_mut().unwrap().remove("era");
    for h in s["heroes"].as_array_mut().unwrap() {
        h.as_object_mut().unwrap().remove("brain");
    }
    for a in s["citizens"].as_array_mut().unwrap() {
        for key in ["purse", "received", "legacy", "milestones"] {
            a.as_object_mut().unwrap().remove(key);
        }
    }
    let y = storage::decode(&serde_json::to_vec(&x).unwrap()).unwrap();
    assert_eq!(y.schema, storage::LATEST);
    assert!(json!(census(&y)) == json!(census(&g)));
}

#[test]
fn reserved_buyer_settles_once_after_reload() {
    let mut g = world(741);
    for _ in 0..DAY * 8 {
        g.step();
        if g.voyage
            .as_ref()
            .unwrap()
            .living
            .as_ref()
            .unwrap()
            .convoys
            .iter()
            .any(|c| c.reserved > 0)
        {
            break;
        }
    }
    let mut g = reload(&g);
    let mut v = g.voyage.take().unwrap();
    let mut l = v.living.take().unwrap();
    let c = l.convoys[0].clone();
    assert!(c.reserved > 0 && c.pledge.is_none());
    let before = g.agents[c.owner].bag.gold;
    let stock = v.ports[c.to].stock[c.good];
    v.ports[c.to].cash = 0;
    while !l.convoys.is_empty() {
        l.sail(&mut v, &mut g);
    }
    assert_eq!(g.agents[c.owner].bag.gold, before + c.reserved);
    assert_eq!(v.ports[c.to].stock[c.good], stock + c.qty);
    l.sail(&mut v, &mut g);
    assert_eq!(g.agents[c.owner].bag.gold, before + c.reserved);
}
#[test]
fn siege_delay_and_treaty() {
    let mut g = world(19);
    let mut v = g.voyage.take().unwrap();
    let mut l = v.living.take().unwrap();
    let c = l.villages.as_mut().unwrap();
    let mut s = c.society.take().unwrap();
    s.era.relations[0].zone = 0;
    s.era.relations[0].war = 3;
    s.produce(c, &mut l.towns, &mut v.ports, 360);
    let f = s.fleet.iter().find(|f| f.from == 0).unwrap();
    assert_eq!(f.eta - f.start, 192);
    s.era.relations[0].peace();
    assert!(!s.era.blockaded(0));
    s.arrive(&mut v.ports, 700, false);
    s.produce(c, &mut l.towns, &mut v.ports, 720);
    let f = s.fleet.iter().find(|f| f.from == 0).unwrap();
    assert_eq!(f.eta - f.start, 120);
}

#[test]
fn tactics_same_seed() {
    for stance in [0, 1, 2] {
        let mut g = world(741);
        if stance != 0 {
            assert!(order(&mut g, Order::Strategy { tick: 0, stance }));
        }
        let mut blocked = false;
        for _ in 0..60 * DAY {
            g.step();
            if !blocked && data(&g).era.quest.party.is_some() {
                let tick = g.tick;
                g.speed = 0;
                assert!(!order(
                    &mut g,
                    Order::Strategy {
                        tick,
                        stance: (stance + 1) % 3
                    }
                ));
                blocked = true;
            }
        }
        let g = reload(&g);
        let q = json!(data(&g).era.quest);
        println!(
            "stance {stance} clears {} boss {} retreats {}",
            q["cleared"], q["bosses"], q["retreats"]
        );
        assert!(
            blocked
                && q["bosses"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|n| n.as_u64().unwrap() > 0)
        );
    }
}

#[test]
fn bounded_helper_and_rotation() {
    let mut g = world(741);
    let v = g.voyage.as_mut().unwrap();
    assert!(!v.advise(12, 0, 0));
    assert!(!v.advise(4, 5, 0));
    assert!(v.advise(4, 0, 0));
    assert!(!String::from_utf8(serde_json::to_vec(v).unwrap())
        .unwrap()
        .contains("advice"));
    v.ports[0].route=false;
    assert!(!v.advise(4,0,0));
    v.ports[0].route=true;
    v.clear_advice();
    let s = v
        .living
        .as_mut()
        .unwrap()
        .villages
        .as_mut()
        .unwrap()
        .society
        .as_mut()
        .unwrap();
    assert!(s.heroes[0].advice.is_none());
    let p = &mut v.ports[0];
    p.stock = [30, 2, 14, 8, 0];
    let mut work = [2, 0, 1, 0];
    s.rotate(0, p, &mut work);
    assert_eq!(work, [2, 0, 1, 0]);
    s.think(&v.ports, 0);
    s.rotate(0, &v.ports[0], &mut work);
    assert_eq!(work, [1, 1, 1, 0]);
}

#[test]
fn rescue_recall_and_production() {
    let mut g=world(741);
    let train=||Order::Train{tick:0,hero:0,role:3};
    assert!(order(&mut g,train()));
    assert!(!order(&mut g,train()));
    assert!(!order(&mut g,Order::Train{tick:0,hero:9,role:1}));
    let temper=||Order::Temper{tick:0,hero:0,grade:0};
    assert!(order(&mut g,temper()));
    assert!(!order(&mut g,temper()));
    assert!(!order(&mut g,Order::Temper{tick:0,hero:0,grade:1}));
    assert!(order(&mut g,Order::RaidPlan{tick:0,active:false}));
    let mut g=reload(&g);
    for _ in 0..8*DAY {g.step();}
    assert!(data(&g).era.quest.party.is_none());
    assert!(data(&g).delivered>0);
    assert!(data(&g).heroes.iter().all(|h|h.brain.xp==0));
    g.speed=0;
    let tick=g.tick;
    assert!(order(&mut g,Order::RaidPlan{tick,active:true}));
    for _ in 0..8*DAY {
        g.step();
        if data(&g).era.quest.party.is_some() {break}
    }
    let tick=g.tick;
    g.speed=0;
    let party=json!(data(&g).era.quest.party);
    let started=party["started"].as_u64().unwrap();
    assert!(!order(&mut g,Order::RaidPlan{tick,active:false}));
    assert!(!order(&mut g,Order::AidTeam{tick,started,round:0,retreat:false}));
    let before=json!(data(&g).era.quest);
    assert!(order(&mut g,Order::AidTeam{tick,started,round:0,retreat:true}));
    assert!(!order(&mut g,Order::AidTeam{tick,started,round:0,retreat:true}));
    let g=reload(&g);
    let q=json!(data(&g).era.quest);
    assert_eq!(q["academy"]["recalled"],1);
    for field in ["scouting","cleared","bosses","retreats"] {assert_eq!(q[field],before[field]);}
    assert!(data(&g).heroes.iter().all(|h|h.brain.xp==0));
}
#[test]
fn rescue_once_and_difficulty() {
    for difficulty in 0..=2 {
        let mut g=world(741);
        g.voyage.as_mut().unwrap().difficulty=difficulty;
        for (hero,role) in [(0,1),(1,2),(2,4)] {
            assert!(order(&mut g,Order::Train{tick:0,hero,role}));
        }
        let mut saved=false;
        for _ in 0..36*DAY {
            g.step();
            if saved || data(&g).era.quest.party.is_none(){continue}
            let p=json!(data(&g).era.quest.party);
            let round=p["round"].as_u64().unwrap() as u32;
            if round==0 {continue}
            let i=p["members"].as_array().unwrap().iter().map(|a|a.as_u64().unwrap() as usize)
                .min_by_key(|&i|data(&g).heroes[i].agent.hp).unwrap();
            let hp=data(&g).heroes[i].agent.hp;
            if hp>70 { continue }
            let tick=g.tick;
            let started=p["started"].as_u64().unwrap();
            g.speed=0;
            let aid=||Order::AidTeam{tick,started,round,retreat:false};
            let cash=&mut g.voyage.as_mut().unwrap().ledger;
            cash.herb=4;
            assert!(!order(&mut g,Order::AidTeam{tick,started,round:round-1,retreat:false}));
            assert!(order(&mut g,aid()));
            g=reload(&g);
            assert!(!order(&mut g,aid()));
            assert_eq!(data(&g).heroes[i].agent.hp,hp+25);
            assert_eq!(g.voyage.as_ref().unwrap().ledger.herb,2);
            saved=true;
        }
        let g=reload(&g);
        let q=json!(data(&g).era.quest);
        println!("difficulty {difficulty} clears {} boss {} retreats {} saved={saved}",q["cleared"],q["bosses"],q["retreats"]);
        assert!(saved && data(&g).era.quest.bosses.iter().sum::<u32>()>0);
    }
}

#[test]
fn capitals_pact_and_blockade() {
    let mut g=world(19);
    let v=g.voyage.as_mut().unwrap();
    let s=v.living.as_mut().unwrap().villages.as_mut().unwrap().society.as_mut().unwrap();
    s.era.control=[Some(0),Some(1),Some(0),None,None];
    s.era.charters.borders(s.era.control,0);
    let funds=v.ports[0].cash+v.ports[1].cash+v.ledger.gold;
    assert!(!order(&mut g,Order::Compact{tick:0,pair:2}));
    assert!(order(&mut g,Order::Compact{tick:0,pair:0}));
    assert!(!order(&mut g,Order::Compact{tick:0,pair:0}));
    let mut g=reload(&g);
    let v=g.voyage.as_mut().unwrap();
    assert_eq!(funds,v.ports[0].cash+v.ports[1].cash+v.ledger.gold);
    let s=v.living.as_mut().unwrap().villages.as_mut().unwrap().society.as_mut().unwrap();
    let c=&mut s.era.charters;
    v.ports[0].stock[1]=35;
    v.ports[1].stock[1]=6;
    v.ports[1].route=false;
    assert_eq!(c.convoy(0,3,&mut v.ports),0);
    v.ports[1].route=true;
    assert_eq!(c.convoy(0,3,&mut v.ports),2);
    assert_eq!((v.ports[0].stock[1],v.ports[1].stock[1]),(33,8));
    assert!(c.pact(0,11) && !c.pact(0,12));
    s.era.control[0]=Some(1);
    c.borders(s.era.control,3);
    assert_eq!(json!(c)["realms"][0]["seat"],2);
    assert_eq!(json!(c)["realms"][0]["moves"],1);
}
#[test]
fn intervention_changes_a_real_border_and_survives_load() {
    let mut g=world(741);
    let v=g.voyage.as_mut().unwrap();
    let s=v.living.as_mut().unwrap().villages.as_mut().unwrap().society.as_mut().unwrap();
    s.era.relations[0].war=1;
    s.era.relations[0].standing=-4;
    s.era.relations[0].zone=0;
    s.era.control[0]=Some(1);
    s.era.charters.borders(s.era.control,0);
    // Equal heroes at campaign start. Local leadership otherwise favors group 1.
    s.offices[0].leader=1;
    s.offices[0].policy=1;
    let mut base=g.clone();
    let action=|party|Order::Muster{tick:0,pair:0,party};
    assert!(!order(&mut g,action(2)));
    assert!(!order(&mut g,Order::Compact{tick:0,pair:0}));
    assert!(order(&mut g,action(0)));
    assert!(!order(&mut g,action(1)));
    let mut g=reload(&g);
    let mut truce=g.clone();
    assert!(order(&mut truce,Order::Summit{tick:0,pair:0}));
    let truce=reload(&truce);
    assert!(!data(&truce).era.blockaded(0));
    assert_eq!(data(&truce).era.relations[0].truce,8);
    for (w,victor) in [(&mut g,0),(&mut base,1)]{
        let v=w.voyage.as_mut().unwrap();
        let s=v.living.as_mut().unwrap().villages.as_mut().unwrap().society.as_mut().unwrap();
        s.era.day=1;
        s.council(&mut v.ports,741);
        assert_eq!(s.era.control[0],Some(victor));
        assert_eq!(s.era.relations[0].truce,8);
        let report=json!(s.era.charters);
        assert_eq!(report["reports"].as_array().unwrap().last().unwrap()["party"],victor);
        assert!(s.era.charters.valid(&s.era));
    }
}

#[test]
fn schooling_and_wills_across_generations() {
    let mut g=world(19);
    for _ in 0..36*DAY {
        g.step();
        if data(&g).births>0 {break}
    }
    let c=census(&g);
    let (child,r)=c.residents.iter().enumerate().find(|(_,r)|r.child.is_some()).unwrap();
    let k=r.home;
    let trade=c.residents.iter().find(|p|p.home==k && p.job!=r.job && p.experience>5 && !p.dead).unwrap().job;
    let [a,b]=data(&g).citizens[child].parents.unwrap();
    let (parent,spouse)=if c.residents[a].age>=c.residents[b].age {(a,b)}else{(b,a)};
    let age=r.age;
    let tick=g.tick;
    let v=g.voyage.as_mut().unwrap();
    v.ledger.gold=4;
    let port=v.ports[k].cash;
    g.speed=0;
    let school=||Order::School{tick,student:child,trade};
    let will=|heir|Order::Will{tick,person:parent,heir};
    assert!(!order(&mut g,Order::School{tick,student:a,trade}));
    assert!(order(&mut g,school()));
    assert!(!order(&mut g,school()));
    assert!(!order(&mut g,will(Some(parent))));
    assert!(order(&mut g,will(Some(spouse))));
    assert!(!order(&mut g,will(Some(spouse))));
    let mut g=reload(&g);
    assert_eq!(g.voyage.as_ref().unwrap().ports[k].cash,port+2);
    for _ in 0..(18-age) as u64*DAY {
        if census(&g).residents[child].child.is_some(){assert_eq!(census(&g).residents[child].experience,0);}
        g.step();
    }
    let mut g=reload(&g);
    let student=&census(&g).residents[child];
    let book=json!(data(&g).citizens[child].book);
    println!("student {child} age {age} lessons {} honors {} trade {trade}",book["lessons"],book["honors"]);
    assert_eq!(student.job,trade);
    assert!(student.experience>0 && book["honors"].as_u64().unwrap()<=8);
    for _ in 0..180*DAY{
        if census(&g).residents[parent].dead {break}
        g.step();
    }
    let g=reload(&g);
    let (heir,gold,day)=data(&g).citizens[parent].legacy.unwrap();
    let expected=if census(&g).residents[spouse].dead && data(&g).citizens[spouse].legacy.unwrap().2<day {child}else{spouse};
    println!("will day {day} parent {parent} heir {heir:?}, spouse {spouse}, gold {gold}");
    assert_eq!(heir,Some(expected));
    assert!(gold>0 && data(&g).citizens[expected].received>=gold);
    let mut broken=json!(g);
    broken["voyage"]["living"]["villages"]["society"]["citizens"][child]["book"]["honors"]=json!(999);
    assert!(storage::decode(&serde_json::to_vec(&broken).unwrap()).is_err());
}

#[test]
fn authority_and_urban_growth() {
    let mut g=world(741);
    let active=|active|Order::Expand{tick:0,active};
    let mode=|mode|Order::Govern{tick:0,mode};
    let strategy=||Order::Strategy{tick:0,stance:1};
    assert!(!order(&mut g,mode(3)));
    assert!(order(&mut g,mode(0)));
    let mut g=reload(&g);
    let before=json!(g.voyage);
    assert!(!order(&mut g,active(true)));
    assert!(!order(&mut g,strategy()));
    assert!(!order(&mut g,Order::Protect{tick:0,port:0}));
    assert_eq!(before,json!(g.voyage));
    assert!(order(&mut g,mode(1)));
    assert!(order(&mut g,strategy()));
    assert!(!order(&mut g,active(true)));
    assert!(order(&mut g,mode(2)));
    assert!(order(&mut g,active(true)));
    assert!(!order(&mut g,active(true)));
    let mut peak=0;
    for d in 1..=125 {
        for _ in 0..DAY {g.step();}
        let c=census(&g);
        peak=peak.max(c.living_count());
        if d%20==0 || d==125 {
            let l=g.voyage.as_ref().unwrap().living.as_ref().unwrap();
            println!("urban {d} living={} wards={:?} food={:?} hungry={:?} deliveries={} bytes={}",c.living_count(),c.districts.clone().map(|d|d.wards),g.voyage.as_ref().unwrap().ports.clone().map(|p|p.stock[0]),l.towns.clone().map(|t|t.hungry),data(&g).delivered,serde_json::to_vec(&g).unwrap().len());
            g=reload(&g);
        }
        assert!(g.voyage.as_ref().unwrap().valid(&g),"invalid day {d}");
    }
    assert!(peak>=500 && census(&g).living_count()>=500);
    assert!(g.voyage.as_ref().unwrap().living.as_ref().unwrap().towns.iter().all(|t|t.hungry==0));
    let tick=g.tick;
    g.speed=0;
    assert!(!order(&mut g,active(false)));
    assert!(order(&mut g,Order::Expand{tick,active:false}));
    let mut g=reload(&g);
    let wards=census(&g).districts.clone().map(|d|d.wards);
    for _ in 0..DAY*2 {g.step();}
    assert_eq!(census(&g).districts.clone().map(|d|d.wards),wards);
    reload(&g);
}

fn request(g:&mut Game,serial:u32,route:u8)->bool{
    order(g,Order::PublicWork{tick:g.tick,serial,route})
}
#[test]
fn request_rotation_and_payment(){
    let mut g=world(741);
    let mut types=std::collections::BTreeSet::new();
    let mut paid=0;
    for _ in 1..=80{
        for _ in 0..359{g.step()}
        for p in &mut g.voyage.as_mut().unwrap().ports {p.cash=p.cash.max(60);}
        g.step();
        g.speed=0;
        let row=json!(data(&g).requests);
        let c=&row["open"];
        if c.is_null(){continue}
        let s=c["serial"].as_u64().unwrap()as u32;
        if paid>=17 {continue}
        let k=c["port"].as_u64().unwrap()as usize;
        types.insert(c["kind"].as_u64().unwrap());
        let v=g.voyage.as_mut().unwrap();
        let gold=v.ledger.gold;
        let cash=v.ports[k].cash;
        v.ledger.food=20;v.ledger.herb=20;v.ledger.wood=20;v.ledger.ore=20;
        v.ports[k].route=false;
        let before=json!(g);
        assert!(!request(&mut g,s-1,0));
        assert!(!request(&mut g,s,2));
        assert!(!request(&mut g,s,0));
        assert_eq!(before,json!(g));
        g.voyage.as_mut().unwrap().ports[k].route=true;
        assert!(request(&mut g,s,1));
        assert!(!request(&mut g,s,1));
        g=reload(&g);
        assert!(request(&mut g,s,0),"day {} {} cash={} route={} speed={} gold={}",data(&g).era.day,row,cash,g.voyage.as_ref().unwrap().ports[k].route,g.speed,gold);
        paid+=1;
        let v=g.voyage.as_ref().unwrap();
        assert_eq!(v.ledger.gold,gold+5);
        assert_eq!(v.ports[k].cash,cash+3);
        assert!(v.achievements().contains(&"SUPPLY_ORDER"));
        if paid==12 {assert_eq!(types.len(),12);assert!(v.achievements().contains(&"ALL_CAUSES"));}
        g=reload(&g);
        assert!(!request(&mut g,s,0));
    }
    assert_eq!(paid,17);
    assert!(json!(data(&reload(&g)).requests)["expired"].as_u64().unwrap()>0);
}
#[test]
fn request_project_and_tamper(){
    let mut g=world(19);
    for _ in 1..=85{
        for _ in 0..360{g.step()}
        g.speed=0;
        let row=json!(data(&g).requests);
        let c=&row["open"];
        if c.is_null(){continue}
        let s=c["serial"].as_u64().unwrap()as u32;
        if c["accepted"]==false{
            assert!(request(&mut g,s,1));
            let mut fake=json!(g);
            fake["voyage"]["living"]["villages"]["society"]["requests"]["progress"]=json!(1);
            assert!(storage::decode(&serde_json::to_vec(&fake).unwrap()).is_err());
            assert!(!request(&mut g,s,2));
        }else{
            let gold=g.voyage.as_ref().unwrap().ledger.gold;
            if request(&mut g,s,2){
                g=reload(&g);
                assert!(!request(&mut g,s,2));
                assert_eq!(g.voyage.as_ref().unwrap().ledger.gold,gold+8);
                assert!(g.voyage.as_ref().unwrap().achievements().contains(&"PUBLIC_WORK"));
                return
            }
        }
    }
    panic!("no project completed");
}

#[path = "matrix.rs"]
mod matrix;
#[path="drydock.rs"]
mod drydock;
#[path = "badges.rs"]
mod badges;
#[path = "waybills.rs"]
mod waybills_tests;

#[test]
fn memorial_preserves_families_and_totals(){
    let mut g=world(741);
    assert!(order(&mut g,Order::Expand{tick:0,active:true}));
    for _ in 0..DAY*250{g.step()}
    let mut previous=data(&g).memorial.count;
    for _ in 0..300{
        for _ in 0..DAY-1{g.step()}
        let before=data(&g);
        let ids=if previous==0 {(0..before.citizens.len() as u32).collect::<Vec<_>>()}else{json!(before.memorial)["ids"].as_array().unwrap().iter().map(|x|x.as_u64().unwrap() as u32).collect()};
        let live:Vec<_>=census(&g).residents.iter().enumerate().filter(|(_,r)|!r.dead).map(|(i,_)|ids[i]).collect();
        g.step();
        let s=data(&g);
        if s.memorial.count>previous{
            let page=json!(s.memorial);
            let saved=page["ids"].as_array().unwrap();
            assert!(live.iter().all(|i|saved.contains(&json!(i))));
            assert_eq!(page["recent"].as_array().unwrap().len(),32);
            println!("first archive day={} retained={} retired={}",s.era.day,s.citizens.len(),s.memorial.count);
            if std::env::var_os("SW_MEMORIAL_FIXTURE").is_some(){
                g.speed=0;
                let path=std::path::Path::new("target/memorial-sample.json");
                storage::save(path,&g,false).unwrap();
            }
            g=reload(&g);
            for field in ["returned","born","count","inherited","moves"]{
                let mut fake=json!(g);
                let m=&mut fake["voyage"]["living"]["villages"]["society"]["memorial"];
                m[field]=json!(m[field].as_u64().unwrap()+1);
                assert!(storage::decode(&serde_json::to_vec(&fake).unwrap()).is_err(),"{field}");
            }
            let mut fake=json!(g);
            let student=data(&g).citizens.iter().position(|a|a.book.former_tutor.is_some()).unwrap();
            let society=&mut fake["voyage"]["living"]["villages"]["society"];
            society["citizens"][student]["book"]["former_tutor"]=society["memorial"]["ids"][0].clone();
            assert!(storage::decode(&serde_json::to_vec(&fake).unwrap()).is_err());
            let mut fake=json!(g);
            let m=&mut fake["voyage"]["living"]["villages"]["society"]["memorial"];
            m["ids"][0]=m["ids"][1].clone();
            assert!(storage::decode(&serde_json::to_vec(&fake).unwrap()).is_err());
            return
        }
        previous=s.memorial.count;
    }
    panic!("no archive");
}

#[test]
fn volunteer_roster_moves_with_fixed_ids(){
    let mut g=world(741);
    for _ in 0..DAY*42{g.step()}
    g.speed=0;
    let people=json!(data(&g).circle);
    let all=people.as_array().unwrap();
    let sums:Vec<_>=(0..4).map(|n|all.iter().map(|m|m["helped"][n].as_u64().unwrap()).sum::<u64>()).collect();
    let exchanges=all.iter().filter(|m|m["diary"].as_array().unwrap().iter().any(|e|!e["peer"].is_null())).count();
    println!("volunteer count={} duties={sums:?} recent witnesses={exchanges}",all.len());
    assert!((50..=60).contains(&all.len()) && exchanges>0);
    assert!(sums.iter().all(|&n|n>0));
    assert!(all.iter().any(|m|m["changes"].as_u64().unwrap()>0));
    let id=all[0]["id"].as_u64().unwrap() as u32;
    let tick=g.tick;
    let suggest=|task|Order::Suggest{tick,number:id,task};
    assert!(!order(&mut g,suggest(4)));
    assert!(order(&mut g,Order::Govern{tick,mode:0}));
    assert!(!order(&mut g,suggest(2)));
    assert!(order(&mut g,Order::Govern{tick,mode:1}));
    assert!(order(&mut g,suggest(2)));
    assert!(!order(&mut g,suggest(3)));
    assert!(!order(&mut g,Order::Suggest{tick,number:u32::MAX,task:3}));
    for (field,x) in [("id",json!(all[1]["id"])),("aim",json!(4)),("energy",json!(5)),("appeal",json!([0,99])),("belief",json!([0,0,0,8])),("diary",json!([]))]{
        let mut bad=json!(g);
        bad["voyage"]["living"]["villages"]["society"]["circle"][0][field]=x;
        assert!(storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err(),"{field}");
    }
    let mut copy=reload(&g);
    for _ in 0..3*DAY{g.step();copy.step()}
    assert_eq!(json!(g),json!(copy));
    let list=json!(data(&g).circle);
    let m=list.as_array().unwrap().iter().find(|m|m["id"]==id).unwrap();
    assert!(m["appeal"].is_null());
    assert!(m["diary"].as_array().unwrap().iter().rev().take(3).all(|r|r["suggested"]==2));
}

#[test]
fn correspondence_survives_legacy_and_rejects_forgery(){
    let mut g=world(741);
    for _ in 0..720 {g.step()}
    g.speed=0;
    let first=json!(data(&g).mail);
    let serial=first["serial"].as_u64().unwrap() as u32;
    assert_eq!(serial,1);
    g.voyage.as_mut().unwrap().ledger.gold=10;
    for mode in [0,1,2]{
        assert!(order(&mut g,Order::Govern{tick:720,mode}));
        assert_eq!(order(&mut g,Order::Reply{tick:720,serial,choice:0}),mode==2);
    }
    assert!(!order(&mut g,Order::Reply{tick:720,serial,choice:0}));
    g=reload(&g);
    let mut raw=json!(g);
    let ptr="/voyage/living/villages/society/mail/pending";
    for (path,value) in [("reply",json!([7,2])),("serial",json!(99)),("posted",json!(u32::MAX)),("n",json!(16)),("k",json!(5))]{
        let mut fake=raw.clone();
        fake.pointer_mut(ptr).unwrap()[path]=value;
        assert!(storage::decode(&serde_json::to_vec(&fake).unwrap()).is_err());
    }
    raw["schema"]=json!(29);
    assert!(storage::decode(&serde_json::to_vec(&raw).unwrap()).is_err());
    let mut next=world(77);
    let mut v=Voyage::new("return".into(),true,1);
    v.callings=Some([0,1,2].map(Calling::new));
    v.harbors=Some(Default::default());
    v.living_legacy(g.voyage.as_ref().unwrap(),&next);
    next.voyage=Some(v);
    next=reload(&next);
    assert_eq!(json!(data(&next).mail),json!(data(&g).mail));
    for _ in 0..720{next.step()}
    let mail=json!(data(&reload(&next)).mail);
    assert_eq!(mail["paid"],1);
    assert_eq!(mail["recent"][0]["day"],4);
    assert!(mail["pending"].is_null());
}

#[test]
fn trophy_damage_is_real_and_malformed_slots_rejected(){
    let mut g=world(741);
    let arm=|tick,revision,craft|Order::Equip{tick,hero:0,item:0,revision,craft};
    assert!(!order(&mut g,arm(0,0,true)));
    for _ in 0..60*DAY{
        g.step();
        if data(&g).era.quest.cleared[0]>0{break}
    }
    g.speed=0;
    let tick=g.tick;
    assert!(data(&g).era.quest.cleared[0]>0,"no clear at {tick} {:?}",json!(data(&g).era.quest));
    assert!(data(&g).era.quest.party.is_none());
    println!("first clear {tick}");
    assert!(order(&mut g,Order::Govern{tick,mode:1}));
    assert!(!order(&mut g,arm(tick,0,true)));
    assert!(order(&mut g,Order::Govern{tick,mode:2}));
    assert!(!order(&mut g,arm(tick-1,0,true)));
    assert!(order(&mut g,arm(tick,0,true)));
    assert!(!order(&mut g,arm(tick,0,true)));
    assert!(!order(&mut g,Order::Equip{tick,hero:1,item:0,revision:1,craft:false}));
    let mut next=reload(&g);
    let raw=json!(next);
    for (key,bad) in [("equipped",json!([0,0,null,null,null,null,null,null,null])),
        ("equipped",json!([25,null,null,null,null,null,null,null,null])),
        ("revision",json!(0)),("owned",json!(1<<26)),("owned",json!(16))]{
        let mut x=raw.clone();
        x["voyage"]["living"]["villages"]["society"]["era"]["quest"]["armory"][key]=bad;
        assert!(storage::decode(&serde_json::to_vec(&x).unwrap()).is_err());
    }
    let mut plain=next.clone();
    assert!(order(&mut plain,arm(tick,1,false)));
    let mut seen=false;
    for _ in 0..50*DAY{
        next.step();plain.step();
        let q=json!(data(&next).era.quest.party);
        if q["round"]==1 && q["members"].as_array().unwrap().contains(&json!(0)){
            let p=json!(data(&plain).era.quest.party);
            assert_eq!(p["members"],q["members"]);
            assert_eq!(p["last_hit"].as_u64().unwrap()+5,q["last_hit"]);
            let now=next.tick;
            assert!(!order(&mut next,arm(now,1,false)));
            reload(&next);
            seen=true;
            break
        }
    }
    assert!(seen);
}

#[test]
fn assembly_across_seasons_and_lapsed_motions(){
    let mut g=world(741);
    for _ in 0..24 {
        for _ in 0..DAY {g.step()}
        if json!(data(&g).forum)["open"].is_object(){break}
    }
    let original=json!(data(&g).forum);
    assert_eq!(original["serial"],1);
    let d=data(&g).era.day;
    let mut passive=g.clone();
    for _ in 0..3*DAY{passive.step()}
    let lapsed=json!(data(&reload(&passive)).forum);
    assert!(lapsed["open"].is_null() && lapsed["log"][0]["vote"].is_null());
    assert_eq!(lapsed["spent"],0);
    let tick=g.tick;
    g.speed=0;
    g.voyage.as_mut().unwrap().ledger.gold=30;
    assert!(order(&mut g,Order::Vote{tick,serial:1,choice:0}));
    for _ in 0..DAY{g.step()}
    let raw=json!(g);
    let ptr="/voyage/living/villages/society/forum";
    for (field,value) in [("day",json!(u32::MAX)),("id",json!(9)),("n",json!(24)),("vote",json!([2,d])),("gains",json!([])),("k",json!(5))]{
        let mut fake=raw.clone();
        fake.pointer_mut(ptr).unwrap()["open"][field]=value;
        assert!(storage::decode(&serde_json::to_vec(&fake).unwrap()).is_err());
    }
    let mut next=world(77);
    let mut v=Voyage::new("return".into(),true,1);
    v.callings=Some([0,1,2].map(Calling::new));
    v.harbors=Some(Default::default());
    v.living_legacy(g.voyage.as_ref().unwrap(),&next);
    next.voyage=Some(v);
    next=reload(&next);
    let partial=json!(data(&next).forum);
    assert_eq!(partial,json!(data(&g).forum));
    for _ in 0..2*DAY{next.step()}
    let settled=json!(data(&reload(&next)).forum);
    assert!(settled["open"].is_null());
    assert_eq!(settled["spent"],partial["spent"]);
    assert_eq!(settled["log"][0]["gains"][0],partial["open"]["gains"][0]);
    assert_eq!(settled["log"][0]["gains"].as_array().unwrap().len(),3);
}

#[test]
fn supplies_compete_with_trophies_and_never_repeat(){
    let mut g=world(741);
    let pack=|tick,revision,craft|Order::Pack{tick,item:0,revision,craft};
    assert!(!order(&mut g,pack(0,0,true)));
    for _ in 0..60*DAY{
        g.step();
        if data(&g).era.quest.cleared[0]>0{break}
    }
    g.speed=0;
    let tick=g.tick;
    let mut baseline=g.clone();
    assert!(order(&mut g,pack(tick,0,true)));
    assert!(!order(&mut g,pack(tick,0,true)));
    assert!(!order(&mut g,Order::Equip{tick,hero:0,item:0,revision:0,craft:true}));
    g=reload(&g);
    let mut active=false;
    for _ in 0..12*DAY{
        g.step();baseline.step();
        if data(&g).era.quest.party.is_none(){if active{break}continue}
        let party=json!(data(&g).era.quest.party);
        let bag=json!(data(&g).era.quest)["satchel"].clone();
        if !active && party["round"]==1{
            let other=json!(data(&baseline).era.quest.party);
            assert_eq!(other["members"],party["members"]);
            assert_eq!(other["last_hit"].as_u64().unwrap()+10,party["last_hit"]);
            assert_eq!(party["spent"],0);
            assert_eq!(bag["log"][0]["result"],json!([10,0,0,0]));
            let now=g.tick;
            assert!(!order(&mut g,pack(now,1,false)));
            g=reload(&g);
            let raw=json!(g);
            for (field,value) in [("armed",json!(0)),("revision",json!(0)),("used",json!([1])),("log",json!([]))]{
                let mut fake=raw.clone();
                fake["voyage"]["living"]["villages"]["society"]["era"]["quest"]["satchel"][field]=value;
                assert!(storage::decode(&serde_json::to_vec(&fake).unwrap()).is_err());
            }
            active=true;
        }
        if active{
            assert_eq!(bag["used"][0],1);
            assert_eq!(bag["log"].as_array().unwrap().len(),1);
        }
    }
    assert!(active);
    let saved=json!(data(&reload(&g)).era.quest);
    assert_eq!(saved["satchel"]["used"][0],1);
    assert!(saved["satchel"]["armed"].is_null());
}
