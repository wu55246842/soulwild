// Included in the crate's internal tests, so this can run without live worlds.
use crate::{
    sim::{Game, Mind, Persona},
    storage,
    voyage::Voyage,
};
use serde_json::json;

#[test]
fn campaign_balance_matrix() {
    let mut rows = vec![];
    let seeds = if std::env::var_os("SOULWILD_EXTRA_CREWS").is_some() {
        [1, 2, 3, 4]
    } else {
        [0, 741, 49283, u32::MAX]
    };
    for seed in seeds {
        for difficulty in 0..=2 {
            for (role, (soul, prompt)) in [
                ("curious explorer", "explore"),
                ("kind healer, never hunt", "help villagers"),
                ("cautious engineer", "build beacons"),
                ("smart trader", "trade"),
                ("brave ranger", "hunt then help"),
                ("cautious fisher, never hunt", "fish"),
            ]
            .iter()
            .enumerate()
            {
                let mut g = Game::new(seed);
                let a = &mut g.agents[0];
                a.persona = Persona {
                    name: "QA".into(),
                    soul: soul.to_string(),
                    prompt: prompt.to_string(),
                };
                a.mind = Mind::fallback(&a.persona);
                g.voyage = Some(Voyage::new("test-matrix".into(), true, difficulty));
                if std::env::var_os("SOULWILD_FIELD_MATRIX").is_some() {
                    g.voyage.as_mut().unwrap().harbors = Some(Default::default());
                    g.voyage.as_mut().unwrap().alerts = Some(vec![]);
                    g.voyage.as_mut().unwrap().guild = Some(Default::default());
                    g.voyage.as_mut().unwrap().pledges = Some(crate::pledges::Pledges {
                        delegate: true,
                        ..Default::default()
                    });
                    g.voyage.as_mut().unwrap().callings =
                        Some([role, 1, 2].map(crate::calling::Calling::new));
                    g.voyage.as_mut().unwrap().journal = Some(Default::default());
                    g.voyage.as_mut().unwrap().rescues = Some(vec![]);
                    if std::env::var_os("SOULWILD_HERB_FERRY").is_some() {
                        g.schema = storage::LATEST;
                        let mut v = g.voyage.take().unwrap();
                        assert!(v.herb_order(
                            &g,
                            0,
                            0,
                            crate::pharmacy::Order::Automatic { enabled: true }
                        ));
                        g.voyage = Some(v);
                    }
                }
                let mut longest = 0;
                let mut last = 0;
                let mut day = 0;
                let mut lowest = 100;
                let mut assets = 0;
                let mut at = 0;
                let mut no_sales = 0;
                let mut diversions = [0u32; 3];
                let mut tense = [0u32; 3];
                let mut queue_steps = 0u64;
                let mut dry_steps = 0u64;
                for tick in 1..=10000 {
                    let n = g.agents[0].decisions;
                    g.step();
                    for p in &g.voyage.as_ref().unwrap().ports {
                        queue_steps += u64::from(p.patients);
                        dry_steps += u64::from(p.stock[2] == 0);
                    }
                    for (i, member) in g.agents.iter().enumerate() {
                        diversions[i] += u32::from(member.feelings.detour == Some(g.tick));
                        tense[i] += u32::from(member.wary());
                    }
                    let a = &g.agents[0];
                    if a.decisions != n {
                        if a.reason.contains("未售出") {
                            no_sales += 1;
                        }
                        longest = longest.max(tick - last);
                        last = tick;
                    }
                    lowest = lowest.min(a.hp);
                    if matches!(role, 1 | 5) {
                        assert_eq!(a.bag.hunts, 0)
                    }
                    if tick % 500 == 0 {
                        g = storage::decode(&serde_json::to_vec(&g).unwrap()).unwrap();
                    }
                    let v = g.voyage.as_ref().unwrap();
                    if v.ending.is_some() && at == 0 {
                        at = tick;
                        g.speed = 1;
                    }
                    if tick % 360 == 0 {
                        day += 1;
                        assets += v
                            .ports
                            .iter()
                            .map(|p| p.stock.iter().sum::<u32>())
                            .sum::<u32>();
                    }
                }
                let a = &g.agents[0];
                let council = g.voyage.as_ref().unwrap().council(&g);
                if let Some(c) = &council {
                    assert_eq!(Some(c.pick), g.voyage.as_ref().unwrap().ending);
                    assert!(c.voices.iter().all(|v| v
                        .choice
                        .map_or(true, |n| c.available[n as usize] && v.willing[n as usize])));
                }
                let v = g.voyage.unwrap();
                assert_eq!(v.history.len(), 24);
                assert!(no_sales < 20, "excessive failed trading {seed} {role}");
                assert!(
                    longest.max(10000 - last) < 400,
                    "long action gap {seed} {role}"
                );
                assert!(
                    a.decisions >= 30 && last > 9000,
                    "seed {seed}, role {role} stalled"
                );
                if let Some(book) = &v.journal {
                    assert_eq!(book.missions.len(), 6);
                    assert!(book.missions.iter().all(|m| m.closed.is_some()));
                }
                if let Some(list) = &v.rescues {
                    assert_eq!(list.len(), 3);
                    assert!(list.iter().all(|r| r.finished.is_some()));
                }
                if let Some(list) = &v.alerts {
                    assert_eq!(list.len(), 5);
                    assert!(list
                        .iter()
                        .all(|r| r.closed.is_some() && r.automatic && r.advisor.is_some()));
                }
                rows.push(json!({"seed":seed,"difficulty":difficulty,"role":role,"endingStep":at,"ending":v.ending,"actions":a.decisions,"noSales":no_sales,
                  "supply":v.harbors.as_ref().and_then(|h|h.pharmacy.as_ref()),"queueSteps":queue_steps,"drySteps":dry_steps,
                  "consultations":v.rescues.as_ref().map(|rs|rs.iter().map(|r|&r.consultation).collect::<Vec<_>>()),
                  "diversions":diversions,"tense":tense,"council":council,"alerts":v.alerts,"pledges":v.pledges,"letters":v.letters,"history":v.history,
                  "callings":v.callings.as_ref().map(|cs|cs.iter().map(|c|json!([c.role,c.evidence.iter().flatten().count(),c.story.len()])).collect::<Vec<_>>()),
                  "rescues":v.rescues.as_ref().map(|rs|rs.iter().map(|r|json!([r.helper,r.treatment,r.late,r.repaid,r.finished.unwrap()-r.started])).collect::<Vec<_>>()),
                  "surveys":v.journal.as_ref().map(|b|b.missions.iter().map(|m|json!([m.agent,m.detour,m.answer,m.arrived.unwrap()<=m.deadline,m.arrived.unwrap()-m.opened])).collect::<Vec<_>>()),
                 "gold":a.bag.gold,"renown":a.bag.renown,"minHp":lowest,"maxActionGap":longest.max(10000-last),"averageStock":assets/day,"sharedGold":v.ledger.gold,"hunts":a.bag.hunts}));
            }
        }
    }
    assert_eq!(rows.len(), 72);
    if std::env::var_os("SOULWILD_BALANCE_REPORT").is_some() {
        std::fs::write(
            if std::env::var_os("SOULWILD_FIELD_MATRIX").is_some() {
                "knowledge_base/preview-expeditions.json"
            } else {
                "knowledge_base/preview-balance.json"
            },
            serde_json::to_vec_pretty(&rows).unwrap(),
        )
        .unwrap();
    }
}
