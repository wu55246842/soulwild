"""Offline paid shifts. The first two ports employ surveyors while raids are on hold."""
import os,sys,tempfile,subprocess,json
from pathlib import Path
from forge_live import root,engine,wait,reject,key
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def people(s):return s["voyage"]["living"]["villages"]["society"]
def order(call,kind,invalid=False,**kw):
    s=call()
    args=dict(**key(s),order=dict(kind=kind,tick=s["tick"],**kw))
    if invalid:reject(call,"Enterprise",**args)
    else:call("Enterprise",**args)
def browser(*args):
    subprocess.run(["node","tests/trades_browser.cjs",*args],cwd=root,check=True,timeout=80)
with tempfile.TemporaryDirectory(prefix="sw-shifts-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    save=Path(tmp)/"check.slot1.json"
    job=dict(port=0,craft=20,revision=0,open=True)
    with engine(exe,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=False,expeditions=True,
             delegate_letters=True,livelihoods=True,villages=True,society=True)
        for mode in [0,1,2]:
            order(call,"govern",mode=mode)
            if mode!=2:order(call,"guild",True,**job)
        order(call,"raid_plan",active=False)
        first=call()
        browser("--build")
        now=call()
        assert len(people(now)["guild"])==2
        order(call,"guild",True,**job)
        for k in (0,1):
            for i,cost in [(1,2),(3,2)]:
                assert first["voyage"]["ports"][k]["stock"][i]-now["voyage"]["ports"][k]["stock"][i]==cost
        assert first["voyage"]["ledger"]==now["voyage"]["ledger"]
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert now["voyage"]==call()["voyage"]
        call("Auto",instance=call()["voyage"]["id"],value=True)
        call("Speed",value=8)
        wait(call,lambda s:s["tick"]>=1200)
        wait(call,lambda s:s["tick"]>=2450)
        call("Speed",value=0)
        current=call()
        s=people(current)
        print(s["guild"],flush=True)
        for b in s["guild"]:
            assert 0<b["shifts"]==b["wages"]==s["era"]["quest"]["scouting"][b["k"]]<=2
            assert s["citizens"][b["worker"]]["purse"]>=b["wages"]
        browser()
        order(call,"guild",True,port=0,craft=20,open=False,revision=1)
        final=call()
        assert not final["cloud"]["stats"]["calls"]
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert final["voyage"]==call()["voyage"]
        assert json.loads(save.read_bytes())["schema"]==30
        print("PASS two shops, both languages, permits, materials, wages, demand, suspend, resume, old revision and reload")
