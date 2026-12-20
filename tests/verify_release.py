"""Read-only local release evidence checks. CAPTURED requires explicit, separate human review."""
import argparse, hashlib, json, zipfile, re, statistics, datetime
from pathlib import Path
root=Path(__file__).resolve().parents[1]
kb=root/"knowledge_base"
def sha(b):return hashlib.sha256(b).hexdigest()
def check():
    dist=root/"dist"
    game=dist/"Soulwild-0.8.5-preview"
    bundle=dist/(game.name+".zip")
    info=json.loads((game/"manifest.json").read_text())
    members=set(info["files"])|{"manifest.json"}
    assert members=={"manifest.json","PLAY.txt","LICENSE.txt","ThirdParty.txt","Soulwild.exe","Engine.exe"}
    with zipfile.ZipFile(bundle) as z:
        assert len(z.namelist())==len(members)
        assert set(z.namelist())=={game.name+"/"+n for n in members}
        for n in members:
            data=z.read(game.name+"/"+n)
            assert data==(game/n).read_bytes()
            if n!="manifest.json":assert sha(data)==info["files"][n]
            assert not re.search(rb"sk-(?:or-)?[a-zA-Z0-9_-]{24,}",data)
    story=json.loads((kb/"preview-http.json").read_text())
    inventory=json.loads((kb/"preview-inventory.json").read_text())
    assert inventory["engine"]==info["files"]["Engine.exe"] and inventory["source"]==info["source"]
    for doc in ("15-release.md","17-records.md"):
        assert inventory["engine"][:8] in (kb/doc).read_text(encoding="utf8"),doc
    for doc in ("30-tactics.md","field-kit/START.md"):
        note=(kb/doc).read_text(encoding="utf8")
        assert inventory["engine"] in note and sha(bundle.read_bytes()) in note,doc
    assert inventory["noticeFile"]==info["files"]["ThirdParty.txt"]
    from inventory import sections
    parts=sections((game/"ThirdParty.txt").read_text(encoding="utf8"))
    bodies={group["name"]+" / "+name:digest
            for group in inventory["rustTargetDependencies"]+inventory["desktopPackages"]
            for name,digest in group["notices"].items()}
    assert len(parts)==inventory["checkedNoticeBodies"]==133
    assert {k:sha(v.encode()) for k,v in parts.items()}==bodies
    assert "Optional exception to the license" in parts["microsoft.netcore.app.runtime.win-x64/8.0.21 / THIRD-PARTY-NOTICES.TXT"]
    assert inventory["manualRightsReview"]=="pending" and inventory["bundledModels"]==[]
    fixture=json.loads((kb/"preview-fixtures.json").read_text())
    assert fixture["source"]==info["source"] and not fixture["paidCalls"]
    flows=json.loads((kb/"preview-economy.json").read_text())
    assert flows["source"]==info["source"] and flows["steps"]==10000
    accounts=flows["rows"]
    assert len(accounts)==24
    assert {(x["seed"],x["difficulty"],x["shortage"]) for x in accounts}=={(seed,d,s) for seed in [0,741,49283,4294967295] for d in range(3) for s in [True,False]}
    for x in accounts:
        assert x["guild"]["days"] in (27,28) and x["guild"]["first"]==1
        assert not x["lostDebits"] and len(x["stockSnapshots"])==20
        assert x["end"]==[x["start"][i]+x["net"][i] for i in range(6)]
        assert x["end"]==x["stockSnapshots"][-1][1]
        assert len(x["recoveredAt"])==3 and max(x["recoveredAt"])<=flows["steps"]
        assert 0<x["portFoodAt"]<=flows["steps"] and 0<x["portHerbAt"]<=flows["steps"]
    policy_samples=fixture["fixtures"]
    assert set(policy_samples)=={"ready","finishing","injured","hungry"}
    assert all(x["pairs"]==12 and not x["noFirstAction"] for x in policy_samples.values())
    assert policy_samples["finishing"]["deferred"]==12
    assert not any(policy_samples[k]["changedFirstSite"] for k in ("finishing","injured","hungry"))
    routes=json.loads((kb/"preview-routes.json").read_text())
    assert routes["synthetic"] and routes["paidCalls"]==0
    trials=routes["runs"]
    assert len(trials)==36
    assert {(r["mode"],r["seed"],r["difficulty"]) for r in trials}=={(m,s,d) for m in ("rules","all","healer") for s in (0,741,49283,4294967295) for d in range(3)}
    totals={}
    for r in trials:
        assert r["steps"]<=8000 and len(r["choices"])==24 and r["ending"] in range(3)
        assert r["proposals"]==r["resolved"]+r["interrupted"]+r["pending"]
        assert 0<=r["roleTasks"]<=r["arrivals"]<=r["resolved"]
        assert 0<=r["followed"]<=r["firstActions"]<=r["proposals"]
        assert (r["proposals"]==0)==(r["mode"]=="rules")
        row=totals.setdefault(r["mode"],{})
        for k in ("proposals","redirected","resolved","arrivals","jobs","steps","lateSurvey","lateRescue"):
            row[k]=row.get(k,0)+r[k]
    for name,digest in inventory["sourceFiles"].items():
        source=(root/name).resolve()
        assert source.is_relative_to(root) and sha(source.read_bytes())==digest
    assert story["engine"]==info["files"]["Engine.exe"]
    from traces import render
    personas=json.loads((kb/"preview-personas.json").read_text())
    assert personas["engine"]==story["engine"]
    assert render(personas)==(kb/"routes.html").read_text(encoding="utf8")
    from story_options import audit
    options=json.loads((kb/"preview-options.json").read_text())
    assert options["engine"]==story["engine"]
    assert options["mainOptions"]==audit(options["routes"])==51
    assert story["calls"]==0 and story["ending"]==0 and story["legacy"]["season"]==2
    assert [r["event"] for r in story["history"]]==list(range(1,25))
    assert len(set(r["command"] for r in story["history"]))==24
    assert len(story["surveys"])==6
    rescues=story["rescues"]
    assert [r["event"] for r in rescues]==[8,15,22]
    for r in rescues:
        assert r["stage"]=="Done" and r["started"]<=r["signal"]<r["finished"] and 1<=r["hp_after"]<=100
        if r["helper"] is not None:
            assert r["late"]==(r["reached"]>r["deadline"]) and r["helper"]!=r["scout"]
    assert rescues[0]["repaid"] and rescues[0]["treatment"]==1
    assert rescues[1]["bill"]>0 and rescues[1]["treatment"]==2
    for i,m in enumerate(story["surveys"]):
        assert m["id"]==i and m["agent"]==i%3 and m["answer"]==i%2
        assert m["opened"]<m["arrived"]==m["closed"]
        assert (m["via"] is not None)==m["detour"]==bool(i%2)
        if m["detour"]:assert m["opened"]<m["via"]<m["arrived"]
    cases=json.loads((kb/"preview-expeditions.json").read_text())
    assert len(cases)==72 and len(set((x["role"],x["difficulty"],x["seed"]) for x in cases))==72
    assert {x["ending"] for x in cases}=={0,1,2}
    assert all(len(x["callings"])==3 and x["callings"][0][0]==x["role"] and all(c[1]>=c[2] and c[2]==3 for c in x["callings"]) for x in cases)
    assert all(len(x["rescues"])==3 and all(r[1] in (0,1,2) and r[4]>0 for r in x["rescues"]) for x in cases)
    assert all(x["endingStep"]>0 and len(x["surveys"])==6 and (x["role"] not in (1,5) or x["hunts"]==0) for x in cases)
    late=[sum(not y[3] for x in cases if x["difficulty"]==d for y in x["surveys"]) for d in range(3)]
    assert late[0]<late[1]<late[2]
    upgrade=json.loads((kb/"preview-upgrade.json").read_text())
    assert upgrade["engine"]==story["engine"] and upgrade["fromEngine"]!=story["engine"]
    assert (upgrade["fromSchema"],upgrade["toSchema"])==(2,11)
    assert upgrade["receipts"]==[1,2,1,2] and upgrade["futurePrimaryAndBackupRestoreBlocked"]
    craft=json.loads((kb/"preview-milestones.json").read_text())
    assert craft["engine"]==story["engine"] and craft["previous"]=="64c7fbbe7866df85fd30ea9ed2e54fead663ed9d4c02ae9eef04c2d0777c0328"
    assert craft["migration"]==[3,11] and craft["replayBlocked"] and craft["stalePriceBlocked"] and craft["calls"]==0
    assert [r["fee"] for r in craft["healer"]]==[0,6,12]
    assert [r["choice"] for r in craft["builder"]]==[0,0,0] and craft["nextXP"]==[0,0,2]
    assert craft["debited"]==craft["credited"]==18
    journey=json.loads((kb/"preview-journey.json").read_text())
    assert journey["engine"]==story["engine"] and journey["mode"]=="mock-dom-real-engine"
    assert [x["lang"] for x in journey["runs"]]==["zh","en"]
    for i,x in enumerate(journey["runs"]):
        assert x["guildChanges"]==2
        assert x["sent"]>=5 and x["priority"]==i+2
        assert x["retreat"]==[bool(i)]*2 and x["ending"]==i*2
        assert x["events"]==24 and x["surveys"]==6 and x["ports"]==5 and not x["apiCalls"]
        assert len(x["rescues"])==3 and (not i or x["rescues"]==[2]*3)
        assert x["quests"]==[[i]*3 for _ in range(3)]
    letters=json.loads((kb/"preview-letters.json").read_text())
    assert letters["engine"]==story["engine"] and not letters["calls"] and letters["replayBlocked"]
    assert sorted(l["thread"] for l in letters["letters"])==list(range(6))
    assert all(x["xpGain"]==4 and x["delivered"]<=letters["tick"] for x in letters["letters"])
    assert len(letters["staff"])==5 and len(letters["letters"])==6
    repeats=json.loads((kb/"preview-letter-retries.json").read_text())["runs"]
    assert len(repeats)==3
    for row in repeats:
        assert row["engine"]==story["engine"] and not row["calls"] and row["replayBlocked"]
        assert sorted(x["thread"] for x in row["letters"])==list(range(6))
        assert all(x["xpGain"]==4 and x["delivered"]<=row["tick"] for x in row["letters"])
        assert all(0<=k<5 and a<b<=row["tick"] for k,a,b in row.get("shiftChanges",[]))
    for i,w in enumerate(letters["staff"]):
        jobs=[x for x in letters["letters"] if x["port"]==i]
        assert w["met"]==[sum(x["courier"]==k for x in jobs) for k in range(3)]
        assert jobs and jobs[-1]["courier"]==w["last"] and jobs[-1]["delivered"]+720==w["until"]
    from check_long_run import check as check_long
    long=check_long(info["source"])
    from check_watch import check as check_watch
    boards=check_watch()
    from check_guild import check as check_guild
    comparisons=check_guild()
    from check_pledges import check as check_pledges
    promises=check_pledges()
    from check_delivery import check as check_delivery
    from check_market import check as check_market
    decisions=check_market(sha(bundle.read_bytes()))
    from check_dispatch import check as check_dispatch
    decisions["dispatch"]=check_dispatch()
    from policy.seasons import study
    decisions["seasons"]=study(True)
    delivery=check_delivery()
    from policy.campaign import run as check_campaign
    ledger=check_campaign()
    historical=json.loads((kb/"preview-policy.json").read_text())
    assert historical["source"]==info["source"] and historical["paidCalls"]==0
    assert historical["historical"]["valid"]<=historical["historical"]["recordedCalls"]
    audio=json.loads((kb/"preview-audio.json").read_text())
    assert audio["engine"]==story["engine"] and audio["ui"]==inventory["sourceFiles"]["ui/voyage.js"]
    assert audio["sampleRate"]==48000 and audio["seconds"]==15
    assert audio["runs"]["muted"]["peak"]==audio["runs"]["hidden"]["peak"]==0
    assert all(0<=r["peak"]<1 for r in audio["runs"].values())
    guild=json.loads((kb/"preview-guild.json").read_text())
    assert guild["engine"]==story["engine"] and guild["previous"]=="0e1154a170cf37ebf54dd42b46852bc2616125c465737afc0280225d1667615b"
    assert guild["migration"]==[6,11] and guild["oldWriteBlocked"] and guild["pausedAcrossDay"]
    assert guild["recovered"] and guild["replayBlocked"] and guild["newSeason"]==2 and not guild["calls"]
    assert guild["before"]["first"]==guild["after"]["first"]==guild["patron"]==1
    assert guild["after"]["funding"][1]==guild["before"]["funding"][1]>=240 and guild["after"]["funding"][4]>=240
    assert guild["before"]["days"]<guild["after"]["days"] and guild["after"]["revision"]==3
    supply=json.loads((kb/"preview-supply.json").read_text())
    assert supply["engine"]==story["engine"] and supply["previous"]=="d1f24dd5b14e9e982b536d41335d8e77863c198c88790e6181da67376cdfe87c"
    assert supply["migration"]==[4,11] and supply["oldWriteBlocked"] and not supply["calls"]
    assert supply["matchesControl"] and supply["replayBlocked"] and supply["remaining"]>0
    assert supply["tick"]<supply["delivered"]<=supply["pausedAt"] and supply["received"]==5 and supply["port"]==4
    interruption=json.loads((kb/"preview-interruption.json").read_text())
    assert interruption["engine"]==story["engine"] and not interruption["calls"]
    assert interruption["temporaryWriteRejected"] and interruption["primaryUnchanged"]
    assert interruption["herbsAdded"]==4 and interruption["checkpoint"]<interruption["recoveredArrival"]
    resume=json.loads((kb/"preview-resume.json").read_text())
    assert resume["engine"]==story["engine"] and resume["oldEngine"]==upgrade["fromEngine"]
    assert resume["signal"]<resume["carryTick"]<resume["pausedAt"]
    assert resume["matchedUninterrupted"] and resume["repaid"] and not resume["calls"]
    assert resume["legacyFull"]==[24,6,None]
    assert all(r["cleared"] for r in story["encounters"]) and len(story["encounters"])==2
    fleet=story["fleet"]
    assert fleet["on_time"]==[True,False] and all(fleet["delivered"]) and sum(fleet["cargo"].values())==0
    branches=json.loads((kb/"preview-branches.json").read_text())
    assert branches["engine"]==story["engine"] and len(branches["paths"])==4
    assert {p["ending"] for p in branches["paths"]}=={0,1,2}
    for i,p in enumerate(branches["paths"]):
        assert p["branch"]==i and p["calls"]==0
        assert p["arrival"]==[[True,False],[False,True],[True,False],[True,True]][i]
        a,b,c,d=p["followups"]
        assert a["route"]==p["arrival"][1] and b["clinic"]==p["arrival"][0]
        assert c["boats"]==int(i!=3) and d["favor"]==int(i==2)
    endurance=[]
    for f in sorted((root/"target").glob("endurance-*/samples.jsonl")):
        rows=[json.loads(s) for s in f.read_text().splitlines()]
        if not rows or rows[0].get("engine")!=story["engine"]:continue
        samples=[r for r in rows if r["stage"]=="sample"]
        if not samples:continue
        def instant(r):return datetime.datetime.fromisoformat(r["time"].replace("Z","+00:00"))
        duration=(instant(samples[-1])-instant(rows[0])).total_seconds()
        current=(datetime.datetime.now(datetime.timezone.utc)-instant(samples[-1])).total_seconds()
        gaps=[(instant(b)-instant(a)).total_seconds() for a,b in zip(samples,samples[1:])]
        advancing=all(a["tick"]<b["tick"] for a,b in zip(samples,samples[1:]))
        single=len(set(s["pid"] for s in samples))==1
        clean=duration>=86400 and max(gaps,default=0)<400 and advancing and single and samples[-1]["history"]==24 and samples[-1]["surveys"]==6
        clean=clean and samples[-1].get("rescues")==3
        clean=clean and samples[-1].get("boards")==5 and samples[-1].get("quests")==[3,3,3]
        clean=clean and samples[-1].get("guildGold",0)>=240 and samples[-1].get("guildDays",0)>0
        clean=clean and 0<samples[-1].get("kept",0)<=samples[-1].get("accepted",0)<=6
        reloads=[r for r in rows if r["stage"]=="reloaded"]
        cold=[r for r in rows if r["stage"]=="cold-reload"]
        clean=clean and len(reloads)>=23 and all(x["pid"]==samples[0]["pid"] and not x["calls"] for x in reloads)
        clean=clean and len(cold)==1 and cold[0]["matched"] and cold[0]["events"]==24 and not cold[0]["calls"]
        clean=clean and all(s.get("saved") and s.get("cloudCalls")==0 for s in samples)
        clean=clean and samples[-1].get("shipped",0)>0 and all(x.get("shipped",0)<=y.get("shipped",0) for x,y in zip(samples,samples[1:]))
        status="captured-needs-review" if rows[-1]["stage"]=="pass" and clean else "failed-or-incomplete" if current>420 or rows[-1]["stage"] in ("failure","pass","superseded") else "in-progress"
        points=[x["bytes"] for x in samples]
        endurance.append({"status":status,"seconds":int(duration),"samples":len(samples),"sameProcess":single,"moving":advancing,"maxGapSeconds":int(max(gaps,default=0)),"maxPrivateBytes":max(points),"medianPrivateBytes":statistics.median(points),"guildDays":samples[-1].get("guildDays"),"guildGold":samples[-1].get("guildGold"),"boards":samples[-1].get("boards"),"lastTick":samples[-1]["tick"],"events":samples[-1]["history"],"shipped":samples[-1].get("shipped")})
        endurance[-1].update(accepted=samples[-1].get("accepted"),kept=samples[-1].get("kept"))
        endurance[-1].update(reloads=len(reloads),coldRestart=bool(cold and cold[-1].get("matched")),zeroCalls=all(s.get("cloudCalls")==0 for s in samples))
    return {"version":info["version"],"archive":sha(bundle.read_bytes()),"engine":story["engine"],
        "decisions":decisions,
        "componentNotices":len(bodies),"manualRightsReview":inventory["manualRightsReview"],
        "delivery":delivery,"campaignAudit":ledger,"pledges":promises,"referenceMixes":len(audio["runs"]),"referencePeak":audio["runs"]["allMax"]["peak"],
        "filesVerified":len(members),"httpEvents":len(story["history"]),"mainOptions":options["mainOptions"],"surveys":len(story["surveys"]),
        "rescues":len(rescues),"automaticRescues":sum(len(x["rescues"]) for x in cases),
        "offlineHintPairs":sum(x["pairs"] for x in policy_samples.values()),
        "economySteps":len(accounts)*flows["steps"],"missingMealDebits":sum(len(x["lostDebits"]) for x in accounts),
        "worstShortageRecovery":max(max(x["recoveredAt"]) for x in accounts if x["shortage"]),
        "lateRescuesByDifficulty":[sum(r[2] for x in cases if x["difficulty"]==d for r in x["rescues"]) for d in range(3)],
        "rescueRestoredAt":resume["carryTick"],"rescueMatchesControl":resume["matchedUninterrupted"],
        "campaignCases":len(cases),"lateByDifficulty":late,"branchesVerified":len(branches["paths"]),
        "cloudCalls":story["calls"],"migrationAndRollback":upgrade["receipts"],
        "mockDomRoutes":[x["lang"] for x in journey["runs"]],"lettersDelivered":len(letters["letters"]),
        "restoredTick":interruption["checkpoint"],"dependencyNoticeGroups":len(inventory["rustTargetDependencies"])+len(inventory["desktopPackages"]),
        "syntheticCampaigns":len(trials),"syntheticTotals":totals,"personaTraces":len(personas["runs"]),
        "automaticPersonalQuests":sum(len(x["callings"]) for x in cases),
        "recentUpgrade":craft["migration"],"sponsorTransferred":craft["credited"],"legacyExperience":craft["nextXP"],
        "manualStages":[sum(len(q) for q in x["quests"]) for x in journey["runs"]],
        "guildComparison":comparisons,"guildUpgrade":guild["migration"],"guildRecoveredAt":guild["checkpoint"],
        "letterRetries":len(repeats),"shiftChanges":sum(len(r.get("shiftChanges",[])) for r in repeats),
        "watch":boards,"supplyUpgrade":supply["migration"],"shipmentRestoredAt":supply["tick"],"accelerated":long,
        "endurance":endurance,"commercialReleaseApproved":False}
