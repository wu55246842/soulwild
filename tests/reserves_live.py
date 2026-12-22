"""Real 0.17.0 world to city reserves, no changes to the fixture."""
import hashlib,json,os,sys,tempfile,subprocess,zipfile
from pathlib import Path
from forge_live import root,engine,key,wait,reject
from upgrade_desktop import BASELINES
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def people(s):return s["voyage"]["living"]["villages"]["society"]

with tempfile.TemporaryDirectory(prefix="sw-trophy-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    version,digest=BASELINES[31]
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

        before=call()
    raw=save.read_bytes()
    assert json.loads(raw)["schema"]==31
    for lang in ("zh","en"):
        save.write_bytes(raw)
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert before["voyage"]==call()["voyage"]
            def act(kind,invalid=False,**kw):
                s=call()
                args=dict(**key(s),order=dict(kind=kind,tick=s["tick"],**kw))
                if invalid:reject(call,"Enterprise",**args)
                else:call("Enterprise",**args)
            job=dict(port=0,site=0,revision=0,mode=0)
            for mode in [0,1,2]:
                act("govern",mode=mode)
                if mode!=2:act("reserve",True,**job)
            def browser(*args):
                subprocess.run(["node","tests/reserves_browser.cjs",lang,*args],cwd=root,check=True,timeout=65)
            browser("--build")
            for changed in ({},{"site":1},{"site":32},{"port":5},{"revision":1,"mode":3}):
                act("reserve",True,**{**job,**changed})
            now=call()
            assert len(people(now)["stores"])==1
            a,b=[s["voyage"]["ports"][0] for s in (before,now)]
            assert [x-y for x,y in zip(a["stock"],b["stock"])]==[0,2,0,1,0]
            assert [x-y for x,y in zip(b["spent"],a["spent"])]==[0,2,0,1,0]
            call("Auto",instance=now["voyage"]["id"],value=True)
            call("Speed",value=8)
            wait(call,lambda s:s["tick"]>=1440)
            call("Speed",value=0)
            browser()
            act("reserve",True,port=0,site=0,revision=1,mode=3)
            final=call()
            store=people(final)["stores"][0]
            assert 0<store["made"]<=4 and store["revision"]==5 and store["mode"]==0
            assert not final["cloud"]["stats"]["calls"]
        assert json.loads(save.read_bytes())["schema"]==42
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert final["voyage"]==call()["voyage"]
        print("PASS",lang,"migration, permissions, costs, production, restart",store,flush=True)
