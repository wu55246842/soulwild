use super::*;
use crate::agents::TurnKey;
#[test]
fn matched_campaign_routes() {
    let mut rows = vec![];
    for seed in [0, 741, 49283, u32::MAX] {
        for difficulty in 0..=2 {
            for mode in ["rules", "all", "healer"] {
                let mut s = state(seed);
                let mut v = Voyage::new("campaign-replay".into(), true, difficulty);
                v.harbors = Some(Default::default());
                v.alerts = Some(vec![]);
                v.guild = Some(Default::default());
                v.pledges = Some(crate::pledges::Pledges {
                    delegate: true,
                    ..Default::default()
                });
                v.callings = Some([0, 1, 2].map(crate::calling::Calling::new));
                v.journal = Some(Default::default());
                v.rescues = Some(vec![]);
                s.game.voyage = Some(v);
                s.game.schema = storage::LATEST;
                let mut opportunities = 0;
                for t in 0..8000 {
                    if t % 180 == 90 {
                        for i in 0..3 {
                            if s.locked(i) {
                                continue;
                            }
                            opportunities += 1;
                            if mode == "rules" || (mode == "healer" && i != 1) {
                                continue;
                            }
                            let target = (t / 180 + seed as usize % 5 + 2 * i) % 5;
                            let mut mind = s.game.agents[i].mind.clone();
                            mind.model = true;
                            s.apply_plan(i, mind, Some(target));
                        }
                    }
                    s.step();
                    if s.game.voyage.as_ref().unwrap().ending.is_some() {
                        break;
                    }
                }
                let v = s.game.voyage.as_ref().unwrap();
                assert_eq!(v.history.len(), 24);
                assert_eq!(v.alerts.as_ref().unwrap().len(), 5);
                assert!(v.ending.is_some());
                let missions = &v.journal.as_ref().unwrap().missions;
                assert_eq!(missions.len(), 6);
                let rescues = v.rescues.as_ref().unwrap();
                assert_eq!(rescues.len(), 3);
                assert_eq!(s.cloud.stats.calls, 0);
                assert_eq!(
                    s.progress.iter().map(|p| p.actions).sum::<u64>(),
                    u64::from(v.jobs)
                );
                assert!(s.progress.iter().map(|p| p.special).sum::<u64>() >= 11);
                let mut totals = [0u64; 10];
                for p in &s.progress {
                    let k = &p.tracking;
                    let pending = u64::from(k.last.as_ref().is_some_and(|x| x.status == "pending"));
                    assert_eq!(k.applied, p.resolved + k.interrupted + pending);
                    assert!(
                        p.arrivals <= p.resolved
                            && k.role_tasks <= p.arrivals
                            && k.followed <= k.first_actions
                    );
                    for (n, item) in [
                        k.applied,
                        k.redirected,
                        p.deferred,
                        p.resolved,
                        p.arrivals,
                        k.role_tasks,
                        k.interrupted,
                        pending,
                        k.followed,
                        k.first_actions,
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        totals[n] += item;
                    }
                }
                rows.push(json!({"seed":seed,"difficulty":difficulty,"mode":mode,"opportunities":opportunities,
                    "steps":s.game.tick,"ending":v.ending,"jobs":v.jobs,
                    "choices":v.history.iter().map(|r|r.choice).collect::<Vec<_>>(),
                    "lateSurvey":missions.iter().filter(|m|m.arrived.unwrap()>m.deadline).count(),
                    "lateRescue":rescues.iter().filter(|r|r.late).count(),
                    "renown":s.game.agents.iter().map(|a|a.bag.renown).sum::<u32>(),
                    "proposals":totals[0],"redirected":totals[1],"deferred":totals[2],"resolved":totals[3],
                    "arrivals":totals[4],"roleTasks":totals[5],"interrupted":totals[6],"pending":totals[7],
                    "followed":totals[8],"firstActions":totals[9]}));
            }
        }
    }
    assert_eq!(rows.len(), 36);
    if std::env::var_os("SOULWILD_BALANCE_REPORT").is_some() {
        fs::write(
            "knowledge_base/preview-routes.json",
            serde_json::to_vec_pretty(&json!({"synthetic":true,"paidCalls":0,"runs":rows}))
                .unwrap(),
        )
        .unwrap();
    }
}
fn state(seed: u32) -> State {
    State {
        session:1,
        lesson:None,
        changes:0,
        cloud: cloud::Cloud::new(3),
        since: 0,
        progress: vec![Progress::default(); 3],
        game: Game::new(seed),
        generation: 0,
        saving: true,
        thinking: None,
        base: PathBuf::new(),
        file: PathBuf::new(),
        slot: 0,
        model: false,
        shutdown: Arc::new(Notify::new()),
        closing: false,
    }
}
fn hint(aim: &str) -> Mind {
    Mind {
        nature: "勇敢".into(),
        aim: aim.into(),
        model: true,
    }
}

