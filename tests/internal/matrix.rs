//! Black-box daily interventions. No network, no access to desktop saves.
use super::*;
use std::time::Instant;

pub(super) fn choose(g: &mut Game, policy: u32, seed: u32, day: u32) -> u32 {
    choose_with_patrol(g,policy,seed,day,true)
}
fn choose_with_patrol(g:&mut Game,policy:u32,seed:u32,day:u32,patrol:bool)->u32{
    let tick = g.tick;
    let dice = hash(seed ^ day.wrapping_mul(1039));
    let r = json!(data(g).requests);
    let mut commands = 0;
    if data(g).era.quest.party.is_none() && day % 4 == 1 {
        let state = json!(data(g).era.quest);
        let expected = state["signals"]["policy"].as_u64().unwrap_or(0) as usize;
        let choice = if policy == 1 {
            dice.rotate_right(11) as usize % 3
        } else {
            let hurt = data(g).heroes.iter().filter(|h| h.agent.hp < 60).count();
            let recent = state["signals"]["recent"].as_array().and_then(|rows|rows.last());
            if hurt >= 3 || recent.is_some_and(|x| x["harm"].as_u64().unwrap() >= 85) {2} else {1}
        };
        if choice != expected {
            commands += u32::from(order(g, Order::Counter{tick,serial:0,choice,expected}));
        }
    } else if policy == 2 && data(g).era.quest.party.is_some() {
        let state = json!(data(g).era.quest);
        let tell = &state["signals"]["active"];
        if let Some(id) = tell["id"].as_u64() {
            let expected = tell["choice"].as_u64().unwrap() as usize;
            let rule = data(g).maneuvers()[tell["topic"].as_u64().unwrap() as usize];
            let low = state["party"]["members"].as_array().unwrap().iter()
                .any(|i| data(g).heroes[i.as_u64().unwrap() as usize].agent.hp < 54);
            let choice = if low || rule[2] >= 6 && rule[4] < 10 {2} else {1};
            if expected != choice {
                commands += u32::from(order(g, Order::Counter{tick, serial:id as u32, choice, expected}));
            }
        }
    }
    let reports=if patrol{json!(data(g).rangers)}else{json!(null)};
    let notice=&reports["open"];
    if let Some(id)=notice["id"].as_u64(){
        let i=notice["topic"].as_u64().unwrap() as usize;
        let k=notice["home"].as_u64().unwrap() as usize;
        let [_,kind,_,item,qty,_,fee,..]=data(g).ranger_terms()[i];
        let v=g.voyage.as_ref().unwrap();
        let n=item as usize;
        let choice=if policy==1{(dice.rotate_left(9)%3) as usize}
            else if (kind>=5||notice["reading"].as_u64().unwrap()<60)
                &&v.ports[k].stock[n]>=[24,8,8,6][n]+qty {0}
            else if v.ledger.gold>=18+fee{1}else{2};
        if choice<2{
            commands+=u32::from(order(g,Order::Tend{tick,serial:id as u32,choice}));
        }
    }
    let school=json!(data(g).schoolhouse);
    let offer=&school["open"];
    if let Some(serial)=offer["serial"].as_u64(){
        let topic=offer["topic"].as_u64().unwrap() as usize;
        let other=data(g).courses(census(g))["rules"][topic][2].as_u64().unwrap() as usize;
        let port=offer["home"].as_u64().unwrap() as usize;
        let choice=if policy==1{(dice%3) as usize}else{
            let shops=json!(data(g).guild);
            let demand=|n|shops.as_array().unwrap().iter().any(|shop|shop["k"]==port&&shop["craft"]==n&&shop["open"]==true);
            if demand(topic){0}else if demand(other){1}else{
                let counts=census(g).labor_counts()[port];
                usize::from(counts[other/6]<counts[topic/6])
            }
        };
        if choice<2&&(policy==1||g.voyage.as_ref().unwrap().ledger.gold>=21){
            commands+=u32::from(order(g,Order::Scholarship{tick,serial:serial as u32,choice}));
        }
    }
    let missions=json!(data(g).missions);
    for (j,o) in missions["active"].as_array().unwrap().iter().enumerate(){
        let Some(serial)=o["id"].as_u64() else{continue};
        let s=data(g);
        let r=&s.era.relations[j];
        let v=g.voyage.as_ref().unwrap();
        let info=s.envoy_info(&v.ports);
        let h=info["sources"][j].as_u64();
        let n=o["topic"].as_u64().unwrap() as usize;
        let [_,_,item,qty,fee,aid,local,slots]:[u32;8]=serde_json::from_value(info["terms"][n].clone()).unwrap();
        let p=&v.ports[r.zone];
        let method=if policy==1{dice.wrapping_add(j as u32)%3}else if r.war>0&&r.standing+local as i32>=-2&&local>aid{
            1
        }else if h.is_some()&&(r.standing<0||p.stock[item as usize]<qty*4){
            0
        }else if v.ledger.gold>=fee+18&&(r.war>0||slots>0&&p.patients>1||p.cash<20){
            1
        }else{continue};
        if method==2||method==0&&h.is_none(){continue}
        let source=if method==1{5}else{h.unwrap() as usize};
        commands+=u32::from(order(g,Order::Negotiate{tick,serial:serial as u32,source}));
    }
    let questions=json!(data(g).questions);
    let q=&questions["open"];
    if let Some(serial)=q["serial"].as_u64().filter(|_|q["answer"].is_null()){
        let choice=if policy==1{(dice%3) as usize}else{
            let topic=q["topic"].as_u64().unwrap() as usize;
            let calls=data(g).question_rules()[topic];
            usize::from(matches!(calls[0],1|4)||calls[3]==8 && day%2==0)
        };
        if choice<2{commands+=u32::from(order(g,Order::Counsel{tick,serial:serial as u32,choice}));}
    }
    let forum = json!(data(g).forum);
    let motion=&forum["open"];
    if let Some(serial)=motion["id"].as_u64().filter(|_|motion["vote"].is_null()){
        let choice=if policy==1{dice as usize%3}else{
            let k=motion["k"].as_u64().unwrap() as usize;
            let v=g.voyage.as_ref().unwrap();
            let p=&v.ports[k];
            let l=v.living.as_ref().unwrap();
            let s=data(g);
            let proposal=s.proposal().unwrap();
            let plans=&proposal["plans"][motion["n"].as_u64().unwrap() as usize];
            let demand=|e:&serde_json::Value|match e.as_u64().unwrap() as usize{
                n @ 0..=3=>[28u32,14,14,10][n].saturating_sub(p.stock[n]) as i32,
                4=>(50-p.trust).clamp(0,6),
                5=>(100-l.towns[k].health).clamp(0,10),
                6=>4*p.patients.min(4) as i32,
                7=>2*(3-s.era.quest.scouting[k]) as i32,
                12=>if p.route||s.era.blockaded(k){0}else{30},
                19=>if s.fleet.iter().any(|f|f.from==k){5}else{0},
                _=>3
            };
            (0usize..2).max_by_key(|&a|2*demand(&plans[a][1])+demand(&plans[a][2])-plans[a][0].as_i64().unwrap() as i32).unwrap()
        };
        if choice<2 && (policy==1 || g.voyage.as_ref().unwrap().ledger.gold>=21){
            commands+=u32::from(order(g,Order::Vote{tick,serial:serial as u32,choice}));
        }
    }
    let mail = json!(data(g).mail);
    let pending = &mail["pending"];
    if let Some(id) = pending["serial"]
        .as_u64()
        .filter(|_| pending["reply"].is_null())
    {
        let serial = id as u32;
        let choices = if policy == 1 {
            vec![(dice % 4) as u8]
        } else {
            let v = g.voyage.as_ref().unwrap();
            let l = v.living.as_ref().unwrap();
            let offer = data(g)
                .dispatch_offer(&v.ports, &l.towns, census(g))
                .unwrap();
            let mut choices = vec![];
            if offer["current"][1] != 0 {
                choices.push(1)
            }
            if v.ledger.gold >= 18 && offer["current"][0] != 0 {
                choices.push(0)
            }
            choices
        };
        if choices.into_iter().any(|choice| {
            choice < 3
                && order(
                    g,
                    Order::Reply {
                        tick,
                        serial,
                        choice,
                    },
                )
        }) {
            commands += 1
        }
    }
    // Spend at most one recipe per dawn. Only use the public raid workshop's stock and prices.
    let q = &data(g).era.quest;
    if q.party.is_none() && !data(g).heroes.is_empty() {
        let a = json!(q)["armory"].clone();
        let owned = a["owned"].as_u64().unwrap_or(0);
        let revision = a["revision"].as_u64().unwrap_or(0) as u32;
        let info = data(g).armory_info();
        let slots = data(g).heroes.len();
        let start = if policy == 1 {
            dice as usize % 25
        } else {
            (day as usize % 5) * 5
        };
        for offset in 0..25 {
            let item = (start + offset) % 25;
            let k = item / 5;
            if owned & (1 << item) != 0
                || info["stock"][k].as_u64().unwrap() < info["cost"][item % 5].as_u64().unwrap()
            {
                continue;
            }
            let hero = if policy == 1 {
                dice as usize % slots
            } else {
                revision as usize % slots
            };
            commands += u32::from(order(
                g,
                Order::Equip {
                    tick,
                    hero,
                    item,
                    revision,
                    craft: true,
                },
            ));
            break;
        }
    }
    if day%3==0 && data(g).era.quest.party.is_none(){
        let s=data(g);
        let bag=json!(s.era.quest)["satchel"].clone();
        // Review the active slot every fifteen days, reuse stock before crafting.
        if !bag["armed"].is_null() && day%15==0 {
            let item=bag["armed"].as_u64().unwrap() as usize;
            let revision=bag["revision"].as_u64().unwrap() as u32;
            commands+=u32::from(order(g,Order::Pack{tick,item,revision,craft:false}));
        } else if bag["armed"].is_null(){
            let info=s.armory_info();
            let start=if policy==1 { dice as usize%30 } else {day as usize/3%30};
            for offset in 0..30 {
                let item=(start+offset)%30;
                let k=item/6;
                let reserve=if policy==2 && day<100{8}else{0};
                let stocked=bag["made"][item].as_u64().unwrap_or(0)>bag["used"][item].as_u64().unwrap_or(0);
                if stocked || info["stock"][k].as_u64().unwrap()>=info["provisions"][item%6].as_u64().unwrap()+reserve {
                    let revision=bag["revision"].as_u64().unwrap_or(0) as u32;
                    commands+=u32::from(order(g,Order::Pack{tick,item,revision,craft:!stocked}));
                    break
                }
            }
        }
    }
    // Build under normal stock constraints. Never issue management orders as observer.
    if policy != 0 && day <= 100 && day % 3 == 1 {
        for port in 0..5 {
            let craft = if policy == 1 {
                (hash(dice ^ (port as u32)) % 24) as usize
            } else {
                [20, 0, 12, 18, 6, 16][((day / 3) as usize + port) % 6]
            };
            let p = &g.voyage.as_ref().unwrap().ports[port];
            if policy == 1 || (p.stock[1] >= 7 && p.stock[3] >= 4) {
                commands += u32::from(order(
                    g,
                    Order::Guild {
                        tick,
                        port,
                        craft,
                        revision: 0,
                        open: true,
                    },
                ));
            }
        }
    }
    let a = &r["open"];
    if !a.is_null() {
        let serial = a["serial"].as_u64().unwrap() as u32;
        let accepted = a["accepted"] == true;
        let n = a["kind"].as_u64().unwrap();
        let route = if policy == 1 {
            dice % 4
        } else if !accepted {
            1
        } else {
            2
        };
        if route < 3 && request(g, serial, route as u8) {
            commands += 1
        } else if policy == 2
            && day == a["posted"].as_u64().unwrap() as u32 + 5
            && request(g, serial, 0)
        {
            commands += 1
        }
        if policy == 2 && n == 9 {
            if let Some((a, b)) = data(g)
                .ties
                .iter()
                .find(|e| e.peace <= tick && e.trust.iter().any(|x| *x <= -4))
                .map(|e| (e.a, e.b))
            {
                commands += u32::from(order(g, Order::Mediate { tick, a, b }));
            }
        }
    }
    if (12..=135).contains(&day) && day%4==0 && policy!=0 {
        for port in 0..5 {
            let p=&g.voyage.as_ref().unwrap().ports[port];
            let site=if policy==1{hash(dice ^ port as u32) as usize%32}
                else{[17,16,19,20,22,18,21,31][(day as usize/4+port)%8]};
            if policy==1 || (p.stock[1]>=9 && p.stock[3]>=5){
                commands+=u32::from(order(g,Order::Reserve{tick,port,site,mode:0,revision:0}));
            }
        }
    }
    if day % 5 == 0 && policy != 0 {
        let port = (dice / 13 % 5) as usize;
        let stance = if policy == 1 {
            (dice / 7 % 3) as usize
        } else {
            2
        };
        let choice = if policy == 1 {
            (dice / 37 % 3) as usize
        } else if g.voyage.as_ref().unwrap().ports[port].stock[0] < 14 {
            0
        } else {
            1
        };
        commands += u32::from(order(g, Order::Strategy { tick, stance }));
        commands += u32::from(order(
            g,
            Order::Mandate {
                tick,
                port,
                policy: choice,
            },
        ));
    }
    commands
}

