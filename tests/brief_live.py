"""Load two real voyages via the slots menu. Verify a paused read and explicit resume."""
import os,subprocess,sys,tempfile
from pathlib import Path
from forge_live import engine,root,origin
from crossing_live import await_state,decide
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
with tempfile.TemporaryDirectory(prefix="sw-brief-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    with engine(exe,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,expeditions=True,delegate_letters=True)
        call("Speed",value=8)
        s=await_state(call,lambda v:v["event"]==6)
        call("Auto",instance=s["voyage"]["id"],value=False)
        await_state(call,lambda v:v["event"]==6 and v["waiting"])
        decide(call,1)
        await_state(call,lambda v:v["event"]==7 and v["waiting"])
        decide(call,0)
        storm=await_state(call,lambda v:v["event"]==8 and v["waiting"])
        assert storm["voyage"]["fleet"]["on_time"]==[True,False]
        call("Begin",slot=2,seed=211,difficulty=1,roles=[2,1,0],auto=True,expeditions=True,
             delegate_letters=True,livelihoods=True,villages=True,society=True)
        call("Speed",value=8)
        for lang in ("zh","en"):
            before=call()
            assert before["slot"]==2 and before["speed"]>0
            subprocess.run(["node","--v8-pool-size=1","tests/brief_browser.cjs",lang,origin],cwd=root,check=True,timeout=75)
            after=call()
            assert after["slot"]==2 and after["speed"]==1 and after["tick"]>before["tick"]
            assert not after["cloud"]["stats"]["calls"]
            call("Load",slot=1,backup=0,pause=True)
            checked=call()
            assert checked["voyage"]==storm["voyage"] and checked["tick"]==storm["tick"]
            call("Load",slot=2,backup=0)
            assert call()["speed"]==1
            print("PASS",lang,"storm receipt unchanged, live slot paused, explicit resume, legacy load")
