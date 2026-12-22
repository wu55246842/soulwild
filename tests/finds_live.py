"""Revisit a real landing from 0.24.1, use both paths in branches of the same save."""
import hashlib,json,os,sys,subprocess,tempfile,zipfile
from pathlib import Path
from forge_live import engine,key,root,reject,wait
from upgrade_desktop import BASELINES
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def chart(s):return s["voyage"]["frontier"]
def order(s,kind,**kw):
    return dict(**key(s),revision=chart(s)["revision"],order=dict(kind=kind,**kw))
def issue(call,kind,**kw):
    call("Outer",**order(call(),kind,**kw))
def advance(call,done):
    call("Speed",value=8)
    wait(call,done)
    call("Speed",value=0)
def ui(lang,phase):
    subprocess.run(["node","tests/finds_browser.cjs",lang,phase],cwd=root,timeout=40,check=True)
with tempfile.TemporaryDirectory(prefix="sw-finds-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    save=Path(tmp)/"check.slot1.json"
    version,digest=BASELINES[38]
    old=root/f"dist/Soulwild-{version}.zip"
    prev=Path(tmp)/"previous.exe"
    with zipfile.ZipFile(old) as z:
        blob=z.read(old.stem+"/Engine.exe")
        assert hashlib.sha256(blob).hexdigest()==digest
        prev.write_bytes(blob)
    with engine(prev,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,expeditions=True,
             delegate_letters=True,livelihoods=True,villages=True,society=True)
        call("Speed",value=0)
        issue(call,"sail",island=0)
        advance(call,lambda s:chart(s)["trip"]["phase"]=="ashore")
        issue(call,"walk",cell=34)
        issue(call,"investigate",choice=0)
        issue(call,"return")
        advance(call,lambda s:not chart(s)["trip"])
        first=chart(call())
        assert first["known"][0]==2
    assert json.loads(save.read_bytes())["schema"]==38
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert chart(call())==first
        advance(call,lambda s:s["tick"]>=first["ready"][0])
        issue(call,"sail",island=0)
        advance(call,lambda s:chart(s)["trip"]["phase"]=="ashore")
        energy=chart(call())["trip"]["energy"]
        ui("en","load")
        loaded=chart(call())
        t=loaded["trip"]
        assert t["find"]==1 and t["energy"]==energy+1-len(t["trail"])-3
        reject(call,"Outer",**order(call(),"recover",item=1,tick=call()["tick"]))
        reject(call,"Outer",**order(call(),"distribute",item=1,gift=False,tick=call()["tick"]))
        issue(call,"return")
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert chart(call())["trip"]["find"]==1
        advance(call,lambda s:not chart(s)["trip"])
        assert chart(call())["finds"]["landed"][1]==1
    raw=save.read_bytes()
    assert json.loads(raw)["schema"]==48
    for lang in ("zh","en"):
        save.write_bytes(raw)
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            gift=lang=="en"
            s=call()
            old=s["voyage"]
            args=order(s,"distribute",item=1,gift=gift,tick=s["tick"])
            reject(call,"Outer",**order(s,"distribute",item=1,gift=gift,tick=s["tick"]-1))
            ui(lang,"dock")
            reject(call,"Outer",**args)
            reject(call,"Outer",**order(call(),"distribute",item=1,gift=not gift,tick=s["tick"]))
            new=call()["voyage"]
            assert new["ledger"]["ore"]==old["ledger"]["ore"]+int(not gift)
            p,b=new["ports"][0],old["ports"][0]
            assert p["stock"][3]==b["stock"][3]+3*gift and p["trust"]==min(100,b["trust"]+3*gift)
            assert not call()["cloud"]["stats"]["calls"]
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert chart(call())["finds"]["gifts" if gift else "crew"][1]==1
    print("PASS 38 to 39, unedited return, stale tick, no double credit, crew and port")