#[test]
fn policy_matrix() {
    let extended = std::env::var("SW_MATRIX").unwrap_or_default();
    let days = match extended.as_str() {
        "long" => 180,
        "profile" => 90,
        "endurance" => 540,
        "generations" => 1800,
        "distance" => 9600,
        _ => 8,
    };
    for (seed, level) in [(741, 1), (19, 2), (49283, 0)] {
        for policy in 0..3 {
            if extended == "distance" && !matches!((seed, policy), (741, 2) | (19, 1) | (49283, 0)) {
                continue;
            }
            if extended == "profile" && (seed != 741 || policy != 0) {
                continue;
            }
            if matches!(extended.as_str(), "endurance" | "generations")
                && (seed != 741 || policy != 2)
            {
                continue;
            }
            let mut g = if extended == "distance" {
                crate::server::full_campaign(seed, level)
            } else {
                let mut base = world(seed);
                base.voyage.as_mut().unwrap().difficulty = level;
                base
            };
            g.speed = 0;
            assert!(order(
                &mut g,
                Order::Expand {
                    tick: 0,
                    active: true
                }
            ));
            let mut actions = 0;
            let mut food = 0u32;
            let mut exposed = 0;
            let mut samples = vec![];
            let mut durations = vec![];
            let mut peak = 0;
            let mut largest = 0;
            let mut restarts = 0;
            let mut topics = [0u32; 16];
            let mut fallbacks = 0u32;
            for d in 1..=days {
                let start = Instant::now();
                for _ in 0..DAY {
                    g.step()
                }
                durations.push(start.elapsed().as_micros() as u64);
                let book = json!(data(&g).mail);
                let letter = &book["pending"];
                if letter["posted"] == d {
                    topics[letter["n"].as_u64().unwrap() as usize] += 1;
                }
                if book["recent"]
                    .as_array()
                    .unwrap()
                    .last()
                    .is_some_and(|r| r["day"] == d && r["fallback"] == true)
                {
                    fallbacks += 1;
                }
                assert_eq!(g.tick, u64::from(d) * DAY);
                g.speed = 0;
                if policy != 0 {
                    actions += choose(&mut g, policy, seed, d)
                }
                let v = g.voyage.as_ref().unwrap();
                let l = v.living.as_ref().unwrap();
                // hungry is cumulative. Also keep the conservative count of
                // dawns since a settlement first missed a meal.
                food = l.towns.iter().map(|t| t.hungry).sum();
                exposed += l.towns.iter().filter(|t| t.hungry > 0).count();
                peak = peak.max(census(&g).living_count());
                if d % 15 == 0 || d == days {
                    let raw = serde_json::to_vec(&g).unwrap();
                    largest = largest.max(raw.len());
                    if extended=="distance" && d%300==0 {
                        assert!(v.guild.is_some() && v.journal.is_some() && v.ending.is_some());
                        samples.push(json!({"day":d,"gold":v.ledger.gold,"active":census(&g).living_count(),
                         "archived":data(&g).memorial.count,"bytes":raw.len(),"delivered":data(&g).delivered}));
                    }
                    let mut loaded = storage::decode(&raw)
                        .unwrap_or_else(|_| panic!("bad save {seed} policy {policy} day {d}"));
                    let mut control = g.clone();
                    for _ in 0..120 {
                        loaded.step();
                        control.step()
                    }
                    assert!(
                        serde_json::to_vec(&loaded).unwrap()
                            == serde_json::to_vec(&control).unwrap(),
                        "restart mismatch {seed} policy {policy} day {d}"
                    );
                    g = storage::decode(&raw).unwrap();
                    restarts += 1;
                }
            }
            durations.sort_unstable();
            let s = data(&g);
            let r = json!(s.requests);
            let defaults = json!(s.mutual)["accounts"]
                .as_array()
                .unwrap()
                .iter()
                .map(|a| a["defaults"].as_u64().unwrap())
                .sum::<u64>();
            let v = g.voyage.as_ref().unwrap();
            let completed = r["serial"].as_u64().unwrap()
                - r["expired"].as_u64().unwrap()
                - u64::from(!r["open"].is_null());
            let checksum = serde_json::to_vec(&g)
                .unwrap()
                .iter()
                .fold(0u64, |x, &y| x.wrapping_mul(31).wrapping_add(u64::from(y)));
            let shops = json!(s.guild);
            let sum = |field: &str| {
                shops
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|b| b[field].as_u64().unwrap())
                    .sum::<u64>()
            };
            let shifts = sum("shifts");
            let wages = sum("wages");
            assert!((shifts..=2 * shifts).contains(&wages));
            if policy == 0 {
                assert!(s.guild.is_empty())
            }
            if days >= 180 && policy != 0 {
                assert!(shifts > 0)
            }
            let carrier_pay: u64 = s.mutual.accounts.iter().map(|a| u64::from(a.payroll)).sum();
            assert!(carrier_pay <= wages);
            let mail = json!(s.mail);
            assert_eq!(
                topics.iter().sum::<u32>() as u64,
                mail["serial"].as_u64().unwrap()
            );
            let pieces = json!(s.era.quest)["armory"]["owned"]
                .as_u64()
                .unwrap_or(0)
                .count_ones();
            if policy == 0 {
                assert_eq!(pieces, 0)
            } else if days >= 180 {
                assert!(pieces > 0)
            }
            let stores=json!(s.stores);
            let stock_sum=|key:&str|stores.as_array().unwrap().iter().map(|b|b[key].as_u64().unwrap()).sum::<u64>();
            let reserve=json!({"sites":s.stores.len(),"made":stock_sum("made"),"gifts":stock_sum("gifts"),"released":stock_sum("used"),
                "types":stores.as_array().unwrap().iter().map(|b|[b["site"].as_u64().unwrap(),b["used"].as_u64().unwrap()]).collect::<Vec<_>>()});
            let mut incidents=json!(s.incidents);
            incidents.as_object_mut().unwrap().remove("recent");
            let mut questions=json!(s.questions);
            questions.as_object_mut().unwrap().retain(|k,_|k!="open"&&k!="log");
            let mut forum=json!(s.forum);
            forum.as_object_mut().unwrap().retain(|k,_|k!="open" && k!="log");
            let mut bag=json!(s.era.quest)["satchel"].clone();
            if let Some(row)=bag.as_object_mut(){row.remove("log");}
            let mut missions=json!(s.missions);
            missions.as_object_mut().unwrap().remove("recent");
            let mut summary = json!({"missions":missions,"questions":questions,"satchel":bag,"forum":forum,"incidents":incidents,"reserve":reserve,"pieces":pieces,"topics":topics,"fallbacks":fallbacks,"letters":mail["serial"],"funded":mail["paid"],"supplied":mail["supplied"],"lapsed":mail["expired"],"declined":mail["declined"],"carrierPay":carrier_pay,"shops":s.guild.len(),"shifts":shifts,"wages":wages,"seed":seed,"difficulty":level,"policy":(["observe","random","planner"][policy as usize]),
                "days":days,"restarts":restarts,"actions":actions,"peak":peak,"alive":census(&g).living_count(),"history":s.citizens.len(),"archived":s.memorial.count,
                "hungryPortDays":food,"exposedPortDays":exposed,"deliveries":s.delivered,"bosses":s.era.quest.bosses.iter().sum::<u32>(),"defaults":defaults,
                "posted":r["serial"],"completed":completed,"awards":v.achievements(),"maxSave":largest,
                "stepLoopUs":durations.iter().sum::<u64>(),"dayP95Us":durations[(days as usize*95+99)/100-1],"fingerprint":format!("{checksum:016x}")});
            let mut signals=json!(s.era.quest)["signals"].clone();
            if let Some(x)=signals.as_object_mut(){x.remove("recent");}
            if extended=="distance"{
                assert_eq!(samples.len(),32);
                summary["campaign"]=json!(samples);
            }
            summary["signals"]=signals;
            summary["schoolhouse"]=json!(s.schoolhouse);
            summary["rangers"]=json!(s.rangers);
            summary["rangers"].as_object_mut().unwrap().remove("recent");
            println!("MATRIX {summary}");
            if days >= 1200 {
                assert!(s.memorial.count >= 3200 && s.citizens.len() < 3200);
                assert!(v.achievements().contains(&"THREE_GENERATIONS"));
            }
            if days >= 180 {
                assert!(
                    v.ending.is_some() && s.delivered >= 150 && peak >= 500 && largest < 6_000_000
                );
                assert!(exposed <= days as usize / 10 && food <= days / 10);
                assert!(census(&g).living_count() >= 500);
                if policy > 0 {
                    assert!(completed > 0);
                }
            }
        }
    }
}

