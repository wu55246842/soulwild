"""Verify map bindings across Edge restarts using temporary user profiles."""
import os,subprocess,sys,tempfile
from pathlib import Path
from forge_live import engine,root,origin
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
with tempfile.TemporaryDirectory(prefix="sw-keys-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    with engine(exe,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=False,
            expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
        before=call()
        for lang in ("zh","en"):
            subprocess.run(["node","--v8-pool-size=1","tests/controls_browser.cjs",lang,origin,str(Path(tmp)/lang)],cwd=root,check=True,timeout=75)
            after=call()
            assert before["voyage"]==after["voyage"] and before["tick"]==after["tick"] and not after["cloud"]["stats"]["calls"]
