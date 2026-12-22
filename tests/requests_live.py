"""Exercise public work in a disposable save, then check recovery."""
import json,os,sys,tempfile,subprocess
from pathlib import Path
from forge_live import root,engine,reject,wait,key

if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def society(s):
    return s["voyage"]["living"]["villages"]["society"]

with tempfile.TemporaryDirectory(prefix="sw-board-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    with engine(exe,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,
            expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
        call("Speed",value=8)
        wait(call,lambda s:society(s)["requests"]["open"] is not None)
        call("Speed",value=0)
    save=Path(tmp)/"check.slot1.json"
    data=json.loads(save.read_bytes())
    a=society(data)["requests"]["open"]
    k=a["port"]
    a["kind"]=0
    data["voyage"]["ledger"]["food"]=5
    data["voyage"]["ports"][k]["cash"]=28
    for lang in ("zh","en"):
        save.write_bytes(json.dumps(data).encode())
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            first=call()
            subprocess.run(["node","tests/requests_browser.cjs",lang],cwd=root,check=True,timeout=35)
            now=call()
            r=society(now)["requests"]
            assert not r["open"] and r["deliveries"][0]==1
            assert now["voyage"]["ports"][k]["cash"]==31
            assert now["voyage"]["ports"][k]["stock"][0]==first["voyage"]["ports"][k]["stock"][0]+4
            assert "SUPPLY_ORDER" in now["achievements"]
            assert not now["cloud"]["stats"]["calls"]
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==now["voyage"]
            for route in range(3):
                reject(call,"Enterprise",**key(call()),order=dict(kind="public_work",serial=a["serial"],route=route,tick=first["tick"]))
            assert call()["voyage"]==now["voyage"]
            print("PASS",lang,"request payment and recovery")