// Instrument daily specialist capacity under the same expansion policy as the release matrix.
// Unfinished buildings do not contribute operational shop-days.
#[test]
fn staffing_profile() {
    let mut g = world(741);
    assert!(order(
        &mut g,
        Order::Expand {
            tick: 0,
            active: true
        }
    ));
    let mut counts = [0u32; 8];
    let mut trades = [[0u32; 8]; 24];
    let mut low_funds = 0u32;
    let mut reserve = 0u32;
    let mut used = 0u32;
    let mut shifts = 0u64;
    let mut pay = 0u64;
    for d in 1..=180 {
        for _ in 0..DAY {
            g.step();
        }
        g.speed = 0;
        choose(&mut g, 2, 741, d);
        let s = data(&g);
        let shops = json!(s.guild);
        let fund = json!(s.mutual);
        let backed: u32 = s.mutual.accounts.iter().map(|a| a.payroll).sum();
        reserve = fund["reserve"].as_u64().unwrap() as u32;
        low_funds += g
            .voyage
            .as_ref()
            .unwrap()
            .ports
            .iter()
            .filter(|p| p.cash <= 18)
            .count() as u32;
        shifts = 0;
        pay = 0;
        for b in shops.as_array().unwrap() {
            let n = b["craft"].as_u64().unwrap() as usize;
            let status = b["status"].as_u64().unwrap() as usize;
            counts[status] += 1;
            trades[n][status] += 1;
            if status != 0 {
                used += 1;
            }
            shifts += b["shifts"].as_u64().unwrap();
            pay += b["wages"].as_u64().unwrap();
        }
        if d % 30 == 0 {
            let v = g.voyage.as_ref().unwrap();
            println!(
                "CAPACITY {}",
                json!({"day":d,"shops":s.guild.len(),"carrierPay":backed,"portFunds":v.ports.iter().map(|p|p.cash).collect::<Vec<_>>(),"companies":s.companies.iter().map(|b|b.funds).collect::<Vec<_>>(),"reserve":reserve,"lowFunds":low_funds,"shifts":shifts,"pay":pay,"days":counts,"live":used})
            );
        }
    }
    for (n, row) in trades.iter().enumerate() {
        if row.iter().any(|&x| x != 0) {
            println!("TRADE {n} {:?}", row);
        }
    }
    assert_eq!(u64::from(counts[5]), shifts);
    assert_eq!(used, counts[1..].iter().sum::<u32>());
    assert!((shifts..=2 * shifts).contains(&pay));
    assert!(reserve <= 500_000_000);
}

