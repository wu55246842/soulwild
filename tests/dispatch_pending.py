"""Keep a 0.16.0 paid reply when port priorities change. Operate on a disposable profile."""
from pathlib import Path
import hashlib,os,sys,tempfile,zipfile
from forge_live import root,engine,key,wait,reject
from upgrade_desktop import BASELINES

if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def mail(s):return s["voyage"]["living"]["villages"]["society"]["mail"]

with tempfile.TemporaryDirectory(prefix="sw-paid-project-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    version,digest=BASELINES[30]
    old=root/f"dist/Soulwild-{version}.zip"
    previous=Path(tmp)/"previous.exe"
    with zipfile.ZipFile(old) as z:
        blob=z.read(old.stem+"/Engine.exe")
        assert hashlib.sha256(blob).hexdigest()==digest
        previous.write_bytes(blob)
    with engine(previous,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,expeditions=True,
             delegate_letters=True,livelihoods=True,villages=True,society=True)
        call("Speed",value=8)
        wait(call,lambda s:s["tick"]>=720)
        call("Speed",value=0)
        s=call()
        assert mail(s)["pending"]["n"]==5
        order=dict(kind="reply",tick=s["tick"],serial=1,choice=0)
        call("Enterprise",**key(s),order=order)
        before=call()
        assert before["voyage"]["ledger"]["gold"]==s["voyage"]["ledger"]["gold"]-3
        paid=mail(before)["pending"]
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert before["voyage"]==call()["voyage"]
        reject(call,"Enterprise",**key(call()),order=order)
        assert before["voyage"]==call()["voyage"]
        call("Speed",value=8)
        wait(call,lambda s:s["tick"]>=1440)
        call("Speed",value=0)
        after=call()
        box=mail(after)
        assert box["paid"]==1 and box["serial"]==1 and not box["pending"]
        assert box["recent"][0]["letter"]==paid and box["recent"][0]["day"]==4
        assert not after["cloud"]["stats"]["calls"]
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert after["voyage"]==call()["voyage"]
    print("PASS paid 0.16.0 project kept original theme, no second charge, day 4 settlement and restart")
