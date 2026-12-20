"""Integrity and consistency checks for the offline supplemental measurements."""
from pathlib import Path
import hashlib,json,statistics,zipfile
base=Path(__file__).resolve().parent
kb=base.parent
root=kb.parent
def read(f):return json.loads(f.read_bytes())
def digest(f):return hashlib.sha256(f.read_bytes()).hexdigest()
def review():
    release=read(kb/"preview-verification.json")
    inventory=read(kb/"preview-inventory.json")
    assert release["version"]=="0.8.5-preview" and release["engine"]==inventory["engine"]
    faults=read(base/"agent-faults-085.json")
    assert not faults["sent"] and faults["base"]==inventory["source"]
    for file,h in faults["scripts"].items():assert h==digest(base/file)
    assert len(faults["rows"])==32
    built=0
    for seed in (741,49283,0,4294967295):
        runs={x["scenario"]:x for x in faults["rows"] if x["seed"]==seed}
        assert len(runs)==8
        for name,n in dict(offline=0,timeout=3,rate_limit=3,rejected=1,invalid_island=3,request_limit=1,cost_reserve=1,malformed=3).items():
            x=runs[name]
            assert x["built"]==n==len(x["scheduled"]) and x["events"]==24
            assert x["failures"]+x["staleDropped"]==n
            if n==3:assert x["backoffSeconds"]==[30,60]
            if name in ("timeout","rate_limit","rejected","malformed"):assert x["unpriced"]==n
            if name in ("request_limit","cost_reserve"):assert x["staleDropped"]==1
            assert all(x[k]==runs["offline"][k] for k in ("ledger","tick","jobs","ending"))
            built+=n
    desktop=read(base/"desktop-run-085.json")
    s=desktop["summary"]
    assert s["engine"]==inventory["engine"] and s["archive"]==release["archive"]
    assert s["script"]==digest(base/"desktop_run.py")
    assert s["restored"] and s["calls"]==s["connectionsOutsideLoopback"]==0
    assert not any(s[k] for k in ("webview","framesMeasured","networkDisconnected","packetCapture"))
    rows=desktop["observations"]
    assert len(rows)==s["samples"] and len(rows)>=250
    assert all(a["elapsed"]<b["elapsed"] and a["tick"]<=b["tick"] and a["history"]<=b["history"] for a,b in zip(rows,rows[1:]))
    assert all(x["local"]>=1 and x["other"]==0 and x["private"]>0 for x in rows)
    assert s["peakPrivateBytes"]==max(x["private"] for x in rows)
    assert s["medianPrivateBytes"]==statistics.median(x["private"] for x in rows)
    assert s["events"]==rows[-1]["history"]==24 and rows[-1]["event"]==25
    assert rows[-1]["tick"]==s["tick"] and rows[-1]["elapsed"]==s["elapsed"]
    from field_choice import summarize
    choices=read(base/"field-choice-085.json")
    assert choices["base"]==inventory["source"] and len(choices["rows"])==72
    for file,h in choices["scripts"].items():assert h==digest(base/file)
    summary=summarize(choices["rows"])
    assert {str(i):d for i,d in summary.items()}==choices["summary"]
    assert [summary[i]["late"] for i in range(3)]==release["lateByDifficulty"]
    assert sum(x["alternatives"] for x in summary.values())==2502
    import pace
    assert pace.run()==read(base/"pace-085.json")
    assert release["componentNotices"]==inventory["checkedNoticeBodies"]==133
    assert release["decisions"]["dispatch"]["dispatches"]==3888
    assert release["decisions"]["dispatch"]["boards"]==read(kb/"preview-tactics.json")["summary"]
    assert release["manualRightsReview"]=="pending" and not release["commercialReleaseApproved"]
    probe=read(base/"stack-085.json")
    assert probe["source"]==inventory["source"] and probe["engine"]==inventory["engine"]
    bundles=read(base/"release-085.json")
    assert bundles["Soulwild-0.8.5-preview.zip"]["sha256"]==release["archive"]
    assert bundles["Soulwild-0.8.5-preview-source.zip"]["sha256"]==read(kb/"preview-rebuild.json")["snapshot"]
    assert digest(base/"stack_probe.py")==probe["script"]
    assert [r["test"] for r in probe["experiments"]]==["campaign","crews"]
    for r,n in zip(probe["experiments"],[120,1296]):
        assert [x["mib"] for x in r["rows"]]==[1,2,4,8]
        successes=[x for x in r["rows"] if not x["status"]]
        assert len({x["output"] for x in successes})==1
        assert all(x["matched"]==n for x in successes) and r["rows"][-1]["status"]==0
    return dict(syntheticCampaigns=len(faults["rows"]),requestsBuilt=built,requestsSent=faults["sent"],
                fieldOptions=sum(x["alternatives"] for x in summary.values()),
                desktopObservations=len(rows),elapsed=s["elapsed"],events=s["events"],restored=s["restored"])

def package():
    target=root/"dist/Soulwild-0.8.5-preview-qa.zip"
    files=[base/x for x in ("README.md","endurance_review.py","test_review.py","desktop_run.py","desktop-run-085.json",
        "agent_faults.py","agent_faults.rs","agent-faults-085.json","verify_supplement.py")]
    rebuilt=read(kb/"preview-rebuild.json")
    assert rebuilt["snapshot"]==digest(root/"dist/Soulwild-0.8.5-preview-source.zip")
    assert rebuilt["rebuiltOfflineEvents"]==24 and rebuilt["defaultSaveFiles"]==rebuilt["rebuiltCloudCalls"]==0
    files.extend(base/x for x in ("field_choice.py","field_choice.rs","field-choice-085.json"))
    files.extend(base/x for x in ("pace.py","pace-085.json","crossing.py","crossing.md","verify_crossing.py"))
    files.extend(kb/x for x in ("preview-dispatch.json","preview-branches.json","preview-survey-resume.json","preview-journey.json","preview-tactics-resume.json"))
    files.append(kb/"preview-tactics.json")
    files.extend([base/"stack-085.json",base/"stack_probe.py"])
    files.extend([base/"release-085.json",base/"release_bundle.py"])
    assert rebuilt["dispatchCampaignsReproduced"]==648 and rebuilt["tacticsReproduced"]==72
    files.extend(kb/x for x in ("preview-rebuild.json","preview-verification.json","preview-inventory.json","preview-expeditions.json"))
    expected={p.relative_to(kb).as_posix():p.read_bytes() for p in files}
    if not target.exists():
        with zipfile.ZipFile(target,"x",zipfile.ZIP_DEFLATED) as z:
            for name,data in expected.items():z.writestr(name,data)
    with zipfile.ZipFile(target) as z:
        assert sorted(z.namelist())==sorted(expected)
        for name,data in expected.items():assert z.read(name)==data
    print(target.name,digest(target))
if __name__=="__main__":
    import sys
    if not __debug__:raise SystemExit("Run without -O")
    print(review())
    if "--pack" in sys.argv:package()