// Four public-works plans. No direct edits to stock, time, health or weather.
// Rotate the first plot between ports to avoid starving the last design.
#[test]
fn public_works_campaign() {
    let long = std::env::var("SW_MATRIX").as_deref() == Ok("long");
    let mut uses = [0u32;32];
    let mut built = [0u32;32];
    for (group, seed) in [741, 19, 49283, 741].into_iter().enumerate() {
        let mut g = world(seed);
        assert!(order(&mut g, Order::Expand{tick:0,active:true}));
        let mut next = [0usize;5];
        let days = if long {180} else {6};
        for day in 0..days {
            g.speed = 0;
            let tick = g.tick;
            for (port, n) in next.iter_mut().enumerate() {
                if *n == 8 {continue}
                let site = 8*group+(*n+port*3)%8;
                if order(&mut g,Order::Reserve{tick,port,site,revision:0,mode:0}) {
                    built[site]+=1;
                    *n+=1;
                }
            }
            for _ in 0..DAY {g.step()}
            if (day+1)%30==0 || day+1==days {g=reload(&g)}
        }
        let s=data(&g);
        let stock=json!(s.stores);
        for b in stock.as_array().unwrap() {
            uses[b["site"].as_u64().unwrap() as usize]+=b["used"].as_u64().unwrap() as u32;
        }
        let l=g.voyage.as_ref().unwrap().living.as_ref().unwrap();
        let hunger=l.towns.iter().map(|t|t.hungry).sum::<u32>();
        let range=8*group..8*(group+1);
        println!("WORKS {}",json!({"seed":seed,"group":group,"days":days,"built":&built[range.clone()],
            "used":&uses[range],"hungryPortDays":hunger,"alive":census(&g).living_count(),
            "relief":json!(s.incidents)["deployments"]}));
        if long {
            assert!(hunger<=18 && census(&g).living_count()>=500);
        }
    }
    assert!(built.iter().sum::<u32>()>=12);
    if long {assert!(built.iter().all(|&n|n>0))}
}

// At each departure point branch the real save. Use earned materials, try
// each still-unseen supply and restore the untouched baseline afterwards.
// Branches are independent counterfactuals, not a claim of 30 uses in one run.
#[test]
fn alternate_loadouts() {
    let long = std::env::var("SW_MATRIX").as_deref() == Ok("long");
    let days = if long { 240 } else { 60 };
    let mut hits = [0u32; 30];
    let mut tries = [0u32; 30];
    let mut first = [0u32; 30];
    let mut wins = [false; 30];
    let mut use_day = [0u64; 30];
    let mut rescue_cost = None;
    let mut seen = 0;
    for (seed, difficulty) in [(741, 1), (19, 2), (49283, 0)] {
        if !long && seed != 741 {
            continue;
        }
        let mut g = world(seed);
        g.voyage.as_mut().unwrap().difficulty = difficulty;

        for _ in 0..days * DAY {
            let tick = g.tick;
            if tick % 60 != 59 || data(&g).era.quest.party.is_some() {
                g.step();
                continue;
            }
            let q = &data(&g).era.quest;
            let battles = q.cleared.iter().chain(&q.bosses).sum::<u32>();
            if battles == 0 {
                g.step();
                continue;
            }
            let mut branch = g.clone();
            g.step();
            if data(&g).era.quest.party.is_none() {
                continue;
            }
            seen += 1;
            branch.speed = 0;
            let info = data(&branch).armory_info();
            let opponent = json!(data(&g).era.quest.party);
            let boss = opponent["boss"] == true;
            let k = opponent["k"].as_u64().unwrap() as usize;
            for item in 0usize..30 {
                if hits[item] > 0
                    || info["stock"][item / 6].as_u64().unwrap()
                        < info["provisions"][item % 6].as_u64().unwrap()
                {
                    continue;
                }
                if item % 6 == 4 && (!boss || k != item / 6) {
                    continue;
                }
                if !boss && matches!(item, 1 | 5 | 11 | 14 | 15 | 17 | 26 | 27 | 28) {
                    continue;
                }
                let stance = match item {
                    2 => 1,
                    9 | 13 => 2,
                    25 => 0,
                    _ => (seen + item) % 3,
                };
                let mut t = branch.clone();
                if stance != 0 {
                    assert!(order(&mut t, Order::Strategy { tick, stance }));
                }
                assert!(order(
                    &mut t,
                    Order::Pack {
                        tick,
                        item,
                        revision: 0,
                        craft: true
                    }
                ));
                tries[item] += 1;
                let mut rescue = 0;
                let gold = t.voyage.as_ref().unwrap().ledger.gold;
                let herbs = t.voyage.as_ref().unwrap().ledger.herb;
                // Rescue needs shared herbs, not warehouse stock. Pay the
                // current market quote through the same trade as the player.
                if item == 20 {
                    let v = t.voyage.as_mut().unwrap();
                    for _ in v.ledger.herb..2 {
                        let mut ports = [0, 1, 2, 3, 4];
                        ports.sort_by_key(|&k| v.ports[k].prices()[2] + 3*u32::from(!v.ports[k].route));
                        if !ports.into_iter().any(|k| {
                            let price = v.ports[k].prices()[2] + 3*u32::from(!v.ports[k].route);
                            (0..3).any(|i|v.trade(k,2,i,price))
                        }) {break}
                    }
                }
                let cash=&t.voyage.as_ref().unwrap().ledger;
                let quote=(cash.herb-herbs,gold-cash.gold);
                for _ in 0..=3 * DAY {
                    t.step();
                    let party = &data(&t).era.quest.party;
                    if party.is_none() {
                        break;
                    }
                    if item == 20 && t.tick % 5 == 0 {
                        let p = json!(party);
                        let round = p["round"].as_u64().unwrap() as u32;
                        if round > rescue {
                            rescue = round;
                            let tick = t.tick;
                            t.speed = 0;
                            let started = p["started"].as_u64().unwrap();
                            order(
                                &mut t,
                                Order::AidTeam {
                                    tick,
                                    started,
                                    round,
                                    retreat: false,
                                },
                            );
                        }
                    }
                }
                let result = json!(data(&t).era.quest);
                assert!(result["party"].is_null());
                let bag = &result["satchel"];
                if bag["used"][item] == 1 {
                    let dose = &bag["log"][0];
                    hits[item] = dose["round"].as_u64().unwrap() as u32;
                    first[item] = seed;
                    use_day[item] = dose["day"].as_u64().unwrap();
                    assert!(dose["result"].as_array().unwrap().iter().any(|x|x.as_u64().unwrap()>0));
                    if item==20{rescue_cost=Some(quote)}
                    let battles = result["log"].as_array().unwrap();
                    wins[item] = battles.last().unwrap()[2] != 0;
                    assert!(hits[item] > 0 && dose["item"] == item && dose["k"] == k);
                    assert_eq!(json!(data(&reload(&t)).era.quest),result);
                } else {
                    assert_eq!(bag["armed"], item);
                    assert!(bag["log"].as_array().unwrap().is_empty());
                }
            }
            if (!long && hits[0]>0) || hits.iter().all(|&r| r > 0) {
                break;
            }
        }
        assert!(json!(data(&g).era.quest)["satchel"].is_null());
        if hits.iter().all(|&r| r > 0) {
            break;
        }
    }
    println!(
        "LOADOUT {}",
        json!({"dayLimit":days,"day":use_day,"vinePurchase":rescue_cost,"opportunities":seen,"tries":tries,"round":hits,"firstSeed":first,"won":wins})
    );
    assert!(hits[0] > 0);
    if long {
        assert!(hits.iter().all(|&n| n > 0));
    }
}

