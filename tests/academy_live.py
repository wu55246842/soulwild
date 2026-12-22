"""Exercise raid planning in a disposable save, then check recovery."""
import json,os,sys,tempfile,subprocess
from pathlib import Path
from forge_live import root,engine,reject,wait,key

if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def society(s):
    return s["voyage"]["living"]["villages"]["society"]

with tempfile.TemporaryDirectory(prefix="sw-raid-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    with engine(exe,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=False,
            expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
    save=Path(tmp)/"check.slot1.json"
    data=json.loads(save.read_bytes())
    for lang in ("zh","en"):
        save.write_bytes(json.dumps(data).encode())
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            first=call()
            subprocess.run(["node","tests/academy_browser.cjs",lang],cwd=root,check=True,timeout=35)
            now=call()
            kit=society(now)["era"]["quest"]["academy"]["kits"][0]
            assert kit=={"role":3,"grade":1}
            for grade in (0,1,3,255):
                reject(call,"Enterprise",**key(now),order=dict(kind="temper",hero=0,grade=grade,tick=first["tick"]))
            assert now["voyage"]==call()["voyage"]
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==now["voyage"]
            call("Enterprise",**key(call()),order=dict(kind="raid_plan",active=True,tick=first["tick"]))
            assert not society(call())["era"]["quest"]["academy"]["rest"]
            assert not call()["cloud"]["stats"]["calls"]
            print("PASS",lang,"specialty, quality, restrictions, persistence and resumption")
