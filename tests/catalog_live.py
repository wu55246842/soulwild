"""Read-only field guide on isolated real worlds with and without society."""
import os,subprocess,sys,tempfile
from forge_live import engine,root
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
with tempfile.TemporaryDirectory(prefix="sw-catalog-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    with engine(exe,tmp,env) as call:
        for slot,full in ((1,True),(2,False)):
            call("Begin",slot=slot,seed=741,difficulty=1,roles=[0,1,2],auto=False,
                 expeditions=True,delegate_letters=True,livelihoods=full,villages=full,society=full)
            call("Speed",value=0)
            for lang in ("zh","en") if full else ("en",):
                before=call()
                subprocess.run(["node","tests/catalog_browser.cjs",lang,"full" if full else "light"],cwd=root,check=True,timeout=65)
                now=call()
                assert before["voyage"]==now["voyage"] and before["tick"]==now["tick"]
            print("PASS read-only field guide",slot,flush=True)
