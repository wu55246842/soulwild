"""Exercise a simulated shipping crisis in a disposable save, then check recovery."""
import json,os,sys,tempfile,subprocess
from pathlib import Path
from forge_live import root,engine,reject,wait,key

if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def society(s):
    return s["voyage"]["living"]["villages"]["society"]

with tempfile.TemporaryDirectory(prefix="sw-mutual-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    with engine(exe,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=False,
            expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
    save=Path(tmp)/"check.slot1.json"
    data=json.loads(save.read_bytes())
    firms=society(data)
    for i in range(2):
        firms["companies"][i]["funds"]=2
        firms["mutual"]["accounts"][i].update(dues=68,borrowed=12,returned=2,defaults=1,written_off=10,suspended=3)
        firms["mutual"]["reserve"]+=58
    for lang in ("zh","en"):
        save.write_bytes(json.dumps(data).encode())
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            first=call()
            order=dict(kind="restructure",tick=first["tick"],firm=0)
            for firm in (2,3):
                reject(call,"Enterprise",**key(first),order={**order,"firm":firm})
            subprocess.run(["node","tests/solvency_browser.cjs",lang],cwd=root,check=True,timeout=35)
            result=call()
            assert result["voyage"]["ledger"]["gold"]==first["voyage"]["ledger"]["gold"]-12
            assert society(result)["companies"][0]["funds"]==14
            assert society(result)["mutual"]["support"]==12
            reject(call,"Enterprise",**key(result),order=order)
            assert call()["voyage"]==result["voyage"]
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==result["voyage"]
            call("Auto",instance=call()["voyage"]["id"],value=True)
            call("Speed",value=8)
            wait(call,lambda s:society(s)["era"]["day"]>=3)
            call("Speed",value=0)
            now=call()
            m=society(now)["mutual"]
            assert m["accounts"][1]["restarts"]==1
            assert m["accounts"][1]["borrowed"]==24
            assert m["reserve"]==sum(a["dues"]+a["returned"]-a["borrowed"] for a in m["accounts"])
            assert not now["cloud"]["stats"]["calls"]
            print("PASS",lang,"reorganization, reload, automatic loans and fund reconciliation",m["reserve"])
