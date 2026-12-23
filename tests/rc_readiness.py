"""Read-only release gap report for the local playtest. Never submits or approves a build."""
import argparse,hashlib,json,re,sys
from pathlib import Path
from package_audit import root,version,save_format
if not __debug__:raise RuntimeError("Enable assertions")

qa=root/"knowledge_base"/"qa"
prefix="rc"+version.replace(".","").lstrip("0")+"-"
gaps={
    "R01":("windows field","两台干净设备独立安装、运行、清理与保存验证"),
    "R02":("story screen offline field return","断网真人通关、时长分布及原始记录"),
    "R03":("story events buildings matrix paired sunletters wilds wild-campaign","关系选择与替代路径体验复核"),
    "R04":("field","十位独立玩家的 8、7、6 三项结果与改版对照"),
    "R05":("story windows return","隔离机真实空间耗尽、系统中断和恢复复核"),
    "R06":("matrix field","最低设备确认及 1080p 实际呈现和输入轨迹"),
    "R07":("field matrix","独立设备连续 24 小时、实际断网与桌面重启"),
    "R08":("assets screen field sunletters wilds","双语界面、输入、音量、后台、实际听测"),
    "R09":("budget offline","实际断网复核与服务商费用核对"),
    "R10":("package assets windows","人工授权、签名及更新回退审核"),
    "R11":("field story budget matrix return","独立事故复核、现场缺陷清单与负责人签验"),
}
categories=set("package windows story buildings offline budget screen field assets matrix events paired return sunletters wilds wild-campaign".split())

def sha(data):return hashlib.sha256(data).hexdigest()

def validate_issues(rows):
    seen=set()
    assert isinstance(rows,list) and rows
    for row in rows:
        key=row["id"]
        assert re.fullmatch("SW-[0-9]{4,7}",key) and key not in seen
        seen.add(key)
        assert row["severity"] in {"P0","P1","P2","P3"}
        assert row["state"] in ("OPEN","LOCAL_RETEST")
        assert all(isinstance(row[k],str) and row[k].strip() for k in
                   ("owner","found","source","steps","expected","actual","impact","action"))
        assert re.fullmatch(r"[0-9]{2}-[a-z0-9-]+\.md",row["source"])
        assert (qa.parent/row["source"]).is_file()
        assert row["gates"] and set(row["gates"])<=gaps.keys()
        assert (row["test"] in categories if row["state"]=="LOCAL_RETEST" else row["test"] is None)
    # These incidents cannot disappear or be reclassified by changing one JSON file.
    for key,level in [("SW-0001","P0"),("SW-0002","P0"),("SW-0003","P1")]:
        r=next((r for r in rows if r["id"]==key),None)
        assert r and r["state"]=="OPEN" and r["severity"]==level and "R11" in r["gates"]
    assert {r["id"]:r["test"] for r in rows if r["state"]=="LOCAL_RETEST"}=={
        "SW-0004":"story","SW-0005":"budget","SW-0006":"matrix","SW-0007":"return","SW-0008":"matrix"}

