"""Survey and return on a real 0.21.1 save, then establish a trading post."""
import os,sys,subprocess,zipfile,tempfile,hashlib,json
from pathlib import Path
from forge_live import root,engine,wait,reject,key
from upgrade_desktop import BASELINES
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def chart(s):return s["voyage"]["frontier"]
def args(s,kind,**kw):return dict(**key(s),revision=chart(s)["revision"],order=dict(kind=kind,**kw))
def issue(call,kind,**kw):
    x=args(call(),kind,**kw)
    call("Outer",**x)
    reject(call,"Outer",**x)
def govern(call,mode):
    s=call()
    call("Enterprise",**key(s),order=dict(kind="govern",tick=s["tick"],mode=mode))
with tempfile.TemporaryDirectory(prefix="sw-post-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    version,digest=BASELINES[35]
    old=root/f"dist/Soulwild-{version}.zip"
    previous=Path(tmp)/"previous.exe"
    save=Path(tmp)/"check.slot1.json"
    with zipfile.ZipFile(old) as z:
        blob=z.read(old.stem+"/Engine.exe")
        assert hashlib.sha256(blob).hexdigest()==digest
        previous.write_bytes(blob)
    with engine(previous,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,
             expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
        call("Speed",value=0)
        issue(call,"sail",island=0)
        call("Speed",value=1)
        wait(call,lambda s:chart(s)["trip"]["phase"]=="ashore")
        call("Speed",value=0)
        for cell in (28,13,34):
            issue(call,"walk",cell=cell)
            issue(call,"investigate",choice=0)
        issue(call,"return")
        call("Speed",value=1)
        wait(call,lambda s:not chart(s)["trip"])
        call("Speed",value=0)
        before=call()
        assert chart(before)["known"][0]==7
    raw=save.read_bytes()
    assert json.loads(raw)["schema"]==35
    for lang in ("zh","en"):
        save.write_bytes(raw)
        def ui(stage):
            subprocess.run(["node","tests/outposts_browser.cjs",lang,stage],cwd=root,check=True,timeout=40)
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            first=call()
            assert first["voyage"]==before["voyage"]
            t=first["tick"]
            for mode in (0,1):
                govern(call,mode)
                reject(call,"Outer",**args(call(),"found",island=0,tick=t))
            govern(call,2)
            reject(call,"Outer",**args(call(),"found",island=1,tick=t))
            reject(call,"Outer",**args(call(),"found",island=0,tick=t+1))
            start=args(call(),"found",island=0,tick=t)
            ui("start")
            reject(call,"Outer",**start)
            reject(call,"Outer",**args(call(),"found",island=0,tick=t))
            now=call()
            assert {k:before["voyage"]["ledger"][k]-v for k,v in now["voyage"]["ledger"].items()}==dict(food=4,wood=2,gold=4,ore=0,herb=0)
            assert chart(now)["rare"]==chart(before)["rare"] and chart(now)["posts"][0]["mode"]==3
            assert chart(now)["revision"]==start["revision"]+2
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==now["voyage"]
            call("Speed",value=8)
            wait(call,lambda s:s["tick"]>=1080 or not s["speed"])
            call("Speed",value=0)
            s=call()
            b=chart(s)["posts"][0]
            assert b["days"]>=3 and b["sold"]==0 and b["status"]==2,b
            ui("hold")
            for _ in range(6):
                cur=call()["tick"]
                call("Speed",value=8)
                wait(call,lambda s:chart(s)["posts"][0]["sold"]>0 or s["tick"]>=cur+1080 or not s["speed"])
                call("Speed",value=0)
                if chart(call())["posts"][0]["sold"]:break
            after=call()
            b=chart(after)["posts"][0]
            assert b["mode"]==2 and b["sold"]>0 and b["crates"]+b["sold"]==b["packed"],b
            assert b["food"]+b["meals"]==4+b["harvest"] and b["raw"]+3*b["packed"]==b["mined"]
            assert not after["cloud"]["stats"]["calls"]
            ui("sent")
        assert json.loads(save.read_bytes())["schema"]==38
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert chart(call())==chart(after)
            if lang=="zh":
                for _ in range(6):
                    s=call()
                    if s["voyage"]["event"]==25:break
                    call("Speed",value=8)
                    wait(call,lambda x:x["tick"]>=s["tick"]+1080 or x["voyage"]["event"]==25 or not x["speed"])
                call("Speed",value=0)
                s=call()
                assert s["voyage"]["event"]==25
                instance=s["voyage"]["id"]
                call("Auto",instance=instance,value=False)
                call("Inherit",instance=instance)
                assert call()["tick"]==0 and chart(call())["posts"]==chart(s)["posts"]
                print("PASS next season",flush=True)
            print("PASS",lang,"0.21.1 return, permits, purchase, closure, trade and restart",b,flush=True)