#[test]
fn named_instructions_follow_current_stage_in_both_languages() {
    let mut g = Game::new(741);
    let labels = include_str!("../../ui/locale.js");
    for s in &g.map.sites[..15] {
        let en = s.english().unwrap();
        assert!(labels.contains(&format!("{}: \"{en}\"", s.name)));
        let (zh, verb, i) = match s.kind.as_str() {
            "tower" => ("修灯塔", "build", 2),
            "village" => ("送药", "help", 1),
            _ => ("探索", "explore", 0),
        };
        let a = &mut g.agents[i];
        a.bag.herb = 1;
        a.bag.ore = 1;
        a.bag.wood = 2;
        for instruction in [
            format!("{zh}，去{}", s.name),
            format!("{verb} at {}", en.to_uppercase()),
        ] {
            a.persona.prompt = instruction;
            assert_eq!(a.focus(&g.map).unwrap().id, s.id);
            assert_eq!(a.planned_site(&g.map, 0, None), Some(s.id));
        }
    }
    g.map.sites.reverse();
    for instruction in [
        "避开苇风镇，去松针湾助人再去云岬港送药",
        "Avoid Reedwind, help Pine Bay THEN help Cloud Cape",
    ] {
        let a = &mut g.agents[1];
        a.persona.prompt = instruction.into();
        for n in 0..12 {
            a.decisions = n;
            assert_eq!(
                a.focus(&g.map).unwrap().island,
                if n / 3 % 2 == 0 { 2 } else { 3 }
            );
        }
    }
    assert!(g.map.named_goal("avoid Cloud Cape, help Amberly").is_none());
}

