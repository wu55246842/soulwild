"""An isolated 80-day expanded society on the real Windows server."""
import json,os,tempfile,subprocess,time,statistics
from forge_live import root,engine,key

if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target/release/soulwild.exe"
with tempfile.TemporaryDirectory(prefix="sw-perf-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    with engine(exe,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=False,
            expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
        initial=call()
        call("Enterprise",**key(initial),order=dict(kind="expand",active=True,tick=0))
        call("Auto",instance=initial["voyage"]["id"],value=True)
        call("Speed",value=8)
        stop=time.monotonic()+170
        while True:
            time.sleep(.25)
            s=call()
            if s["tick"]>=28800:break
            if not s["speed"]:
                assert s["voyage"]["event"]==25
                call("Speed",value=8)
            assert time.monotonic()<stop,s["tick"]
        call("Speed",value=0)
        last=call()
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert last["voyage"]==call()["voyage"]
        samples=[]
        for _ in range(40):
            start=time.perf_counter()
            s=call()
            samples.append((time.perf_counter()-start)*1000)
            assert s["tick"]==last["tick"] and s["voyage"]==last["voyage"]
        alive=sum(not r["dead"] for r in s["voyage"]["living"]["villages"]["residents"])
        assert alive>=500
        metrics=dict(alive=alive,tick=s["tick"],calls=len(samples),medianMs=round(statistics.median(samples),2),
            p95Ms=round(sorted(samples)[37],2),cloudCalls=s["cloud"]["stats"]["calls"])
        print(metrics,flush=True)
        result=subprocess.check_output(["node","tests/performance_browser.cjs"],cwd=root,timeout=40)
        metrics["edgeHeadless1080"]=json.loads(result)
        assert not call()["speed"]
        print("PASS",metrics)
        (root/"target/rc12-ui.json").write_text(json.dumps(metrics,indent=2)+"\n")
