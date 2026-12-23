"""Real 0.18.0 epilogue to disaster relief, no changes to the fixture."""
import hashlib,json,os,sys,tempfile,subprocess,zipfile
from pathlib import Path
from forge_live import root,engine,key,wait,reject
from upgrade_desktop import BASELINES
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def people(s):return s["voyage"]["living"]["villages"]["society"]

with tempfile.TemporaryDirectory(prefix="sw-relief-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    version,digest=BASELINES[32]
    old=root/f"dist/Soulwild-{version}.zip"
    previous=Path(tmp)/"previous.exe"
    save=Path(tmp)/"check.slot1.json"
    with zipfile.ZipFile(old) as z:
        blob=z.read(old.stem+"/Engine.exe")
        assert hashlib.sha256(blob).hexdigest()==digest
        previous.write_bytes(blob)
    with engine(previous,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=False,expeditions=True,
             delegate_letters=True,livelihoods=True,villages=True,society=True)

        s=call()
        call("Enterprise",**key(s),order=dict(kind="reserve",port=4,site=2,revision=0,mode=0,tick=0))
        call("Auto",instance=s["voyage"]["id"],value=True)
        call("Speed",value=8)
        before=wait(call,lambda s:s["voyage"]["event"]==25 and not s["speed"])
        if before["tick"]<5800:
            call("Speed",value=8)
            wait(call,lambda s:s["tick"]>=5800)
            call("Speed",value=0)
            before=call()
        assert before["tick"]//360 in (16,17)
        b=people(before)["stores"][0]
        assert b["made"]>b["used"]
    raw=save.read_bytes()
    assert json.loads(raw)["schema"]==32
    trials=[]
    for lang in ("zh","en"):
        save.write_bytes(raw)
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            first=call()
            assert before["voyage"]==first["voyage"]
            assert "incidents" not in people(first)
            assert [18,4,1] in first["villageInfo"]["warnings"]
            def browser(stage):
                subprocess.run(["node","tests/hazards_browser.cjs",lang,stage],cwd=root,check=True,timeout=50)
            browser("forecast")
            paid=call()
            assert first["voyage"]["ledger"]["gold"]-paid["voyage"]["ledger"]["gold"]==(3 if lang=="en" else 0)
            if lang=="en":reject(call,"Enterprise",**key(paid),order=dict(kind="protect",tick=paid["tick"],port=4))
            call("Speed",value=8)
            wait(call,lambda s:s["tick"]>=6480)
            call("Speed",value=0)
            final=call()
            r,=[r for r in people(final)["incidents"]["recent"] if r["kind"]==1 and r["day"]==18]
            assert r["k"]==4 and r["sheltered"]==(lang=="en")
            assert r["aid"]&(1<<2)
            assert people(final)["stores"][0]["used"]==b["used"]+1
            trials.append(r)
            browser("history")
        assert json.loads(save.read_bytes())["schema"]==51
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert final["voyage"]==call()["voyage"]
        print("PASS",lang,r,flush=True)
    a,b=trials
    assert a["decline"]>b["decline"] and sum(a["lost"])>sum(b["lost"]) and a["patients"]>b["patients"]
    print("PASS both branches, actual supplies consumed and reloaded")
