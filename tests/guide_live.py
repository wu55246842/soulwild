"""Exercise the guide via headless Edge in a disposable world."""
from forge_live import engine,root
import os,tempfile,subprocess,sys

if not __debug__:raise RuntimeError("Enable assertions")
with tempfile.TemporaryDirectory(prefix="sw-edge-") as folder:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=folder,TMP=folder,SOULWILD_TEST_DIR=folder,LOCALAPPDATA=folder,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    with engine(root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe",folder,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=False,expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
        subprocess.run(["node","tests/guide_browser.cjs"],cwd=root,timeout=60,check=True)
