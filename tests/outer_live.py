"""Real embedded engine and isolated profiles. Never enables cloud requests."""
from pathlib import Path
import json,os,subprocess,tempfile,sys
from forge_live import engine,root,reject,wait

if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def begin(call,slot=1):
    call("Begin",slot=slot,seed=741,difficulty=1,roles=[0,1,2],auto=False,
        expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
def chart(call):return call()["voyage"]["frontier"]
def args(call,kind,**kwargs):
    s=call()
    return dict(instance=s["voyage"]["id"],generation=s["generation"],
        revision=s["voyage"]["frontier"]["revision"],order=dict(kind=kind,**kwargs))
def issue(call,kind,**kw):
    data=args(call,kind,**kw)
    call("Outer",**data)
    reject(call,"Outer",**data)
    assert chart(call)["revision"]==data["revision"]+1

def verify_journeys(exe,folder,env,save):
    with engine(exe,folder,env) as call:
        begin(call)
        assert not call()["outer"]["islands"][1]["unlocked"]
        reject(call,"Outer",**args(call,"sail",island=2))
        issue(call,"sail",island=0)
        sailing=chart(call)
        assert sailing["trip"]["phase"]=="outbound"
    with engine(exe,folder,env) as call:
        call("Load",slot=1,backup=0)
        assert chart(call)==sailing
        call("Auto",instance=call()["voyage"]["id"],value=True)
        call("Speed",value=1)
        wait(call,lambda s:s["voyage"]["frontier"]["trip"]["phase"]=="ashore")
        call("Speed",value=0)
        reject(call,"Outer",**args(call,"walk",cell=0))
        issue(call,"walk",cell=28)
        issue(call,"investigate",choice=0)
        reject(call,"Outer",**args(call,"investigate",choice=1))
        issue(call,"walk",cell=34)
        issue(call,"investigate",choice=0)
        issue(call,"walk",cell=13)
        issue(call,"investigate",choice=0)
        ashore=chart(call)
        assert ashore["trip"]["hold"]==3 and ashore["rare"][0]==0
    with engine(exe,folder,env) as call:
        call("Load",slot=1,backup=0)
        assert chart(call)==ashore
        issue(call,"return")
        returning=chart(call)
    with engine(exe,folder,env) as call:
        call("Load",slot=1,backup=0)
        assert chart(call)==returning
        call("Speed",value=1)
        wait(call,lambda s:not s["voyage"]["frontier"]["trip"])
        call("Speed",value=0)
        reject(call,"Outer",**args(call,"return"))
        assert chart(call)["rare"]==[3,0,0,0,0,0,0]
        assert call()["outer"]["islands"][1]["unlocked"]
        issue(call,"forge",item=0,traveler=0)
        issue(call,"salvage",traveler=0)
        assert chart(call)["rare"]==[3,0,0,0,0,0,0]
        issue(call,"forge",item=0,traveler=2)
        assert chart(call)["gear"]==[None,None,0]
        assert not call()["cloud"]["active"]
        print("PASS sailing, map, ashore, return, reload, stale orders, forge")
        call("Speed",value=8)
        wait(call,lambda s:s["voyage"]["event"]==25)
        call("Speed",value=0)
        instance=call()["voyage"]["id"]
        call("Auto",instance=instance,value=False)
        issue(call,"sail",island=1)
        reject(call,"Inherit",instance=instance)
        call("Speed",value=3)
        wait(call,lambda s:s["voyage"]["frontier"]["trip"]["phase"]=="ashore")
        call("Speed",value=0)
        issue(call,"walk",cell=28)
        issue(call,"investigate",choice=0)
        issue(call,"return")
        call("Speed",value=3)
        wait(call,lambda s:not s["voyage"]["frontier"]["trip"])
        call("Speed",value=0)
        previous=chart(call)
        assert previous["rare"]==[0,1,0,0,0,0,0] and previous["known"]==[7,1,0,0,0,0,0]
        call("Inherit",instance=instance)
        now=chart(call)
        assert not now["trip"] and not any(now["ready"]) and not now["last"]
        for field in ["gear","rare","gathered","visits","known","made"]:
            assert previous[field]==now[field],field
    with engine(exe,folder,env) as call:
        call("Load",slot=1,backup=0)
        assert chart(call)==now and call()["tick"]==0
        print("PASS blocked succession at sea, cargo, gear and chart transferred into a new season")
        subprocess.run(["node","tests/outer_art.cjs"],cwd=root,env=env,check=True,timeout=35)
    assert json.loads(save.read_bytes())["schema"]==48

def missing_ore(exe,folder,env,save):
    with engine(exe,folder,env) as call:
        begin(call)
    scenario=json.loads(save.read_bytes())
    scenario["voyage"]["ledger"]["ore"]=0
    for lang in ("zh","en"):
        save.write_bytes(json.dumps(scenario).encode())
        with engine(exe,folder,env) as call:
            call("Load",slot=1,backup=0)
            subprocess.run(["node","tests/outer_browser.cjs",lang,"supply"],cwd=root,check=True,timeout=40)
            bought=call()["voyage"]
        with engine(exe,folder,env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==bought and bought["ledger"]["ore"]==1

def browser_journeys(exe,folder,env):
    for lang,slot in [("zh",2),("en",3)]:
        with engine(exe,folder,env) as call:
            begin(call,slot)
            call("Auto",instance=call()["voyage"]["id"],value=True)
            call("Speed",value=0)
            subprocess.run(["node","tests/outer_browser.cjs",lang],cwd=root,check=True,timeout=220)
            assert chart(call)["gear"]==[6,4,5]
            assert chart(call)["known"]==[7]*7
            assert chart(call)["projects"]==[1]*4
            assert not call()["cloud"]["active"]

with tempfile.TemporaryDirectory(prefix="sw-outer-") as folder:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=folder,TMP=folder,SOULWILD_TEST_DIR=folder,LOCALAPPDATA=folder,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    save=Path(folder)/"check.slot1.json"
    if "--resupply" in sys.argv:
        missing_ore(exe,folder,env,save)
    elif "--only-browser" not in sys.argv:
        verify_journeys(exe,folder,env,save)
    if "--browser" in sys.argv or "--only-browser" in sys.argv:
        browser_journeys(exe,folder,env)
