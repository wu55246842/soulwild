"""Fit real survey posts from a pinned 0.23.0 save. No stock edits."""
import os,sys,tempfile,subprocess,json,hashlib,zipfile
from pathlib import Path
from forge_live import root,engine,wait,reject,key
from upgrade_desktop import BASELINES
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def society(s):return s["voyage"]["living"]["villages"]["society"]
def shop(s,k):return next(b for b in society(s)["guild"] if b["k"]==k)
def args(s,kind,**kw):return dict(**key(s),order=dict(kind=kind,tick=s["tick"],**kw))
def order(call,kind,**kw):call("Enterprise",**args(call(),kind,**kw))
def advance(call,t):
    call("Speed",value=8)
    wait(call,lambda s:s["tick"]>=t)
    call("Speed",value=0)
with tempfile.TemporaryDirectory(prefix="sw-fit-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    save=Path(tmp)/"check.slot1.json"
    version,digest=BASELINES[37]
    old=root/f"dist/Soulwild-{version}.zip"
    prev=Path(tmp)/"previous.exe"
    with zipfile.ZipFile(old) as z:
        blob=z.read(old.stem+"/Engine.exe")
        assert hashlib.sha256(blob).hexdigest()==digest
        prev.write_bytes(blob)
    with engine(prev,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=False,expeditions=True,
             delegate_letters=True,livelihoods=True,villages=True,society=True)
        order(call,"raid_plan",active=False)
        for port in (0,1):order(call,"guild",port=port,craft=20,revision=0,open=True)
        call("Auto",instance=call()["voyage"]["id"],value=True)
        advance(call,724)
        prior=call()
        print("Before",society(prior)["guild"],[p["stock"] for p in prior["voyage"]["ports"]],flush=True)
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert society(prior)["guild"]==society(call())["guild"]
        assert call()["villageInfo"]["toolPlans"][20]==[2,2,1,6]
        job=dict(port=0,craft=20,revision=1,batches=0)
        for mode in [0,1,2]:
            order(call,"govern",mode=mode)
            if mode!=2:reject(call,"Enterprise",**args(call(),"fit",**job))
        reject(call,"Enterprise",**args(call(),"fit",**{**job,"revision":3}))
        before=call()
        stale=args(before,"fit",**job)
        subprocess.run(["node","tests/tools_browser.cjs","fit"],cwd=root,timeout=65,check=True)
        reject(call,"Enterprise",**stale)
        reject(call,"Enterprise",**args(call(),"fit",**job))
        fitted=call()
        for k in (0,1):
            assert shop(fitted,k)["tool"]==dict(batches=1,used=0,last=0,extra=0,gain=0)
            for name,sign in (("stock",-1),("spent",1)):
                a,b=[s["voyage"]["ports"][k][name] for s in (before,fitted)]
                assert [sign*(j-i) for i,j in zip(a,b)]==[0,2,0,2,0]
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert call()["voyage"]==fitted["voyage"]
        for t in [1450,2450]:advance(call,t)
        after=call()
        print("After",society(after)["guild"],flush=True)
        for k in (0,1):
            b=shop(after,k)
            assert b["tool"]["used"]==b["tool"]["gain"]==1
            assert b["amount"]==2 and b["shifts"]==b["wages"]
            assert society(after)["era"]["quest"]["scouting"][k]==b["shifts"]+1
        assert not after["cloud"]["stats"]["calls"]
    assert json.loads(save.read_bytes())["schema"]==44
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert call()["voyage"]==after["voyage"]
        subprocess.run(["node","tests/tools_browser.cjs","used"],cwd=root,timeout=65,check=True)
        print("PASS real 0.23.0, both languages, authority, cost, two reboots, intel and no wear after demand")
