"""Conditional UI refresh never hides same-tick edits, rollbacks or engine restarts."""
import json,os,shutil,sys,tempfile,time,statistics
from pathlib import Path
from urllib import request
from forge_live import root,engine,key,wait,origin
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
client=request.build_opener(request.ProxyHandler({}))
def poll(token=None,unchanged=False):
    headers={"Origin":origin}
    if token:headers["x-soulwild-since"]=token
    req=request.Request(origin+"/state",headers=headers)
    with client.open(req,timeout=8) as res:
        body=res.read()
        assert res.headers["cache-control"]=="no-store"
        if unchanged:
            assert res.status==204 and not body
            return
        current=res.headers["x-soulwild-state"]
        assert res.status==200 and current and token!=current
        return current,json.loads(body),len(body)
with tempfile.TemporaryDirectory(prefix="sw-refresh-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    with engine(exe,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=False,
            expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
        a,s,_=poll()
        poll(a,True)
        call("Enterprise",**key(s),order=dict(kind="expand",active=True,tick=s["tick"]))
        b,new,_=poll(a)
        assert s["tick"]==new["tick"] and new["voyage"]["living"]["villages"]["expansion"]
        poll(b,True)
        call("Load",slot=1,backup=0)
        c,loaded,_=poll(b)
        assert loaded["generation"]!=new["generation"] and loaded["voyage"]==new["voyage"]
        poll(c,True)
        call("Auto",instance=loaded["voyage"]["id"],value=True)
        receipt=call("Speed",value=1)
        assert receipt["playSession"]==loaded["playSession"] and receipt["speed"]==1 and receipt["saveMicros"]>0
        d,running,_=poll(c)
        wait(call,lambda x:x["tick"]>running["tick"])
        _,later,_=poll(d)
        assert later["tick"]>running["tick"]
        receipt=call("Speed",value=0)
        e,paused,_=poll()
        assert receipt["playSession"]==paused["playSession"] and receipt["tick"]==paused["tick"]
        assert receipt["speed"]==paused["speed"]==0 and receipt["saveMicros"]>0
        poll(e,True)
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        after,now,_=poll(e)
        assert now["voyage"]==paused["voyage"]
        poll(after,True)
    fixture=root/"target/memorial-sample.json"
    if fixture.exists():
        shutil.copyfile(fixture,Path(tmp)/"check.slot2.json")
        with engine(exe,tmp,env) as call:
            call("Load",slot=2,backup=0)
            a,now,size=poll()
            assert size>300000 and now["speed"]==0
            times=[[],[]]
            for _ in range(20):
                for n in (0,1):
                    start=time.perf_counter()
                    poll(a if n else None,bool(n))
                    times[n].append((time.perf_counter()-start)*1000)
            print("PASS archived world",size,"bytes to zero, median ms",[round(statistics.median(x),2) for x in times])
    print("PASS edits, slot reload, run, pause, engine restart, unchanged state")
