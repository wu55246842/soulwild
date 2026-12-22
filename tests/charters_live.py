"""Exercise diplomacy in a disposable save, then check recovery."""
import json,os,sys,tempfile,subprocess
from pathlib import Path
from forge_live import root,engine,reject,wait,key

if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def society(s):
    return s["voyage"]["living"]["villages"]["society"]

with tempfile.TemporaryDirectory(prefix="sw-pacts-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    with engine(exe,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=False,
            expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
    save=Path(tmp)/"check.slot1.json"
    data=json.loads(save.read_bytes())
    era=society(data)["era"]
    era["control"][:3]=[0,1,2]
    for i,r in enumerate(era["charters"]["realms"]):
        r.update(seat=i,founded=0,peak=1)
    era["relations"][1].update(zone=2,war=3,wars=1,standing=-5)
    for lang in ("zh","en"):
        save.write_bytes(json.dumps(data).encode())
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            first=call()
            subprocess.run(["node","tests/charters_browser.cjs",lang],cwd=root,check=True,timeout=35)
            now=call()
            e=society(now)["era"]
            assert e["charters"]["pacts"][0]["until"]==12
            assert e["charters"]["pacts"][1]["mobilized"] is None
            assert e["relations"][1]["truce"]==8
            assert now["voyage"]["ledger"]["ore"]==first["voyage"]["ledger"]["ore"]-1
            assert now["voyage"]["ledger"]["gold"]==first["voyage"]["ledger"]["gold"]-10
            for action in (dict(kind="compact",pair=0),dict(kind="muster",pair=1,party=2),dict(kind="summit",pair=1)):
                reject(call,"Enterprise",**key(now),order={**action,"tick":now["tick"]})
            assert now["voyage"]==call()["voyage"]
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==now["voyage"]
            assert not call()["cloud"]["stats"]["calls"]
            print("PASS",lang,"persisted pact, peace, duplicate orders and deductions")