// Four independent campaigns. Normal inventories, real workshops and tooling orders.
// First project varies by port so every craft can compete for virgin plots.
#[test]
fn specialist_tools(){
    let long=std::env::var("SW_MATRIX").as_deref()==Ok("long");
    let days=if long {180} else {12};
    for (group,seed) in [741,19,49283,741].into_iter().enumerate(){
        let mut g=world(seed);
        assert!(order(&mut g,Order::Expand{tick:0,active:true}));
        let mut next=[0usize;5];
        let mut crafted=[0u32;6];
        let mut used=[0u32;6];
        let mut gain=[0u32;6];
        let mut built=[0u32;6];
        for day in 0..days {
            g.speed=0;
            let tick=g.tick;
            for (port,n) in next.iter_mut().enumerate(){
                if *n==6{continue}
                let slot=(*n+port)%6;
                let craft=group*6+slot;
                if order(&mut g,Order::Guild{tick,port,craft,revision:0,open:true}){
                    built[slot]+=1;
                    *n+=1;
                }
            }
            let guild=json!(data(&g).guild);
            for b in guild.as_array().unwrap(){
                let craft=b["craft"].as_u64().unwrap() as usize;
                let port=b["k"].as_u64().unwrap() as usize;
                let batches=b["tool"]["batches"].as_u64().unwrap_or(0) as u32;
                if b["status"]==0 || b["tool"]["used"].as_u64().unwrap_or(0)<u64::from(6*batches){continue}
                let cmd=||Order::Fit{tick,port,craft,revision:1,batches};
                if order(&mut g,cmd()){
                    assert!(!order(&mut g,cmd()));
                    crafted[craft%6]+=1;
                }
            }
            for _ in 0..DAY {g.step()}
            if (day+1)%15==0 || day+1==days{g=reload(&g)}
        }
        let mut fitted=[0u32;6];
        for b in json!(data(&g).guild).as_array().unwrap(){
            let slot=b["craft"].as_u64().unwrap() as usize%6;
            fitted[slot]+=b["tool"]["batches"].as_u64().unwrap_or(0) as u32;
            used[slot]+=b["tool"]["used"].as_u64().unwrap_or(0) as u32;
            gain[slot]+=b["tool"]["gain"].as_u64().unwrap_or(0) as u32;
        }
        let hunger=g.voyage.as_ref().unwrap().living.as_ref().unwrap().towns.iter().map(|t|t.hungry).sum::<u32>();
        assert_eq!(fitted,crafted);
        println!("KITS {}",json!({"group":group,"seed":seed,"days":days,"built":built,"crafted":crafted,"used":used,"gain":gain,"hungryPortDays":hunger,"alive":census(&g).living_count()}));
        if long{assert!(hunger<=18 && census(&g).living_count()>=500);}
    }
}

#[test]
fn neighbor_dialogues(){
    let long=std::env::var("SW_MATRIX").as_deref()==Ok("long");
    let mut forks=[[0u32;2];24];
    let mut changed=[0u32;24];
    let mut elapsed=[0u32;24];
    let mut examples=vec![json!(null);24];
    for seed in [741,19,49283]{
        let mut g=world(seed);
        let days=if long{180}else{12};
        assert!(order(&mut g,Order::Expand{tick:0,active:true}));
        let mut fired=0;
        for day in 1..=days{
            for _ in 0..DAY{g.step()}
            g.speed=0;
            let book=json!(data(&g).questions);
            let now=&book["open"];
            if now["day"]!=day {continue}
            let topic=now["topic"].as_u64().unwrap() as usize;
            let serial=now["serial"].as_u64().unwrap() as u32;
            let tick=g.tick;
            if forks[topic][0]>0 && changed[topic]>0 {continue}
            let mut paths=vec![];
            let cmd=|choice|Order::Counsel{tick,serial,choice};
            let mut denied=g.clone();
            assert!(order(&mut denied,Order::Govern{tick,mode:0}));
            assert!(!order(&mut denied,cmd(0)));
            assert!(order(&mut denied,Order::Govern{tick,mode:1}));
            assert!(!order(&mut denied,cmd(2)));
            assert!(!order(&mut denied,Order::Counsel{tick:tick-1,serial,choice:0}));
            assert!(!order(&mut denied,Order::Counsel{tick,serial:serial+1,choice:0}));
            assert!(order(&mut denied,cmd(0)));
            for choice in 0..2 {
                let mut branch=g.clone();
                let before=json!(branch.voyage.as_ref().unwrap().ledger);
                assert!(order(&mut branch,cmd(choice)));
                assert_eq!(before,json!(branch.voyage.as_ref().unwrap().ledger));
                assert!(!order(&mut branch,cmd(1-choice)));
                branch=reload(&branch);
                for _ in 0..DAY*3{branch.step()}
                let branch=reload(&branch);
                let receipt=json!(data(&branch).questions);
                let receipt=receipt["log"].as_array().unwrap().last().unwrap();
                assert_eq!(receipt["serial"],serial);
                assert_eq!(receipt["answer"],json!([choice,day as usize]));
                if receipt["left"]==false{
                    assert_eq!(receipt["follow"].as_array().unwrap().len(),3);
                    forks[topic][choice]=1;
                    let actual:Vec<_>=receipt["follow"].as_array().unwrap().iter()
                        .map(|row|(row[0].as_u64().unwrap(),row[1].as_bool().unwrap())).collect();
                    paths.push(actual);
                }
            }
            elapsed[topic]+=1;
            if paths.len()==2 && paths[0]!=paths[1]{
                changed[topic]+=1;
                examples[topic]=json!({"seed":seed,"day":day,"person":now["person"],"paths":paths});
            }
            fired+=1;
        }
        let book=json!(data(&g).questions);
        println!("COUNSEL {}",json!({"seed":seed,"days":days,"forked":fired,"attempts":elapsed,"different":changed,"examples":examples,"offered":book["offered"],"branches":forks}));
        assert_eq!(book["answers"],json!([0,0]));
        assert_eq!(json!(g),json!(reload(&g)));
    }
    if long{
        assert!(forks.iter().all(|x|*x==[1,1]),"{forks:?}");
        assert!(changed.iter().all(|&n|n>0),"{changed:?}");
    }
}

#[test]
fn envoy_branches(){
    let long=std::env::var("SW_MATRIX").as_deref()==Ok("long");
    let days=if long{180}else{12};
    let mut samples=vec![json!(null);24];
    for seed in [741,19,49283]{
        let mut g=world(seed);
        assert!(order(&mut g,Order::Expand{tick:0,active:true}));
        for day in 1..=days{
            for _ in 0..DAY{g.step()}
            g.speed=0;
            let tick=g.tick;
            let s=data(&g);
            let v=g.voyage.as_ref().unwrap();
            let book=json!(s.missions);
            let rules=s.envoy_info(&v.ports);
            for (j,o) in book["active"].as_array().unwrap().iter().enumerate(){
                let Some(h)=rules["sources"][j].as_u64().map(|n|n as usize) else{continue};
                let topic=o["topic"].as_u64().unwrap() as usize;
                if !samples[topic].is_null(){continue}
                let plan:[u32;8]=serde_json::from_value(rules["terms"][topic].clone()).unwrap();
                let [phase,_,cargo,qty,fee,shipping,cash,slots]=plan;
                if v.ledger.gold<fee{continue}
                let n=cargo as usize;
                let k=o["zone"].as_u64().unwrap() as usize;
                let r=&s.era.relations[j];
                let serial=o["id"].as_u64().unwrap() as u32;
                let cmd=|source|Order::Negotiate{tick,serial,source};
                let mut bad=g.clone();
                assert!(!order(&mut bad,cmd(6)));
                assert!(!order(&mut bad,cmd(k)));
                assert!(!order(&mut bad,Order::Negotiate{tick:tick-1,serial,source:h}));
                assert!(!order(&mut bad,Order::Negotiate{tick,serial:0,source:5}));
                if r.war>0&&v.ledger.gold>=4{
                    let mut summit=g.clone();
                    assert!(order(&mut summit,Order::Summit{tick,pair:j}));
                    assert!(!order(&mut summit,cmd(h)));
                    assert!(json!(data(&reload(&summit)).missions)["active"][j].is_null());
                }
                let port=&mut bad.voyage.as_mut().unwrap().ports[h];
                port.route=false;
                assert!(!order(&mut bad,cmd(h)));
                let w=bad.voyage.as_mut().unwrap();
                w.ports[h].route=true;
                w.ports[h].stock[n]=rules["floor"][n].as_u64().unwrap() as u32+qty-1;
                w.ledger.gold=fee-1;
                let before=json!(bad.voyage);
                assert!(!order(&mut bad,cmd(h)));
                assert!(!order(&mut bad,cmd(5)));
                assert_eq!(before,json!(bad.voyage));
                for mode in [0,1]{
                    let mut bad=g.clone();
                    assert!(order(&mut bad,Order::Govern{tick,mode}));
                    assert!(!order(&mut bad,cmd(5)));
                }
                let mut paths=vec![];
                for source in [h,5]{
                    let local=source==5;
                    let mut branch=g.clone();
                    assert!(order(&mut branch,cmd(source)));
                    assert!(!order(&mut branch,cmd(h)));
                    assert!(!order(&mut branch,cmd(5)));
                    let after=reload(&branch);
                    let w=after.voyage.as_ref().unwrap();
                    let result=data(&after);
                    let b=json!(result.missions);
                    let receipt=&b["recent"][0];
                    let amount=if local{0}else{qty};
                    let price=if local{fee}else{0};
                    let care=if local{slots.min(v.ports[k].patients)}else{0};
                    assert_eq!(w.ledger.gold+price,v.ledger.gold);
                    assert_eq!(w.ports[k].cash,v.ports[k].cash+price);
                    assert_eq!(w.ports[k].stock[n],v.ports[k].stock[n]+amount);
                    assert_eq!(w.ports[h].stock[n]+amount,v.ports[h].stock[n]);
                    assert_eq!(w.ports[k].patients+care,v.ports[k].patients);
                    assert_eq!(receipt["treated"],care);
                    assert_eq!(receipt["trust"],w.ports[k].trust.abs_diff(v.ports[k].trust));
                    assert_eq!(receipt["offer"],*o);
                    assert!(b["active"][j].is_null());
                    let moved=(r.standing+if local{cash}else{shipping} as i32).min(8);
                    let peace=phase==0&&moved>=-2;
                    let rel=&result.era.relations[j];
                    assert_eq!(rel.standing,if peace{1}else{moved});
                    assert_eq!(rel.truce,if peace{8}else{r.truce});
                    assert_eq!(rel.war,if peace{0}else{r.war});
                    assert_eq!(s.era.control,result.era.control);
                    paths.push(receipt.clone());
                }
                samples[topic]=json!({"seed":seed,"day":day,"terms":plan,"paths":paths});
            }
        }
        let b=json!(data(&reload(&g)).missions);
        println!("ENVOYS {}",json!({"seed":seed,"days":days,"offered":b["offered"],"expired":b["lapsed"],"samples":samples}));
    }
    assert!(samples.iter().any(|x|!x.is_null()));
    if long{
        assert!(samples.iter().all(|x|!x.is_null()),"{:?}",samples.iter().map(|x|x.is_null()).collect::<Vec<_>>());
        assert!(samples.iter().any(|x|x["paths"][0]["peace"]!=x["paths"][1]["peace"]));
    }
}

