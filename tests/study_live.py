"""From an actual E07 choice to the read-only E08 and history chart."""
import os,sys,subprocess,tempfile
from pathlib import Path
from forge_live import engine,root,origin
from crossing_live import await_state,decide
if not __debug__:raise RuntimeError("Enable assertions")

exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
with tempfile.TemporaryDirectory(prefix="sw-study-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    with engine(exe,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,expeditions=True,delegate_letters=True)
        call("Speed",value=8)
        s=await_state(call,lambda v:v["event"]==6)
        call("Auto",instance=s["voyage"]["id"],value=False)
        s=await_state(call,lambda v:v["event"]==6 and v["waiting"])
        call("GiveWord",instance=s["voyage"]["id"],revision=5,courier=2,generation=s["generation"])
        decide(call,1)
        base=await_state(call,lambda v:v["event"]==7 and v["waiting"])
        assert base["stormReview"] is None and base["crossingTalk"]["storm"]["spare"]
        decide(call,0)
        end=await_state(call,lambda v:v["event"]==8 and v["waiting"])
        assert end["stormReview"]==[o["crossing"]["eta"] for o in base["options"]]
        assert end["voyage"]["fleet"]["on_time"]==[True,False]
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        before=call()
        assert before["stormReview"]==end["stormReview"] and before["voyage"]==end["voyage"]
        for lang in ("zh","en"):
            subprocess.run(["node","--v8-pool-size=1","tests/study_browser.cjs",lang,origin],cwd=root,check=True,timeout=70)
            after=call()
            assert before["tick"]==after["tick"] and before["voyage"]==after["voyage"]
            assert not after["cloud"]["stats"]["calls"]
