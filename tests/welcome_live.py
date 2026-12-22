"""Exercise onboarding in a disposable save, then check recovery."""
import json,os,sys,tempfile,subprocess
from pathlib import Path
from forge_live import root,engine,reject,wait,key

if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def society(s):
    return s["voyage"]["living"]["villages"]["society"]

with tempfile.TemporaryDirectory(prefix="sw-welcome-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    with engine(exe,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=False,
            expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
        first=call()
        assert first["saveFormat"]==json.loads((Path(tmp)/"check.slot1.json").read_bytes())["schema"]
        for script in ("guide_browser","welcome_browser"):
            subprocess.run(["node","--v8-pool-size=1","tests/"+script+".cjs"],cwd=root,check=True,timeout=130)
        assert not (Path(tmp)/"check.slot2.json").exists()
        assert call()["voyage"]==first["voyage"]
        assert not call()["cloud"]["stats"]["calls"]
        print("PASS preview only, slots unchanged")