#[test]
fn envoy_repeated_orders(){
    let mut g=world(741);
    for _ in 0..45{
        for _ in 0..DAY{g.step()}
        g.speed=0;
        let tick=g.tick;
        let offers=json!(data(&g).missions);
        for (j,o) in offers["active"].as_array().unwrap().iter().enumerate(){
            if let Some(id)=o["id"].as_u64(){
                let ports=&g.voyage.as_ref().unwrap().ports;
                let h=data(&g).envoy_info(ports)["sources"][j].as_u64().unwrap_or(5);
                order(&mut g,Order::Negotiate{tick,serial:id as u32,source:h as usize});
            }
        }
        g=reload(&g);
    }
    let b=json!(data(&g).missions);
    assert_eq!(b["recent"].as_array().unwrap().len(),12);
    let mut raw=json!(g);
    let b=&mut raw["voyage"]["living"]["villages"]["society"]["missions"];
    b["recent"][0]["after"]=json!(9);
    assert!(storage::decode(&serde_json::to_vec(&raw).unwrap()).is_err());
}

#[test]
fn pupil_paths(){
    let long=std::env::var("SW_MATRIX").as_deref()==Ok("long");
    let days=if long{180}else{38};
    let mut samples=vec![json!(null);24];
    for seed in [741,19,49283]{
        let mut g=world(seed);
        assert!(order(&mut g,Order::Expand{tick:0,active:true}));
        for day in 1..=days{
            for _ in 0..DAY{g.step()}
            g.speed=0;
            let s=data(&g);
            let b=json!(s.schoolhouse);
            let o=&b["open"];
            if o["day"]!=day{continue}
            let topic=o["topic"].as_u64().unwrap() as usize;
            if !samples[topic].is_null(){continue}
            let serial=o["serial"].as_u64().unwrap() as u32;
            let id=o["person"].as_u64().unwrap() as u32;
            let i=s.memorial.index(id).unwrap();
            let r=&census(&g).residents[i];
            let age=r.age;
            let k=r.home;
            let rules=s.courses(census(&g));
            let rule=&rules["rules"][topic];
            let other=rule[2].as_u64().unwrap() as usize;
            assert_ne!(other/6,topic/6);
            let tick=g.tick;
            let cmd=|choice|Order::Scholarship{tick,serial,choice};
            let school=||Order::School{tick,student:i,trade:topic/6};
            let mut control=g.clone();
            assert!(!order(&mut control,cmd(2)));
            assert!(!order(&mut control,Order::Scholarship{tick:tick-1,serial,choice:0}));
            assert!(!order(&mut control,Order::Scholarship{tick,serial:0,choice:0}));
            assert!(order(&mut control,school()));
            assert!(!order(&mut control,cmd(0)));
            assert!(json!(data(&reload(&control)).schoolhouse)["open"].is_null());
            for mode in [0,1]{
                let mut denied=g.clone();
                assert!(order(&mut denied,Order::Govern{tick,mode}));
                assert!(!order(&mut denied,cmd(0)));
            }
            let mut paths=vec![];
            for choice in 0..2{
                let mut branch=g.clone();
                let v=branch.voyage.as_ref().unwrap();
                let (gold,balance)=(v.ledger.gold,v.ports[k].cash);
                let fee=2+choice as u32;
                let mut low=g.clone();
                low.voyage.as_mut().unwrap().ledger.gold=fee-1;
                assert!(!order(&mut low,cmd(choice)));
                assert_eq!(low.voyage.as_ref().unwrap().ledger.gold,fee-1);
                assert!(order(&mut branch,cmd(choice)));
                assert!(!order(&mut branch,cmd(1-choice)));
                assert!(!order(&mut branch,school()));
                branch=reload(&branch);
                let v=branch.voyage.as_ref().unwrap();
                assert_eq!((v.ledger.gold+fee,v.ports[k].cash),(gold,balance+fee));
                let craft=if choice==0{topic}else{other};
                for _ in age..18{
                    let idx=data(&branch).memorial.index(id).unwrap();
                    assert_eq!(census(&branch).residents[idx].experience,0);
                    assert!(!data(&branch).preference(idx,craft));
                    for _ in 0..DAY{branch.step()}
                }
                let done=reload(&branch);
                let finished=data(&done);
                let j=finished.memorial.index(id).unwrap();
                let adult=&census(&done).residents[j];
                let book=json!(finished.citizens[j].book);
                assert!(adult.age==18&&adult.child.is_none()&&adult.experience>0);
                assert!(finished.preference(j,craft));
                assert_eq!(adult.job,craft/6);
                assert_eq!(book["study"]["offer"],*o);
                assert_eq!(book["study"]["choice"],choice);
                assert_eq!(book["honors"],(18-age).min(8));
                paths.push(json!({"craft":craft,"job":adult.job,"bonus":book["honors"],"fee":fee}));
            }
            samples[topic]=json!({"seed":seed,"offer":o,"rule":rule,"paths":paths});
        }
        let b=json!(data(&reload(&g)).schoolhouse);
        println!("PUPILS {}",json!({"seed":seed,"days":days,"offered":b["offered"],"samples":samples}));
    }
    assert!(samples.iter().any(|x|!x.is_null()));
    if long{assert!(samples.iter().all(|x|!x.is_null()),"{:?}",samples.iter().map(|x|x.is_null()).collect::<Vec<_>>());}
}

