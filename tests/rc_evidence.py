"""Reconcile the local evidence files against the exact engine, QA drivers and source tree.
Does not sign, authorize release, launch a game, access user profiles or use online services.
"""
import hashlib,json,subprocess,sys
from package_audit import root,version,save_format,audit
from upgrade_desktop import BASELINES,PATCH_30
from story_options import audit as check_options
from rc_screen import validate as check_screen
if not __debug__:raise RuntimeError("Enable assertions")
def digest(name):return hashlib.sha256((root/"tests"/name).read_bytes()).hexdigest()
def read(kind):
    p=root/f"knowledge_base/qa/rc{version.replace('.','').lstrip('0')}-{kind}.json"
    return json.loads(p.read_bytes())

def check_wild_campaign(doc,engine,archive):
    assert doc["engine"]==engine and doc["archive"]==archive
    assert doc["version"]==version and doc["saveFormat"]==save_format
    assert doc["script"]==digest("tidewilds_campaign.py")
    runs=doc["runs"]
    assert [(r["difficulty"],r["seed"]) for r in runs]==[(0,741),(1,19),(2,49283)]
    assert any(r["retry"] for r in runs)
    assert {n for r in runs for n in r["traditions"] if n}=={1,2,3}
    for row in runs:
        assert 9<=row["firstEvent"]<25 and 4<=row["interrupted"]<=12
        assert row["firstEnding"] in (0,1,2) and row["secondEnding"] in (0,1,2)
        assert row["restarts"]==3 and row["secondDay"]>=row["day"]>=40 and not row["cloudCalls"]
        assert len(row["traditions"])==len(row["levels"])==5
        assert all((n==k==0) or (0<n<=3 and 0<k<=3) for n,k in zip(row["traditions"],row["levels"]))

def check_wilds(doc,engine,archive):
    assert doc["engine"]==engine and doc["archive"]==archive
    assert doc["version"]==version and doc["saveFormat"]==save_format
    assert (doc["previous"],doc["previousEngine"])==BASELINES[51]
    assert doc["scripts"]=={n:digest(n) for n in ("tidewilds_live.py","tidewilds_browser.cjs")}
    assert len(doc["won"])==len(doc["levels"])==len(doc["charters"])==5 and doc["won"][0]
    assert doc["levels"][0]>0 and len(doc["automatic"])==4
    assert all(1<=n<=12 and (n==12 or not won) for n,won in zip(doc["automatic"],doc["won"][1:]))
    for level,kind,won in zip(doc["levels"],doc["charters"],doc["won"]):
        assert (level==kind==0) or (won and level in (1,2,3) and kind in (1,2,3))
    assert len(doc["skills"])==len(doc["inherited"])==3 and max(map(max,doc["skills"]))>=3
    for xp,after in zip(doc["skills"],doc["inherited"]):
        assert len(xp)==3 and all(0<=n<=9 for n in xp)
        assert after==[3 if max(xp)>=3 and i==xp.index(max(xp)) else 0 for i in range(3)]

def check_sunletters(doc,engine,archive):
    assert doc["engine"]==engine and doc["archive"]==archive
    assert doc["version"]==version and doc["saveFormat"]==save_format
    assert (doc["previous"],doc["previousEngine"])==BASELINES[50]
    assert doc["scripts"]=={n:digest(n) for n in ("sunletters_live.py","sunletters_browser.cjs")}
    assert [(r["lang"],r["choices"]) for r in doc["routes"]]==[("en","20000"),("zh","21111"),("zh","20101")]
    for i,r in enumerate(doc["routes"]):
        assert len(r["votes"])==5 and all(len(v)==3 and set(v)<={0,1} for v in r["votes"])
        expected=[int(sum(v)>=2) if c=="2" else int(c) for v,c in zip(r["votes"],r["choices"])]
        assert r["results"]==expected
        assert r["seal"]==i==(0 if sum(expected)<2 else 1 if sum(expected)>3 else 2)
        assert r["inherited"]==1<<i

