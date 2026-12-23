"""A public work already accepted on 0.15.1 must not become a port letter or lose its deposit."""
from pathlib import Path
import hashlib,json,os,sys,tempfile,zipfile
from forge_live import root,engine,key,wait
from upgrade_desktop import BASELINES

if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def society(s):return s["voyage"]["living"]["villages"]["society"]
def advance(call,day):
    call("Speed",value=8)
    wait(call,lambda s:society(s)["era"]["day"]>=day)
    call("Speed",value=0)
    assert society(call())["era"]["day"]==day

with tempfile.TemporaryDirectory(prefix="sw-old-letter-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    version,digest=BASELINES[29]
    old=root/f"dist/Soulwild-{version}.zip"
    previous=Path(tmp)/"previous.exe"
    with zipfile.ZipFile(old) as z:
        blob=z.read(old.stem+"/Engine.exe")
        assert hashlib.sha256(blob).hexdigest()==digest
        previous.write_bytes(blob)
    save=Path(tmp)/"check.slot1.json"
    with engine(previous,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,expeditions=True,
             delegate_letters=True,livelihoods=True,villages=True,society=True)
        advance(call,3)
        current=call()
        serial=society(current)["requests"]["open"]["serial"]
        call("Enterprise",**key(current),order=dict(kind="public_work",tick=current["tick"],serial=serial,route=1))
        before=call()
        assert society(before)["requests"]["open"]["accepted"]
    assert json.loads(save.read_bytes())["schema"]==29
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert before["voyage"]==call()["voyage"]
        advance(call,5)
        assert "mail" not in society(call())
        assert society(call())["requests"]["open"]["accepted"]
        advance(call,7)
        assert "mail" not in society(call())
        assert society(call())["requests"]["expired"]==1
        advance(call,8)
        after=call()
        box=society(after)["mail"]
        assert box["serial"]==1 and box["pending"]["posted"]==8 and not box["recent"]
        assert not after["cloud"]["stats"]["calls"]
    assert json.loads(save.read_bytes())["schema"]==51
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert after["voyage"]==call()["voyage"]
    print("PASS 0.15.1 open project, preserved world, no backdated mail, day 8 arrival and reload")