#[test]
fn pupil_first_wage_has_a_real_payer(){
    let mut g=world(741);
    assert!(order(&mut g,Order::Expand{tick:0,active:true}));
    for day in 1..=75{
        for _ in 0..DAY{g.step()}
        let b=json!(data(&g).schoolhouse);
        let o=&b["open"];
        if o["topic"]!=0 {continue}
        g.speed=0;
        let tick=g.tick;
        let k=o["home"].as_u64().unwrap() as usize;
        let id=o["person"].as_u64().unwrap() as u32;
        let age=o["age"].as_u64().unwrap() as u32;
        let serial=o["serial"].as_u64().unwrap() as u32;
        assert!(order(&mut g,Order::Scholarship{tick,serial,choice:0}));
        for _ in 0..(18-age) as u64*DAY{g.step()}
        g.speed=0;
        let tick=g.tick;
        let v=g.voyage.as_mut().unwrap();
        v.ports[k].stock=[40,40,40,40,0];
        assert!(order(&mut g,Order::Guild{tick,port:k,craft:0,revision:0,open:true}));
        for _ in 0..2*DAY{g.step()}
        let v=g.voyage.as_mut().unwrap();
        let l=v.living.as_mut().unwrap();
        let c=l.villages.as_mut().unwrap();
        let mut s=c.society.take().unwrap();
        let i=s.memorial.index(id).unwrap();
        assert_eq!(c.residents[i].home,k);
        assert!(s.preference(i,0));
        // Prepare demand and input only. The game must choose the employee and fund the shift.
        let d=s.era.day;
        assert_eq!(json!(s.schoolhouse)["placed"],0);
        assert!(c.residents.iter().any(|r|!r.dead&&r.home==k&&r.age>=18&&r.age<64&&r.job==0&&r.experience>c.residents[i].experience));
        let prior=s.citizens[i].purse;
        v.ports[k].stock=[1,40,40,40,0];
        v.ports[k].cash=40;
        s.shifts(c,&mut l.towns,&mut v.ports);
        assert_eq!(s.citizens[i].purse,prior+1);
        assert_eq!(json!(s.guild)[0]["worker"],id);
        assert_eq!(json!(s.citizens[i].book)["study"]["first"],json!([d,k,1]));
        assert_eq!(v.ports[k].cash,39);
        s.shifts(c,&mut l.towns,&mut v.ports);
        assert_eq!(v.ports[k].cash,39);
        c.society=Some(s);
        let g=reload(&g);
        assert_eq!(json!(data(&g).schoolhouse)["placed"],1);
        for (field,bad) in [("choice",json!(1)),("first",json!([day,k,1])),("started",json!(day+3))]{
            let mut doc=json!(g);
            doc["voyage"]["living"]["villages"]["society"]["citizens"][i]["book"]["study"][field]=bad;
            assert!(storage::decode(&serde_json::to_vec(&doc).unwrap()).is_err());
        }
        return
    }
    panic!("No smokehouse applicant");
}

#[test]
fn ranger_paths(){
 let long=std::env::var("SW_MATRIX").as_deref()==Ok("long");
 let days=if long{180}else{15};
 let mut cases=vec![json!(null);24];
 for seed in [741,19,49283]{
    let mut g=world(seed);
    assert!(order(&mut g,Order::Expand{tick:0,active:true}));
    for day in 1..=days{
       for _ in 0..DAY{g.step()}
       g.speed=0;
       let s=data(&g);
       let b=json!(s.rangers);
       let o=&b["open"];
       if o["day"]!=day{continue}
       let topic=o["topic"].as_u64().unwrap() as usize;
       if !cases[topic].is_null(){continue}
       let serial=o["id"].as_u64().unwrap() as u32;
       let k=o["home"].as_u64().unwrap() as usize;
       let rule=s.ranger_terms()[topic];
       let [season,kind,_,item,qty,gain,fee,resource,days,mode]=rule;
       let n=item as usize;
       let v=g.voyage.as_ref().unwrap();
       let areas=&v.living.as_ref().unwrap().habitats;
       let p=&v.ports[k];
       let floor=[18,5,5,4][n];
       if p.stock[n]<floor+qty||v.ledger.gold<fee{continue}
       let tick=g.tick;
       assert_eq!(season,crate::climate::at(tick).index as u32);
       let cmd=|choice|Order::Tend{tick,serial,choice};
       let mut bad=g.clone();
       assert!(!order(&mut bad,cmd(2)));
       assert!(!order(&mut bad,Order::Tend{tick:tick-1,serial,choice:1}));
       assert!(!order(&mut bad,Order::Tend{tick,serial:serial+1,choice:0}));
       for mode in [0,1]{
          let mut denied=g.clone();
          assert!(order(&mut denied,Order::Govern{tick,mode}));
          assert!(!order(&mut denied,cmd(0)));
       }
       let w=bad.voyage.as_mut().unwrap();
       w.ledger.gold=fee-1;
       w.ports[k].stock[n]=floor+qty-1;
       let before=json!(bad.voyage);
       assert!(!order(&mut bad,cmd(0)));
       assert!(!order(&mut bad,cmd(1)));
       assert_eq!(before,json!(bad.voyage));
       let mut paths=vec![];
       for choice in 0..2{
           let mut branch=reload(&g);
           assert!(order(&mut branch,cmd(choice)));
           assert!(!order(&mut branch,cmd(0)));
           assert!(!order(&mut branch,cmd(1)));
           branch=reload(&branch);
           let w=branch.voyage.as_ref().unwrap();
           let c=&w.living.as_ref().unwrap().habitats;
           let paid=if choice==1{fee}else{0};
           let used=if choice==0{qty}else{0};
           assert_eq!(w.ports[k].cash,p.cash+paid);
           assert_eq!(w.ledger.gold+paid,v.ledger.gold);
           assert_eq!(w.ports[k].stock[n]+used,p.stock[n]);
           assert_eq!(w.ports[k].spent[n],p.spent[n]+u64::from(used));
           let book=json!(data(&branch).rangers);
           assert!(book["open"].is_null());
           let x=&book["recent"][0];
           assert_eq!(x["report"],*o);
           assert_eq!(x["choice"],choice);
           if choice==0{
              let old=areas[k].reading(kind);
              if let Some(j)=o["dest"].as_u64().map(|v|v as usize){
                 assert_eq!(u32::from(c[k].reading(kind))+gain,u32::from(old));
                 assert_eq!(u32::from(c[j].reading(kind)),u32::from(areas[j].reading(kind))+gain);
              }else{
                 assert!(c[k].reading(kind)>old);
                 assert_eq!(c[k].reading(kind),(old+gain as u8).min(100));
              }
           }else{
              let end=tick+u64::from(days)*DAY;
              assert_eq!(json!(c[k])["care"][resource as usize],json!([mode,end]));
              if paths.len()==1&&day==3&&seed==741{
                  let mut fake=json!(branch);
                  fake["voyage"]["living"]["habitats"][k]["care"]=json!(null);
                  assert!(storage::decode(&serde_json::to_vec(&fake).unwrap()).is_err());
                  let mut next=world(77);
                  let mut fresh=Voyage::new("return".into(),true,1);
                  fresh.callings=Some([0,1,2].map(Calling::new));
                  fresh.harbors=Some(Default::default());
                  fresh.living_legacy(w,&next);
                  next.voyage=Some(fresh);
                  next=reload(&next);
                  assert_eq!(json!(data(&next).rangers),book);
                  for _ in 0..5{
                      for _ in 0..DAY{next.step()}
                      next=reload(&next);
                      assert!(json!(next.voyage.as_ref().unwrap().living.as_ref().unwrap().habitats[k])["care"].is_null());
                  }
              }
              for _ in tick..end{branch.step()}
              let after=reload(&branch);
              assert!(!after.voyage.as_ref().unwrap().living.as_ref().unwrap().habitats[k].tended(resource,end));
           }
           paths.push(x.clone());
       }
       cases[topic]=json!({"seed":seed,"rule":rule,"paths":paths});
    }
    let book=json!(data(&reload(&g)).rangers);
    println!("RANGERS {}",json!({"seed":seed,"days":days,"offered":book["offered"],"samples":cases}));
 }
 assert!(cases.iter().any(|x|!x.is_null()));
 if long{assert!(cases.iter().all(|x|!x.is_null()),"{:?}",cases.iter().enumerate().filter(|(_,x)|x.is_null()).map(|(i,_)|i).collect::<Vec<_>>());}
}

