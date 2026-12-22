"""Teach a first harvest in a disposable offline voyage."""
import os,subprocess,sys,tempfile
from forge_live import engine,root

if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"

def sample(lang,job):
    with tempfile.TemporaryDirectory(prefix="sw-first-") as tmp:
        env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
        env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
        with engine(exe,tmp,env) as call:
            party=[dict(name="Lan",soul="Curious",prompt="Explore ruins"),
                   dict(name="Man",soul="Kind, never fish",prompt="Gather herbs"),
                   dict(name="Yan",soul="Cautious",prompt="Build beacons")]
            call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=False,
                expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True,personas=party)
            before=call()
            assert not before["harvestAllowed"][1][1]
            subprocess.run(["node","--v8-pool-size=1","tests/mentor_browser.cjs",lang,"4388",str(job)],cwd=root,timeout=64,check=True)
            after=call()
            if job==3:
                assert after["playSession"]!=before["playSession"] and after["tick"]==before["tick"]
                assert after["agents"][0]["revision"]==before["agents"][0]["revision"]+2
                assert after["cloud"]["stats"]["calls"]==0
                return
            assert after["playSession"]==before["playSession"] and after["tick"]>before["tick"]
            assert after["agents"][0]["revision"]==before["agents"][0]["revision"]+1
            assert after["agents"][0]["persona"]["soul"]==party[0]["soul"]
            call("Speed",value=0)
            paused=call()
            call("Load",slot=1,backup=0)
            loaded=call()
            assert loaded["playSession"]!=after["playSession"]
            assert loaded["tick"]==paused["tick"] and not any(loaded["activities"]), (paused["tick"],loaded["tick"])
            assert loaded["agents"][0]["persona"]==after["agents"][0]["persona"]
            assert loaded["cloud"]["stats"]["calls"]==0
if __name__=="__main__":
    for item in [("zh",0),("en",1),("zh",2),("en",3)]:sample(*item)
