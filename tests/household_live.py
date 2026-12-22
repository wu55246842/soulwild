"""Exercise family records in a disposable save, then check recovery."""
import json,os,sys,tempfile,subprocess
from pathlib import Path
from forge_live import root,engine,reject,wait,key

if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def society(s):
    return s["voyage"]["living"]["villages"]["society"]

with tempfile.TemporaryDirectory(prefix="sw-family-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    with engine(exe,tmp,env) as call:
        call("Begin",slot=1,seed=19,difficulty=1,roles=[0,1,2],auto=True,
            expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
        call("Speed",value=8)
        for n in range(1,16):
            check=wait(call,lambda s: s["tick"]>=n*900 or not s["speed"])
            if society(check)["births"]:break
            if not check["speed"]:
                call("Speed",value=8)
                wait(call,lambda s:s["tick"]>=n*900)
        call("Speed",value=0)
        assert society(call())["births"]
    save=Path(tmp)/"check.slot1.json"
    data=json.loads(save.read_bytes())
    for lang in ("zh","en"):
        save.write_bytes(json.dumps(data).encode())
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            first=call()
            subprocess.run(["node","tests/household_browser.cjs",lang],cwd=root,check=True,timeout=35)
            now=call()
            people=society(now)["citizens"]
            child=next(i for i,p in enumerate(people) if p["book"]["course"]!=None)
            parent=next(i for i,p in enumerate(people) if p["book"]["nominated"]!=None)
            assert parent in people[child]["parents"]
            assert people[parent]["book"]["nominated"]==people[parent]["partner"]
            reject(call,"Enterprise",**key(now),order=dict(kind="school",student=child,trade=1,tick=now["tick"]))
            reject(call,"Enterprise",**key(now),order=dict(kind="will",person=parent,heir=parent,tick=now["tick"]))
            assert now["voyage"]==call()["voyage"]
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==now["voyage"]
            assert not call()["cloud"]["stats"]["calls"]
            print("PASS",lang,"enrollment, spouse designation, duplicates and reload",child,parent)