#[test]
fn counter_live_forks(){
 let long=std::env::var("SW_MATRIX").as_deref()==Ok("long");
 let mut cases=vec![json!(null);25];
 for (seed,difficulty) in [(741,1),(19,2),(49283,0)]{
   let mut g=world(seed);
   g.voyage.as_mut().unwrap().difficulty=difficulty;
   let days=if long{210}else{22};
   for _ in 0..days*DAY{
     let prev=data(&g).era.quest.party.is_none();
     let snapshot_before=(prev&&g.tick%60==59).then(||g.clone());
     g.step();
     if !prev||data(&g).era.quest.party.is_none(){continue}
     let quest=json!(data(&g).era.quest);
     let signal=&quest["signals"]["active"];
     if signal.is_null(){continue}
     let i=signal["topic"].as_u64().unwrap() as usize;
     if !cases[i].is_null(){continue}
     let serial=signal["id"].as_u64().unwrap() as u32;
     let tick=g.tick;
     let rule=data(&g).maneuvers()[i];
     let mut paths=vec![];
     if i>=5 && i/5!=2 && rule[1]>0{
         let mut before=snapshot_before.as_ref().unwrap().clone();
         before.speed=0;
         let prior=before.tick;
         let stock=data(&before).armory_info();
         if stock["stock"][0].as_u64().unwrap()>0{
             assert!(order(&mut before,Order::Pack{tick:prior,item:1,revision:0,craft:true}));
             for _ in 0..3*DAY{
                 before.step();
                 if data(&before).era.quest.party.is_none(){break}
             }
             let q=json!(data(&reload(&before)).era.quest);
             assert_eq!(q["satchel"]["armed"],1,"special armor should not consume shell salt");
         }
     }
     let mut snapshot=reload(&g);
     snapshot.speed=0;
     let cmd=|choice|Order::Counter{tick,choice,serial,expected:0};
     let mut bad=snapshot.clone();
     let mut fake=json!(snapshot);
     fake["voyage"]["living"]["villages"]["society"]["era"]["quest"]["signals"]["active"]["topic"]=json!((i+1)%25);
     assert!(storage::decode(&serde_json::to_vec(&fake).unwrap()).is_err());
     assert!(!order(&mut bad,cmd(3)));
     assert!(!order(&mut bad,Order::Counter{tick:tick-1,choice:2,serial,expected:0}));
     assert!(!order(&mut bad,Order::Counter{tick,choice:1,serial:serial+1,expected:0}));
     assert!(!order(&mut bad,Order::Counter{tick,choice:1,serial:0,expected:0}));
     assert!(order(&mut bad,Order::Govern{tick,mode:0}));
     assert!(!order(&mut bad,cmd(2)));
     assert!(order(&mut bad,Order::Govern{tick,mode:1}));
     assert!(order(&mut bad,cmd(1)));
     assert!(order(&mut bad,Order::AidTeam{tick,started:tick,round:0,retreat:true}));
     assert!(json!(data(&reload(&bad)).era.quest)["signals"]["active"].is_null());
     for choice in 0..3{
       let mut test=snapshot.clone();
       if choice>0{assert!(order(&mut test,cmd(choice)));}
       assert!(!order(&mut test,cmd(choice)));
       test=reload(&test);
       for _ in 0..3*DAY{
         test.step();
         let q=&data(&test).era.quest;
         if q.party.is_none()||test.tick%15==tick%15{
           let b=json!(q);
           if b["signals"]["active"].is_null(){break}
         }
       }
       let log=json!(data(&reload(&test)).era.quest)["signals"]["recent"].clone();
       let Some(x)=log.as_array().unwrap().iter().find(|x|x["id"]==serial) else{break};
       assert_eq!(x["choice"],choice);
       assert_eq!(x["topic"],i);
       let now=test.tick;
       assert!(!order(&mut test,Order::Counter{tick:now,serial,choice:2,expected:choice}));
       if choice==1{
         let mut corrupt=json!(test);
         let log=corrupt.pointer_mut("/voyage/living/villages/society/era/quest/signals/recent").unwrap().as_array_mut().unwrap();
         log.last_mut().unwrap()["healed"]=json!(2);
         assert!(storage::decode(&serde_json::to_vec(&corrupt).unwrap()).is_err());
       }
       paths.push(x.clone());
     }
     if paths.len()==3&&paths[1]["damage"].as_u64().unwrap()>paths[2]["damage"].as_u64().unwrap()
       &&paths[1]["harm"].as_u64().unwrap()>paths[2]["harm"].as_u64().unwrap(){
         cases[i]=json!({"seed":seed,"rule":rule,"tick":tick,"paths":paths});
     }
   }
   let b=json!(data(&reload(&g)).era.quest);
   println!("COUNTERS {}",json!({"days":days,"seed":seed,"seen":b["signals"]["seen"],"resolved":b["signals"]["resolved"],"samples":cases}));
   if !long{break}
 }
 assert!(cases.iter().any(|o|!o.is_null()));
 if long{assert!(cases.iter().all(|o|!o.is_null()),"{:?}",cases.iter().enumerate().filter(|(_,o)|o.is_null()).map(|(i,_)|i).collect::<Vec<_>>());}
}

#[test]
fn counter_patrol_pair(){
    if std::env::var("SW_MATRIX").as_deref()!=Ok("long"){return}
    for seed in [741,19,49283,1303,8177,6119]{
        let mut pair=vec![];
        for patrol in [false,true]{
            let mut g=world(seed);
            assert!(order(&mut g,Order::Expand{tick:0,active:true}));
            for d in 1..=360{
                for _ in 0..DAY{g.step()}
                g.speed=0;
                choose_with_patrol(&mut g,2,seed,d,patrol);
            }
            let game=reload(&g);
            let s=data(&game);
            let school=json!(s.schoolhouse);
            let bills=json!(s.rangers)["settled"].as_array().unwrap().iter().map(|r|r[0].as_u64().unwrap()+r[1].as_u64().unwrap()).sum::<u64>();
            let v=game.voyage.as_ref().unwrap();
            let hunger=v.living.as_ref().unwrap().towns.iter().map(|t|u64::from(t.hungry)).sum::<u64>();
            assert_eq!(bills>0,patrol);
            pair.push(json!({"patrol":patrol,"paid":bills,"graduated":school["graduated"],"placed":school["placed"],"deliveries":s.delivered,"hungryPortDays":hunger}));
        }
        println!("PAIRED {}",json!({"seed":seed,"days":360,"pair":pair}));
    }
}

#[test]
fn counter_outcomes() {
    let long = std::env::var("SW_MATRIX").as_deref() == Ok("long");
    let mut topics = [0;25];
    for (seed,difficulty) in [(741,1),(19,2),(49283,0)] {
        let mut g=world(seed);
        g.voyage.as_mut().unwrap().difficulty=difficulty;
        let mut contests=vec![];
        for _ in 0..(if long {210} else {22})*DAY {
            let free=data(&g).era.quest.party.is_none();
            g.step();
            if !free || data(&g).era.quest.party.is_none() {continue}
            let q=json!(data(&g).era.quest);
            let entry=&q["signals"]["active"];
            if entry.is_null(){continue}
            let topic=entry["topic"].as_u64().unwrap() as usize;
            let serial=entry["id"].as_u64().unwrap() as u32;
            let before=data(&g).era.quest.bosses[topic/5];
            let tick=g.tick;
            let members:Vec<usize>=serde_json::from_value(q["party"]["members"].clone()).unwrap();
            let mut paths=vec![];
            topics[topic]+=1;
            for choice in 0..3{
                let mut b=g.clone();
                b.speed=0;
                if choice!=0{
                    assert!(order(&mut b,Order::Counter{tick,serial,choice,expected:0}));
                }
                while data(&b).era.quest.party.is_some(){
                    assert!(b.tick<tick+3*DAY);
                    b.step();
                }
                let s=data(&b);
                let hp:Vec<_>=members.iter().map(|&i|s.heroes[i].agent.hp).collect();
                let won=s.era.quest.bosses[topic/5]>before;
                paths.push(json!([won,hp,b.tick-tick]));
            }
            contests.push(json!([topic,paths]));
        }
        assert!(!contests.is_empty());
        println!("COUNTERPAIRS {}",json!({"seed":seed,"difficulty":difficulty,"contests":contests}));
    }
    if long {assert!(topics.iter().all(|&n|n>0));}
}
