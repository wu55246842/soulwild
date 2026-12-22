"""No expansion, no votes, no edits to inventory. The first four assembly slots per world."""
from pathlib import Path
import json,os,sys,tempfile,time,subprocess
from urllib import request
if not __debug__:raise RuntimeError("Enable assertions")
root=Path(__file__).resolve().parents[1]
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
origin="http://127.0.0.1:4396"
client=request.build_opener(request.ProxyHandler({}))
rows=[]
for seed in range(1,7):
    with tempfile.TemporaryDirectory(prefix="sw-assembly-") as tmp:
        env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
        env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
        with subprocess.Popen([exe,"--test-world","--fast","--soak","--quest-test"],cwd=tmp,env=env,
                stdout=subprocess.PIPE,creationflags=subprocess.CREATE_NO_WINDOW) as proc:
            try:
                assert any(line.strip()==("Soulwild "+origin+"/").encode() for line in proc.stdout)
                def call(action=None,**kw):
                    assert proc.poll() is None
                    body=json.dumps(dict(action=action,**kw)).encode() if action else None
                    req=request.Request(origin+("/command" if action else "/state"),body,{"Origin":origin,"Content-Type":"application/json"})
                    with client.open(req,timeout=8) as res:data=json.loads(res.read())
                    assert data["saved"]
                    if not action:assert not data["cloud"]["active"] and data["cloud"]["stats"]["calls"]==0
                    return data
                call("Begin",slot=1,seed=seed,difficulty=seed%3,roles=[0,1,2],auto=True,
                     expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
                call("Speed",value=8)
                deadline=time.monotonic()+105
                topics=[]
                minimum=10**6
                while len(topics)<4:
                    time.sleep(.15)
                    s=call()
                    assert time.monotonic()<deadline and s["tick"]<16000
                    if not s["speed"]:
                        assert s["voyage"]["event"]==25
                        call("Speed",value=8)
                    v=s["voyage"]
                    m=v["living"]["villages"]["society"].get("forum",{}).get("open")
                    if m and m["id"]>len(topics):
                        assert not m["vote"] and m["id"]==len(topics)+1
                        topics.append([m["n"],m["k"],m["day"]])
                        minimum=min(minimum,min(p["stock"][2] for p in v["ports"]))
                rows.append(dict(seed=seed,difficulty=seed%3,topics=topics,minHerbsAtPoll=minimum))
                print(rows[-1],flush=True)
                call("Quit")
                assert proc.wait(timeout=7)==0
            finally:
                if proc.poll() is None:proc.kill()
print("PASS",len(rows),"worlds",sorted(set(n for row in rows for n,k,d in row["topics"])))
(root/"target"/("forum-seeds-"+exe.parent.name+".json")).write_text(json.dumps(rows,indent=2)+"\n")
