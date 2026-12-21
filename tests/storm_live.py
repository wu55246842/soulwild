"""Replay a single E07 save through actual decision handlers on an isolated engine."""
from pathlib import Path
import os, subprocess, tempfile
from council_live import engine, root
from crossing_live import await_state, decide

def main():
    exe=root/"target/release/soulwild.exe"
    with tempfile.TemporaryDirectory(prefix="sw-storm-") as d:
        env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
        env.update(TEMP=d,TMP=d,SOULWILD_TEST_DIR=d,LOCALAPPDATA=d,TOKIO_WORKER_THREADS="1",
                   RUST_MIN_STACK="33554432",RUST_TEST_THREADS="1",UV_THREADPOOL_SIZE="1")
        def inspect(lang,mode,c):
            subprocess.run(["node","--v8-pool-size=1","tests/pharmacy.cjs",lang,mode,str(c)],
                           env=env,cwd=root,check=True,timeout=20)
        with engine(exe,d,env) as call:
            call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,expeditions=True,delegate_letters=True)
            call("Speed",value=8)
            s=await_state(call,lambda v:v["event"]==6)
            call("Auto",instance=s["voyage"]["id"],value=False)
            await_state(call,lambda v:v["event"]==6 and v["waiting"])
            decide(call,1)
            s=await_state(call,lambda v:v["event"]==7 and v["waiting"])
            if not s["options"][0]["enabled"]:
                call("Borrow",instance=s["voyage"]["id"],revision=6,choice=0)
            base=call()
            assert not base["speed"]
            assert all(o["enabled"] for o in base["options"])
            print("Before",base["tick"],base["crossingTalk"]["storm"],flush=True)
        path=Path(d)/"check.slot1.json"
        original=path.read_bytes()
        outcomes=[]
        for c in range(4):
            path.write_bytes(original)
            with engine(exe,d,env) as call:
                call("Load",slot=1,backup=0)
                s=call()
                assert s["voyage"]==base["voyage"]
                inspect("zh" if c%2==0 else "en","storm",c)
                state=await_state(call,lambda v:v["event"]==8 and v["waiting"])
                v=state["voyage"]
                log=v["storm_log"]
                assert v["history"][6]["choice"]==c
                assert dict(log,result=None)==base["crossingTalk"]["storm"]
                on=v["fleet"]["on_time"]
                assert on==base["options"][c]["crossing"]["on_time"]
                r=log["result"]
                assert r["used"]==[not on[j] and log["voices"][1+j]["willing"] and r["stock"][j]>0 for j in range(2)]
                outcomes.append(r["used"])
                print("Route",c,"on time",on,"shore",r,flush=True)
                inspect("en" if c%2==0 else "zh","shore",c)
            with engine(exe,d,env) as call:
                call("Load",slot=1,backup=0)
                assert call()["voyage"]==v
        assert outcomes[0]==[False,True] and outcomes[1]==[True,False] and outcomes[3]==[False,False]
        print("PASS all four routes, previews, receipts, reload, zero cloud calls")

if __name__=="__main__":
    main()