def verify():
    package=audit(root/f"dist/Soulwild-{version}-playtest")
    assert package==read("package")
    h=package["files"]["Engine.exe"]
    from rc_return import validate
    validate(read("return"),h,package["zipSha256"])
    check_sunletters(read("sunletters"),h,package["zipSha256"])
    check_wilds(read("wilds"),h,package["zipSha256"])
    check_wild_campaign(read("wild-campaign"),h,package["zipSha256"])
    windows,story,offline,buildings=[read(x) for x in ("windows","story","offline","buildings")]
    for doc in (windows,story,offline):
        assert doc["version"]==version and doc["saveFormat"]==save_format
        assert doc.get("zipSha256",doc.get("archive"))==package["zipSha256"]
    for doc in (story,offline,buildings):
        assert doc["engine"]==h
    for doc in (windows,story):
        assert doc["scripts"] and all(digest(n)==x for n,x in doc["scripts"].items())
    assert {"interruption.py","rc_story.py","letters.py","story_options.py","rollback_write.py","isolated_port.py"}<=set(story["scripts"])
    assert {"rc_windows.py","upgrade_desktop.py","steam_live.py","webview_host.py","snapshot_live.py"}<=set(windows["scripts"])
    baselines={**BASELINES,30:PATCH_30}
    assert windows["baselines"]==[dict(schema=n,build=v,engineSha256=sha,slots=3) for n,(v,sha) in sorted(baselines.items())]
    assert "snapshot restore across three interruptions" in windows["checks"]
    assert "borderless restore and opt-in background pause" in windows["checks"]
    assert windows["previewOnly"] and not any(windows[k] for k in ("wallClockSoak","realPlatformTested","cleanMachinesTested"))
    assert all(story[k]["engine"]==h for k in ("options","letters","rollback","interruption"))
    assert check_options(story["options"]["routes"])==story["options"]["mainOptions"]==51
    assert {r["decisions"][-1] for r in story["options"]["routes"]}=={0,1,2}
    assert sorted(r["thread"] for r in story["letters"]["letters"] if r["xpGain"]==4)==list(range(6))
    assert story["letters"]["replayBlocked"] and not story["letters"]["calls"]
    i=story["interruption"]
    assert i["primaryUnchanged"] and i["temporaryWriteRejected"] and i["herbsAdded"]==4 and i["calls"]==0
    assert "save_hold_browser.cjs" in story["scripts"]
    assert [r["lang"] for r in story["saveHold"]]==["zh","en"]
    for hold in story["saveHold"]:
        assert hold["tick"]>0 and hold["cloudCalls"]==0 and hold["purchases"]==1
        assert hold["goldBefore"]-hold["goldAfter"]==hold["price"]>0
        assert hold["rejectedStaleRetries"]==2 and hold["rejectedOtherActions"]==3
        assert hold["stayedPaused"] and hold["failedPurchaseNotReplayed"] and hold["initialSaveUnchanged"]
    r=story["rollback"]
    assert r["attempts"]==3 and r["after"]==[3,3,2] and r["recovered"] and r["replayRejected"] and r["beforeGold"]-r["afterGold"]==5
    check_screen(read("screen"),h,package["zipSha256"])
    from rc_paired import validate as check_paired
    check_paired(read("paired"),h,package["zipSha256"])
    budget=read("budget")
    assert budget["engine"]==h and budget["archive"]==package["zipSha256"]
    assert budget["script"]==digest("rc_budget.py") and budget["version"]==version and budget["saveFormat"]==save_format
    assert budget["synthetic"] and not budget["providerBillingVerified"]
    assert [r["scenario"] for r in budget["trials"]]==["legacy","pending","unpriced","nearLimit","customCap"]
    assert all(r["steps"]>=1 and r["samples"]>=7 and r["callsAdded"]==0 for r in budget["trials"])
    assert digest("rc_offline.py")==offline["script"]
    assert not any(offline[k] for k in ("webview","physicalDisconnect","continuousCapture","billingChecked","releaseApproved"))
    assert [r["reload"] for r in offline["runs"]]==[False,True,False,True]
    for n,r in enumerate(offline["runs"]):
        assert r["cloudCalls"]==r["otherObservedEndpoints"]==0
        assert r["samples"]>=2 and r["rows"]["ESTABLISHED"]==r["samples"]==r["rows"]["LISTEN"]
        assert (r["port"]==4390 if n<2 else r["port"]==4394 and r["history"]==24)
        if n%2:assert all(r[k]==offline["runs"][n-1][k] for k in ("tick","ending","history"))
    assert buildings["script"]==digest("buildings_live.py") and buildings["runner"]==digest("isolated_port.py")
    assert buildings["cloudCalls"]==0 and len(buildings["runs"])==8
    built=[(family,n) for run in buildings["runs"] for family,n,k,w,m,d in run["orders"]
           if k in range(5) and w>0 and m>0 and d in (2,3)]
    assert len(built)==60 and set(built)=={(f,n) for f,limit in (("cost",4),("guild",24),("reserves",32)) for n in range(limit)}
    subprocess.run([sys.executable,"-B","tests/matrix_report.py","--check"],cwd=root,check=True)
    subprocess.run([sys.executable,"-B","tests/event_inventory.py"],cwd=root,check=True)
    subprocess.run([sys.executable,"-B","tests/rc_field.py"],cwd=root,check=True)
    subprocess.run([sys.executable,"-B","tests/rc_assets.py"],cwd=root,check=True)
    print("PASS",version,"ZIP, desktop, story and recovery, offline samples, 60 builds and simulated runs agree")
if __name__=="__main__":verify()
