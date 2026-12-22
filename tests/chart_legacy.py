"""Exercise all three phases of a skiff trip across the three-to-seven-island migration."""
import hashlib,json,sys,tempfile,zipfile,os
from pathlib import Path
from forge_live import engine,root,wait,reject,key

if not __debug__:raise RuntimeError("Enable assertions")
old=root/"dist/Soulwild-0.13.2-playtest.zip"
current=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"

def trip(s):return s["voyage"]["frontier"]["trip"]
def act(call,kind,**kw):
    s=call()
    cmd=dict(**key(s),revision=s["voyage"]["frontier"]["revision"],order=dict(kind=kind,**kw))
    call("Outer",**cmd)
    reject(call,"Outer",**cmd)
def pause_at(call,phase):
    call("Speed",value=1)
    wait(call,lambda s:(trip(s) or {}).get("phase")==phase)
    call("Speed",value=0)

with tempfile.TemporaryDirectory(prefix="sw-routes-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    previous=Path(tmp)/"previous.exe"
    with zipfile.ZipFile(old) as z:
        b=z.read(old.stem+"/Engine.exe")
        assert hashlib.sha256(b).hexdigest()=="30bb332079a0dee9795c28602044f0fd40ce97d635f584467381685fde48bde2"
        previous.write_bytes(b)
    save=Path(tmp)/"check.slot1.json"
    phases={}
    with engine(previous,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=False,
             expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
        call("Auto",instance=call()["voyage"]["id"],value=True)
        call("Speed",value=0)
        act(call,"sail",island=0)
        phases["outbound"]=save.read_bytes()
        pause_at(call,"ashore")
        act(call,"walk",cell=28)
        act(call,"investigate",choice=0)
        phases["ashore"]=save.read_bytes()
        act(call,"return")
        phases["returning"]=save.read_bytes()
    for phase,blob in phases.items():
        save.write_bytes(blob)
        raw=json.loads(blob)
        assert raw["schema"]==26 and trip(raw)["phase"]==phase
        expected=raw["voyage"]["frontier"]
        for col in ("gathered","made","visits","rare","known","ready"):
            assert len(expected[col])==3
            expected[col].extend([0]*4)
        expected["projects"]=[0]*4
        with engine(current,tmp,env) as call:
            call("Load",slot=1,backup=0)
            migrated=call()
            assert migrated["voyage"]==raw["voyage"]
            assert len(migrated["outer"]["islands"])==7
            if phase=="outbound":
                pause_at(call,"ashore")
                act(call,"walk",cell=28)
                act(call,"investigate",choice=0)
            if phase!="returning":act(call,"return")
            pause_at(call,None)
            result=call()["voyage"]
            assert result["frontier"]["rare"]==[1]+[0]*6
            assert result["frontier"]["visits"]==[1]+[0]*6
            assert not call()["cloud"]["stats"]["calls"]
        assert json.loads(save.read_bytes())["schema"]==28
        with engine(current,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==result
        print("PASS 0.13.2 to seven isles",phase,"one cargo and restart",flush=True)
