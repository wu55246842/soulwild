"""An isolated 80-day expanded society on the real Windows server."""
import json,os,tempfile,subprocess,time,statistics
from forge_live import root,engine,key,origin
from urllib import request

def profile(before):
    client=request.build_opener(request.ProxyHandler({}))
    req=request.Request(origin+"/state",headers={"Origin":origin,"X-Soulwild-Measure":"1"})
    samples={k:[] for k in ("lock","prepare","serialize","transport","pythonParse","total")}
    for _ in range(40):
        start=time.perf_counter_ns()
        with client.open(req,timeout=8) as res:
            raw=res.read()
            receive=time.perf_counter_ns()
            parts=list(map(int,res.headers["x-soulwild-micros"].split(",")))
        decoding=time.perf_counter_ns()
        data=json.loads(raw)
        finish=time.perf_counter_ns()
        assert data["voyage"]==before["voyage"] and data["tick"]==before["tick"]
        assert len(parts)==3 and min(parts)>=0
        values=[*parts,(receive-start)/1000-sum(parts),(finish-decoding)/1000,(finish-start)/1000]
        for key,val in zip(samples,values):samples[key].append(val/1000)
        del data
    return {"bytes":len(raw),"calls":40,"milliseconds":{k:{"median":round(statistics.median(v),3),
            "p95":round(sorted(v)[37],3)} for k,v in samples.items()}}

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
        metrics["segments"]=profile(last)
        print(metrics,flush=True)
        result=subprocess.check_output(["node","tests/performance_browser.cjs"],cwd=root,timeout=40)
        metrics["edgeHeadless1080"]=json.loads(result)
        assert not call()["speed"]
        print("PASS",metrics)
        (root/"target/rc12-ui.json").write_text(json.dumps(metrics,indent=2)+"\n")
