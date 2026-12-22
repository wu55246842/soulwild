"""Migrate a real endgame and inspect the three drydock phases without editing the save."""
import hashlib,json,os,sys,subprocess,tempfile,zipfile
from pathlib import Path
from forge_live import engine,key,root,reject,wait
from upgrade_desktop import BASELINES
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def firm(a):return a["voyage"]["living"]["villages"]["society"]
def dock(a):return firm(a)["mutual"]["dock"]
def ui(lang,phase):
    subprocess.run(["node","--v8-pool-size=1","tests/drydock_browser.cjs",lang,phase],cwd=root,check=True,timeout=65)
def to_day(call,day):
    while firm(call())["era"]["day"]<day:
        state=call()
        assert state["tick"]<(day+1)*360
        if not state["speed"]:call("Speed",value=8)
        wait(call,lambda a:not a["speed"] or a["tick"]>=state["tick"]+720 or firm(a)["era"]["day"]>=day)
    call("Speed",value=0)
    assert firm(call())["era"]["day"]==day
with tempfile.TemporaryDirectory(prefix="sw-dock-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    save=Path(tmp)/"check.slot1.json"
    tag,digest=BASELINES[47]
    old=root/f"dist/Soulwild-{tag}.zip"
    prev=Path(tmp)/"previous.exe"
    with zipfile.ZipFile(old) as z:
        blob=z.read(old.stem+"/Engine.exe")
        assert hashlib.sha256(blob).hexdigest()==digest
        prev.write_bytes(blob)
    with engine(prev,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,expeditions=True,
             delegate_letters=True,livelihoods=True,villages=True,society=True)
        to_day(call,30)
        before=call()
    assert json.loads(save.read_bytes())["schema"]==47
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert call()["voyage"]==before["voyage"] and before["voyage"]["event"]==25
        def issue(k,n,r):return dict(kind="drydock",firm=k,plan=n,revision=r,tick=call()["tick"])
        def mode(n):call("Enterprise",**key(call()),order=dict(kind="govern",tick=call()["tick"],mode=n))
        mode(1)
        reject(call,"Enterprise",**key(call()),order=issue(1,0,0))
        ui("en","watch")
        mode(2)
        money=call()["voyage"]["ledger"]
        ui("zh","start")
        reject(call,"Enterprise",**key(call()),order=issue(0,1,2))
        reject(call,"Enterprise",**key(call()),order=issue(1,2,1))
        ui("en","hire")
        reject(call,"Enterprise",**key(call()),order=issue(2,2,3))
        paid=call()["voyage"]["ledger"]
        assert [money[k]-paid[k] for k in ("wood","ore","gold")]==[3,2,24]
        to_day(call,32)
        ui("en","active")
        active=call()
        assert dock(active)["held"][0]>0 and dock(active)["blocked"]==0
    assert json.loads(save.read_bytes())["schema"]==50
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert call()["voyage"]==active["voyage"]
        to_day(call,54)
        result=call()
        d=dock(result)
        assert d["held"]==[0]*3 and d["plans"]==[1,2,0] and all(d["surveyed"])
        assert d["clean"]==int(all(d["passed"]))
        assert not result["cloud"]["stats"]["calls"]
        ui("zh","review")
        print("PASS complete",d,flush=True)
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert call()["voyage"]==result["voyage"]
        print("PASS format 47 migration, deposits, reload, payments and expiry")
