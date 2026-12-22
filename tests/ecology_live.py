"""Offline ecology controls against an isolated campaign. No user save directories."""
import json,os,sys,tempfile,subprocess
from pathlib import Path
from forge_live import root,engine,reject,wait,key

if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
with tempfile.TemporaryDirectory(prefix="sw-ecology-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    with engine(exe,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=False,
            expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
        first=call()
        order=dict(kind="protect",tick=first["tick"],port=0)
        reject(call,"Enterprise",**key(first),order={**order,"port":5})
        subprocess.run(["node","tests/ecology_browser.cjs"],cwd=root,check=True,timeout=60)
        protected=call()
        assert protected["voyage"]["ledger"]["gold"]==first["voyage"]["ledger"]["gold"]-6
        reject(call,"Enterprise",**key(protected),order=order)
        assert protected["voyage"]["living"]["habitats"][0]["protected_until"]==720
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert call()["voyage"]==protected["voyage"]
        call("Auto",instance=call()["voyage"]["id"],value=True)
        call("Speed",value=8)
        wait(call,lambda s:s["tick"]>=1600)
        call("Speed",value=0)
        settled=call()
        areas=settled["voyage"]["living"]["habitats"]
        assert all(h["protected_until"]<settled["tick"] for h in areas)
        assert sum(sum(h["takes"]) for h in areas)>0
        reject(call,"Enterprise",**key(settled),order=order)
        call("Enterprise",**key(settled),order={**order,"tick":settled["tick"]})
        assert call()["voyage"]["living"]["habitats"][0]["refuges"]==2
        assert not call()["cloud"]["stats"]["calls"]
        print("PASS two refuges, reload, expiry, stale order, renewal and wild harvests",sum(sum(h["takes"]) for h in areas))
