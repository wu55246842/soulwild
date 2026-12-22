"""Exercise world management in a disposable save, then check recovery."""
import json,os,sys,tempfile,subprocess
from pathlib import Path
from forge_live import root,engine,reject,wait,key

if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def society(s):
    return s["voyage"]["living"]["villages"]["society"]

with tempfile.TemporaryDirectory(prefix="sw-authority-") as tmp:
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
            subprocess.run(["node","tests/municipal_browser.cjs",lang],cwd=root,check=True,timeout=35)
            now=call()
            v=now["voyage"]
            assert v["living"]["villages"]["mode"]==0 and v["living"]["villages"]["expansion"]
            assert v["ledger"]==first["voyage"]["ledger"]
            assert society(now)==society(first)
            for action in (dict(kind="expand",active=False),dict(kind="govern",mode=3),dict(kind="strategy",stance=1),dict(kind="protect",port=1)):
                reject(call,"Enterprise",**key(now),order={**action,"tick":now["tick"]})
            assert now["voyage"]==call()["voyage"]
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==now["voyage"]
            call("Enterprise",**key(call()),order=dict(kind="govern",mode=2,tick=now["tick"]))
            assert not call()["cloud"]["stats"]["calls"]
            print("PASS",lang,"no world reset, engine permissions and reload")