#[test]
fn planner_preserves_nearby_delivery_and_records_later_target() {
    let mut s = state(741);
    let a = &mut s.game.agents[1];
    a.bag.herb = 2;
    a.dest = Some(0);
    a.path = s.game.map.path(a.pos, s.game.map.sites[0].pos);
    a.persona.soul = "helpful".into();
    let tried = s.game.map.sites[0].id;
    s.apply_plan(1, hint("赚钱"), Some(1));
    assert_eq!(s.game.agents[1].dest, Some(0));
    assert_eq!(s.game.agents[1].queued, Some(1));
    for _ in 0..300 {
        s.step();
    }
    let p = &s.progress[1];
    let d = p.tracking.last.as_ref().unwrap();
    assert_eq!((p.arrivals, p.resolved, p.tracking.role_tasks), (1, 1, 1));
    assert_eq!(d.reason, "near");
    assert_eq!(d.first, Some(tried));
    assert_eq!(d.delay, Some(5));
    assert_eq!(d.actual, Some(s.game.map.landmark(2, "village").id));
    assert!(d.elapsed > d.delay);
}
#[test]
fn telemetry_uses_site_identity_and_discards_interrupted_advice() {
    let mut s = state(741);
    s.game.agents[1].bag.herb = 2;
    s.apply_plan(1, hint("助人"), Some(1));
    let before = &s.progress[1].tracking;
    assert_eq!(before.redirected, 1);
    s.switch();
    for _ in 0..200 {
        s.step();
    }
    assert_eq!(s.progress[1].tracking.interrupted, 1);
    assert_eq!(s.progress[1].tracking.first_actions, 0);
    let mut s = state(741);
    let a = &mut s.game.agents[1];
    a.pos = s.game.map.sites[0].pos;
    a.dest = Some(0);
    a.bag.herb = 2;
    a.priority = Some(1);
    s.game.map.sites[3].pos = a.pos + 1;
    s.step();
    assert_eq!((s.progress[1].arrivals, s.progress[1].resolved), (0, 1));
}
#[test]
fn synthetic_responses_capture_stale_invalid_and_log_fault() {
    let mut s = state(741);
    let dir = std::env::temp_dir().join(format!("sw-observe-{}", storage::stamp()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("test.json");
    s.file = path.clone();
    let secret = ["sk-or-", "test-only"].concat();
    s.game.agents[1].persona.name = "private".into();
    assert!(s.cloud.configure(secret.clone(), 90));
    let issue = |s: &mut State, island: usize, stale: bool| {
        let key = TurnKey::issue(&s.game, 1, s.generation);
        drop(s.cloud.request(1, "private".into()));
        if stale {
            s.generation += 1;
        }
        let mock = json!({"choices":[{"message":{"content":json!({"nature":"谨慎","aim":"狩猎","island":island}).to_string()}}],"usage":{"cost":0.00001,"prompt_tokens":20,"completion_tokens":4}});
        s.finish_request(1, &path, &key, Ok(mock), Instant::now());
    };
    issue(&mut s, 1, false);
    issue(&mut s, 4, true);
    issue(&mut s, 7, false);
    let p = &s.progress[1].tracking;
    assert_eq!((p.applied, p.stale, p.invalid, p.overridden), (1, 1, 1, 1));
    assert_eq!(p.last.as_ref().unwrap().accepted, "助人");
    assert_eq!(s.cloud.stats.calls, 3);
    let metrics = path.with_extension("metrics.jsonl");
    let body = fs::read_to_string(&metrics).unwrap();
    assert!(!body.contains(&secret) && !body.contains("private"));
    let outcomes: Vec<_> = body
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap()["outcome"].clone())
        .collect();
    assert_eq!(outcomes, ["applied", "stale", "invalid"]);
    fs::rename(&metrics, dir.join("old")).unwrap();
    fs::create_dir(&metrics).unwrap();
    issue(&mut s, 2, false);
    assert!(!s.cloud.active());
    assert!(s.cloud.stats.error.contains("监控日志"));
    assert!(storage::read(&path).is_ok());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn two_leg_route_requires_arrival_and_live_conditions() {
    for mode in 0..5 {
        let mut s = state(741);
        s.game.speed = 1;
        assert!(s.cloud.configure(["sk-or-", "test-only"].concat(), 1));
        let aim = s.game.agents[0].mind.aim.clone();
        let data = json!({"nature":"谨慎","aim":aim,"island":1,
            "next":{"aim":aim,"island":if mode==4{6}else{2},"when":"safe"},
            "helper":{"id":3,"island":1}});
        let reply = json!({"choices":[{"message":{"content":data.to_string()}}],"usage":{"cost":0.00002,"prompt_tokens":15,"completion_tokens":18}});
        let m = s.cloud.finish(Ok(reply), Instant::now(), true).unwrap();
        assert!(s.cloud.helper.is_none());
        s.apply_plan(0, m, Some(0));
        s.stage(0);
        s.try_follow(0);
        assert_eq!(s.progress[0].tracking.dispatched, 0);
        s.progress[0].tracking.last.as_mut().unwrap().status = "arrived".into();
        match mode {
            1 => s.game.agents[0].hp = 30,
            2 => s.game.tick += 361,
            3 => s.switch(),
            _ => {}
        }
        s.try_follow(0);
        s.try_follow(0);
        let t = &s.progress[0].tracking;
        assert_eq!(t.dispatched, u64::from(mode == 0), "mode {mode}");
        assert_eq!(t.dropped, u64::from((1..4).contains(&mode)));
        assert!(t.pending.is_none());
    }
}

#[test]
fn second_leg_runs_from_simulated_travel() {
    let mut s = state(741);
    s.game.speed = 1;
    assert!(s.cloud.configure(["sk-or-", "test-only"].concat(), 1));
    let aim = s.game.agents[1].mind.aim.clone();
    s.apply_plan(1, hint(&aim), Some(0));
    s.cloud.follow = Some(cloud::Follow {
        aim,
        island: 2,
        when: cloud::Gate::Safe,
    });
    s.stage(1);
    for _ in 0..360 {
        s.step();
        if s.progress[1].tracking.pending.is_none() {
            break;
        }
    }
    let t = &s.progress[1].tracking;
    assert_eq!(t.dispatched, 1, "{}", t.feedback());
    assert_eq!(t.last.as_ref().unwrap().target, Some(2));
}

#[test]
fn interrupted_router_trial_preserves_cost_barrier() {
    let mut s=state(741);
    let dir=std::env::temp_dir().join(format!("sw-bill-{}",storage::stamp()));
    fs::create_dir(&dir).unwrap();
    let path=dir.join("test.json");
    s.file=path.clone();
    let secret=["sk-or-","test-trial"].concat();
    let mut restored=cloud::Cloud::new(3);
    assert!(restored.configure(secret.clone(),90));
    assert!(s.cloud.configure(secret.clone(),90));
    let read=||{
        let buf=fs::read_to_string(path.with_extension("trial.json")).unwrap();
        assert!(!buf.contains(&secret) && !buf.contains("private prompt"));
        let v:serde_json::Value=serde_json::from_str(&buf).unwrap();
        serde_json::from_value::<cloud::Stats>(v["stats"].clone()).unwrap()
    };
    let key=TurnKey::issue(&s.game,1,s.generation);
    drop(s.cloud_request(1,"private prompt".into()).unwrap());
    assert!(s.cloud.pending());
    assert!(s.cloud.next(Instant::now()+cloud::PERIOD).is_none());
    assert_eq!(s.cloud.stats.unpriced,0);
    for _ in 0..3{
        assert!(restored.restore(read()));
        assert!(restored.exhausted());
        assert_eq!(restored.stats.unpriced,1);
        assert!(restored.next(Instant::now()+cloud::PERIOD).is_none());
        for _ in 0..12{s.step()}
        s.save();
    }
    let mut legacy=read();
    legacy.unpriced=0;
    assert!(restored.restore(legacy));
    assert!(restored.exhausted());
    let mut forged=read();
    forged.usd=-0.01;
    assert!(!restored.restore(forged));
    let mut forged=read();
    forged.failures=3;
    assert!(!restored.restore(forged));
    assert!(restored.exhausted());
    s.generation+=1;
    let reply=json!({"usage":{"cost":0.0001,"prompt_tokens":123,"completion_tokens":5},
        "choices":[{"message":{"content":json!({"nature":"谨慎","aim":"狩猎","island":1}).to_string()}}]});
    s.finish_request(1,&path,&key,Ok(reply), Instant::now());
    assert!(!s.cloud.pending());
    assert!(restored.restore(read()));
    assert!(!restored.exhausted());
    assert_eq!(restored.stats.usd,0.0001);
    assert_eq!(restored.stats.unpriced,0);
    assert_eq!(s.progress[1].tracking.stale,1);
    let key=TurnKey::issue(&s.game,1,s.generation);
    drop(s.cloud_request(1,"".into()).unwrap());
    s.cloud.stop();
    s.switch();
    s.save();
    assert_eq!(read().unpriced,1);
    s.finish_request(1,&path,&key,Err("Timeout".into()), Instant::now());
    assert!(restored.restore(read()));
    assert_eq!((restored.stats.calls,restored.stats.unpriced,restored.stats.failures),(2,1,1));
    assert!(restored.exhausted());
    assert!(storage::read(&path).is_ok());
    fs::remove_dir_all(dir).unwrap();
}
#[test]
fn no_request_when_checkpoint_or_world_write_fails(){
    for world in [true,false]{
        let mut s=state(741);
        let dir=std::env::temp_dir().join(format!("sw-bill-fault-{}",storage::stamp()));
        fs::create_dir(&dir).unwrap();
        s.file=dir.join("test.json");
        assert!(s.cloud.configure(["sk-or-","local-test"].concat(),90));
        s.game.speed = 8;
        let fault=if world{s.file.clone()}else{s.file.with_extension("trial.json")};
        fs::create_dir(&fault).unwrap();
        assert!(s.cloud_request(0,"".into()).is_none());
        assert!(!s.cloud.active());
        assert!(!s.saving);
        assert_eq!(s.cloud.stats.calls,0);
        if world {assert!(!s.file.with_extension("trial.json").exists())}
        assert!(!s.cloud.pending());
        assert_eq!(s.game.speed, 0);
        fs::remove_dir(&fault).unwrap();
        s.save();
        assert!(s.saving && !s.cloud.active());
        assert_eq!(storage::read(&s.file).unwrap().speed, 0);
        fs::remove_dir_all(dir).unwrap();
    }
}