def report():
    issues=(qa/"issues.json").read_bytes()
    rows=json.loads(issues)
    validate_issues(rows)
    raw={k:(qa/(prefix+k+".json")).read_bytes() for k in sorted(categories)}
    docs={k:json.loads(b) for k,b in raw.items()}
    package=docs["package"]
    archive=package["zipSha256"]
    engine=package["files"]["Engine.exe"]
    assert package["version"]==version and package["saveFormat"]==save_format
    assert all(re.fullmatch("[0-9a-f]{64}",h) for h in [engine,archive])
    assert package["manualRightsReview"]=="pending" and not package["signed"]
    assert package["realSteamReview"]=="pending"
    for name in ("windows","story","offline","screen","assets","budget","paired","sunletters","wilds"):
        doc=docs[name]
        assert doc["version"]==version and doc["saveFormat"]==save_format
        assert doc["zipSha256" if name=="windows" else "archive"]==archive
        if name!="windows":assert doc["engine"]==engine
    from rc_evidence import check_sunletters,check_wilds,check_wild_campaign
    check_wild_campaign(docs["wild-campaign"],engine,archive)
    check_wilds(docs["wilds"],engine,archive)
    check_sunletters(docs["sunletters"],engine,archive)
    assert docs["buildings"]["engine"]==engine
    field=docs["field"]
    assert field["blank"]["engine"]==field["smoke"]["engine"]==engine and field["blank"]["archive"]==archive
    lab=field["labInputs"]
    assert lab["inputsChecked"] and not lab["independentBuild"] and lab["sources"]>100
    assert lab["tests"]>=299 and lab["deps"]==package["rust"]
    rights=field["blank"]["rights"]
    inventory=package["componentInventory"]
    assert rights["pending"]==rights["total"]==len(inventory["desktop"])+len(inventory["cargo"])+7
    assert not (rights["authorityVerified"] or rights["reviewed"] or rights["holds"])
    assert len(inventory["cargo"])==package["rust"]
    assert sum(len(row["notices"]) for group in ("cargo","desktop") for row in inventory[group])==package["noticeCount"]
    assert not any(field[k] for k in ("humanParticipants","wallClockSoak","releaseApproved"))
    assert not docs["windows"]["realPlatformTested"] and not docs["windows"]["cleanMachinesTested"]
    assert not docs["matrix"]["hardwareCertification"] and not docs["matrix"]["wallClockSoak"]
    assert not docs["budget"]["providerBillingVerified"] and not docs["offline"]["physicalDisconnect"]
    assert not docs["screen"]["humanReview"] and not docs["screen"]["listeningTest"]
    fixes=docs["story"]["saveHold"]
    assert {r["lang"] for r in fixes}=={"zh","en"}
    assert all(r["stayedPaused"] and r["initialSaveUnchanged"] and r["purchases"]==1 and r["failedPurchaseNotReplayed"] for r in fixes)
    assert len(docs["budget"]["trials"])==5 and all(r["callsAdded"]==0 for r in docs["budget"]["trials"])
    from rc_return import validate
    validate(docs["return"],engine,archive)
    rounds=docs["matrix"]["seasonTransfers"]
    assert rounds["dockOffsets"]==33 and rounds["daysAfter"]==4
    assert set(rounds["bySeed"])=={"741","19","49283"}
    assert all(sum(x.values())==24 and min(x.values())>0 for x in rounds["bySeed"].values())
    dry=docs["matrix"]["drydock"]
    assert len(dry)==12 and all(not any(r["dock"]["held"]) for r in dry)
    for r in rows:
        if r["test"]:r.update(retested=version,receipt=sha(raw[r["test"]]))
    gates={k:dict(status="pending",remaining=gap,local=s.split(),
        issues=[r["id"] for r in rows if k in r["gates"]]) for k,(s,gap) in gaps.items()}
    assert categories==set().union(*(r["local"] for r in gates.values()))
    return dict(version=version,engine=engine,archive=archive,saveFormat=save_format,
        releaseApproved=False,candidate=False,source="local-automated-only",realPlatform=False,
        blockers=[r["id"] for r in rows if r["state"]=="OPEN" and r["severity"] in ("P0","P1")],
        localRetestNeedsReview=[r["id"] for r in rows if r["state"]=="LOCAL_RETEST"],
        issues=rows,gates=gates,inputs={**{k:sha(b) for k,b in raw.items()},"issues":sha(issues),
            "review":sha(Path(__file__).read_bytes()),"verifier":sha((root/"tests/rc_evidence.py").read_bytes())})

def self_test():
    source=json.loads((qa/"issues.json").read_bytes())
    validate_issues(source)
    for bad in [source[1:],source+[source[1]],*[source[:i]+[dict(source[i],**edit)]+source[i+1:] for i,edit in
        [(1,{"severity":"P3"}),(2,{"state":"LOCAL_RETEST"}),(3,{"test":"assets"}),
         (4,{"owner":""}),(0,{"gates":["R11","R12"]}),(0,{"source":"../../README.md"})]]]:
        try:validate_issues(bad)
        except AssertionError:continue
        raise AssertionError("Invalid issue list accepted")

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    group=parser.add_mutually_exclusive_group()
    group.add_argument("--record",action="store_true")
    group.add_argument("--self-test",action="store_true")
    args=parser.parse_args()
    self_test()
    if args.self_test:
        print("PASS issue retention and false closure checks")
        sys.exit(0)
    path=qa/(prefix+"readiness.json")
    if args.record:
        import rc_evidence
        rc_evidence.verify()
        path.write_bytes((json.dumps(report(),ensure_ascii=False,indent=2)+"\n").encode())
    state=report()
    assert json.loads(path.read_bytes())==state
    print("Release blocked:",state["blockers"],"Local retests:",state["localRetestNeedsReview"])
    print("PASS evidence index only. No release approval.")
