"""Real 0.19.0 epilogue to the island assembly, no changes to the fixture."""
import hashlib,json,os,sys,tempfile,subprocess,zipfile
from pathlib import Path
from forge_live import root,engine,key,wait,reject
from upgrade_desktop import BASELINES
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def people(s):return s["voyage"]["living"]["villages"]["society"]

with tempfile.TemporaryDirectory(prefix="sw-forum-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    version,digest=BASELINES[33]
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
        call("Auto",instance=s["voyage"]["id"],value=True)
        call("Speed",value=8)
        before=wait(call,lambda s:s["voyage"]["event"]==25 and not s["speed"])
    raw=save.read_bytes()
    assert json.loads(raw)["schema"]==33
    def forum(s):return people(s)["forum"]
    def browser(*args):subprocess.run(["node","tests/forum_browser.cjs",*args],cwd=root,check=True,timeout=55)
    for a,lang in enumerate(["zh","en"]):
        save.write_bytes(raw)
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert before["voyage"]==call()["voyage"] and "forum" not in people(before)
            call("Speed",value=8)
            wait(call,lambda s:"forum" in people(s))
            call("Speed",value=0)
            first=call()
            m=forum(first)["open"]
            assert m["id"]==1 and not m["vote"]
            plan=first["villageInfo"]["proposal"]["plans"][m["n"]][a]
            def act(**order):
                state=call()
                return dict(**key(state),order=dict(tick=state["tick"],**order))
            for mode in [0,1,2]:
                call("Enterprise",**act(kind="govern",mode=mode))
                if mode!=2:reject(call,"Enterprise",**act(kind="vote",serial=1,choice=a))
            for serial,choice in [(0,a),(1,2),(2,a)]:reject(call,"Enterprise",**act(kind="vote",serial=serial,choice=choice))
            browser(lang,"open")
            paid=call()
            assert forum(paid)["open"]["vote"]==[a,m["day"]]
            assert first["voyage"]["ledger"]["gold"]-paid["voyage"]["ledger"]["gold"]==plan[0]
            assert paid["voyage"]["ports"][m["k"]]["cash"]-first["voyage"]["ports"][m["k"]]["cash"]==plan[0]
            reject(call,"Enterprise",**act(kind="vote",serial=1,choice=1-a))
            call("Speed",value=8)
            wait(call,lambda s:forum(s)["open"]["gains"])
            call("Speed",value=0)
            mid=call()
            assert len(forum(mid)["open"]["gains"])==1
        assert json.loads(save.read_bytes())["schema"]==45
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert mid["voyage"]==call()["voyage"]
            call("Speed",value=8)
            wait(call,lambda s:forum(s)["log"])
            call("Speed",value=0)
            result=call()
            r=forum(result)["log"][0]
            assert r["id"]==1 and r["n"]==m["n"] and len(r["gains"])==3
            assert r["gains"][0]==forum(mid)["open"]["gains"][0] and forum(result)["spent"]==plan[0]
            assert not result["cloud"]["stats"]["calls"]
            reject(call,"Enterprise",**act(kind="vote",serial=1,choice=a))
            browser(lang,"history")
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert result["voyage"]==call()["voyage"]
            print("PASS",lang,"0.19.0 migration, permissions, vote, costs, day one reboot, settlement",r,flush=True)
