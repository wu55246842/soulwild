"""Exercise live map and settlement art in a disposable save, then check recovery."""
import json,os,sys,tempfile,subprocess
from pathlib import Path
from forge_live import root,engine,reject,wait,key

if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def society(s):
    return s["voyage"]["living"]["villages"]["society"]

with tempfile.TemporaryDirectory(prefix="sw-art-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    with engine(exe,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=False,
            expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
        first=call()
        for script in ("era_art","outer_art","harbor_art"):
            subprocess.run(["node","tests/"+script+".cjs"],cwd=root,check=True,timeout=40)
        for lang in ("zh","en"):
            subprocess.run(["node","tests/harbor_browser.cjs",lang],cwd=root,check=True,timeout=45)
        assert call()["voyage"]==first["voyage"]
        assert not call()["cloud"]["stats"]["calls"]
        print("PASS artwork fixtures left engine state unchanged")