def frozen_check():
    import tempfile,subprocess,sys,shutil
    archive=root/"dist/Soulwild-0.8.5-preview-source.zip"
    assert __debug__ and sha(archive.read_bytes())=="ae5a60a42714b32e09690a13c9c4c6956e03e8ae82eb56e3bff06fa84b659131"
    with tempfile.TemporaryDirectory(prefix="sw-old-release-") as temp:
        base=Path(temp)/"soulwild"
        with zipfile.ZipFile(archive) as z:
            assert all((Path(temp)/item).resolve().is_relative_to(base) for item in z.namelist())
            z.extractall(temp)
        dist=base/"dist"
        dist.mkdir(exist_ok=True)
        for label,digest in [
            ("0.8.5","2887dde1d5b5c57497765b99d6da4a14e9bc1fde29dfe26cd75734a049d86a39"),
            ("0.8.4","79fb8be59f55455e71290be7295de72105cac49ad0a8a2e0b2359588e7e61e6b")]:
            name=f"Soulwild-{label}-preview.zip"
            src=root/"dist"/name
            assert sha(src.read_bytes())==digest
            shutil.copyfile(src,dist/name)
            with zipfile.ZipFile(dist/name) as z:z.extractall(dist)
        return json.loads(subprocess.check_output([sys.executable,"-B","tests/verify_release.py"],cwd=base))
if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--record",action="store_true")
    parser.add_argument("--frozen",action="store_true",help="Use the pinned 0.8.5 source ZIP instead of the working tree")
    args=parser.parse_args()
    if args.frozen and args.record:parser.error("Frozen review is read-only")
    if not __debug__:raise SystemExit("Enable assertions")
    result=json.dumps(frozen_check() if args.frozen else check(),indent=2)
    if args.record:(kb/"preview-verification.json").write_text(result+"\n",encoding="utf8")
    print(result)

