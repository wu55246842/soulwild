// This module is included only in a temporary extraction of the pinned source archive.
#[test]
fn ag01_paired_envelopes() {
    use crate::agents::View;
    let dir=std::env::current_dir().unwrap().join("samples");
    fs::create_dir(&dir).unwrap();
    let mut rows=vec![];
    for branch in [0u8,2] {
        for mode in ["offline","fixed","timeout","stale","bad-island"] {
            let mut s=state(741);
            let mut g=crate::campaign_tests::storm(false);
            crate::campaign_tests::choose(&mut g,branch);
            while g.voyage.as_ref().unwrap().event<11 {
                crate::campaign_tests::until(&mut g);
                crate::campaign_tests::choose(&mut g,0);
            }
            crate::campaign_tests::until(&mut g);
            crate::campaign_tests::choose(&mut g,0);
            assert!(g.speed>0);
            let path=dir.join(format!("case-{branch}-{mode}.json"));
            s.file=path.clone();
            s.base=path.clone();
            s.game=g;
            for i in 0..3 {
                s.game.agents[i].persona.name="Shared".into();
                for n in 0..45 {s.game.agents[i].note(s.game.tick,format!("marker-{i}-{n}"));}
            }
            s.save();
            assert!(s.saving);
            s.game=storage::read(&path).unwrap();
            let mut facts=0;
            for i in 0..3 {
                for regional in [true,false] {
                    let view=View::build(&s.game,i,s.generation,regional);
                    let seen=view.observation.contains("主动让船");
                    assert_eq!(seen,branch==2&&i!=0);
                    facts+=usize::from(seen);
                    assert_eq!(view.observation.contains("优先支援"),branch==2&&i==1);
                    for n in 0..3 {assert_eq!(view.observation.contains(&format!("marker-{n}-")),i==n);}
                    assert!(!view.key.accepts(&s.game,(i+1)%3,s.generation));
                    let mut other=storage::read(&path).unwrap();
                    other.voyage.as_mut().unwrap().id="foreign-slot".into();
                    assert!(!view.key.accepts(&other,i,s.generation));
                    assert!(!view.key.accepts(&s.game,i,s.generation+1));
                }
            }
            let mut verdict=String::from("offline");
            if mode!="offline"{
                let fake=["sk-or-","offline-stub"].concat();
                assert!(s.cloud.configure(fake.clone(),1));
                let view=View::build(&s.game,1,s.generation,true);
                let req=s.cloud.request(1,view.observation).build().unwrap();
                let envelope:serde_json::Value=serde_json::from_slice(req.body().unwrap().as_bytes().unwrap()).unwrap();
                let text=envelope["messages"][1]["content"].as_str().unwrap();
                assert!(text.contains("marker-1-")&&!text.contains("marker-0-")&&!text.contains("marker-2-"));
                assert_eq!(text.contains("优先支援"),branch==2);
                drop(req);
                let reply=if mode=="timeout" {Err("网络错误或超时".into())}else{
                    Ok(json!({"choices":[{"message":{"content":json!({"nature":"仁慈","aim":"助人","island":if mode=="bad-island"{8}else{2}}).to_string()}}],
                        "usage":{"cost":0.00001,"prompt_tokens":300,"completion_tokens":12}}))
                };
                if mode=="stale"{s.switch();}
                let before=serde_json::to_vec(&s.game).unwrap();
                s.finish_request(1,&path,&view.key,reply,Instant::now());
                if mode=="stale"{assert_eq!(before,serde_json::to_vec(&s.game).unwrap());}
                let raw=fs::read_to_string(path.with_extension("metrics.jsonl")).unwrap();
                assert!(!raw.contains("marker-")&&!raw.contains(&fake));
                let line:serde_json::Value=serde_json::from_str(&raw).unwrap();
                verdict=line["outcome"].as_str().unwrap().to_string();
                assert_eq!(verdict,match mode{"fixed"=>"applied","stale"=>"stale",_=>"invalid"});
                assert_eq!(s.cloud.stats.unpriced,u32::from(mode=="timeout"));
                assert_eq!(s.cloud.stats.usd,if mode=="timeout"{0.}else{0.00001});
                assert_eq!(s.progress[1].tracking.applied,u64::from(mode=="fixed"));
                assert!(s.cloud.next(Instant::now()+cloud::PERIOD).is_none());
                s.cloud.stop();
            }
            crate::campaign_tests::until(&mut s.game);
            assert_eq!(s.game.voyage.as_ref().unwrap().event,12);
            let ore=s.game.voyage.as_ref().unwrap().ledger.ore;
            crate::campaign_tests::choose(&mut s.game,0);
            let v=s.game.voyage.as_ref().unwrap();
            let award=v.ledger.ore-ore;
            assert_eq!(award,if branch==2{2}else{0});
            assert!(!v.recall(1).contains("优先支援"));
            assert!(!v.recall(0).contains("主动让船"));
            assert_eq!(v.history.len(),12);
            rows.push(json!({"branch":branch,"mode":mode,"outcome":verdict,"recallViews":facts,"tick":s.game.tick,
                "award":award,"simulatedCost":s.cloud.stats.usd,"unknown":s.cloud.stats.unpriced}));
        }
    }
    fs::write("out.json",serde_json::to_vec_pretty(&json!({"seed":741,"paidCalls":0,"network":false,"rows":rows})).unwrap()).unwrap();
}
