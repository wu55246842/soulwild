"""Old campaign to five fairs to a new season. Budget surplus is deliberately supplied by the fixture."""
from pathlib import Path
import os,sys,shutil,json,tempfile,time
from upgrade import run,get,send,sha,root,request,origin,http
def check(exe):
    old=root/"dist/Soulwild-0.8.7-preview.r2/Engine.exe"
    report=dict(engine=sha(exe.read_bytes()),previous=sha(old.read_bytes()),fixtureSurplus=True,calls=0,
                script=sha(Path(__file__).read_bytes()),offers=[],refused=0,writeFailure=False)
    assert report["previous"]=="10ebbc0c9372d94fbf8140229fbbf428d5431651dc3e4a02945a929877b845f4"
    with tempfile.TemporaryDirectory(prefix="sw-lantern-") as tmp:
        home=Path(tmp)
        old=Path(shutil.copyfile(old,home/"before.exe"))
        exe=Path(shutil.copyfile(exe,home/"after.exe"))
        profile=home/"profile"
        profile.mkdir()
        p=profile/"check.slot1.json"
        def seed():
            send("Begin",slot=1,seed=741,auto=True,difficulty=1,expeditions=True)
            send("Speed",value=8)
            for _ in range(700):
                s=get()
                assert s["saved"] and s["cloud"]["stats"]["calls"]==0
                if s["voyage"]["event"]==25 and not s["speed"]:return
                time.sleep(.06)
            raise RuntimeError("Old campaign did not end")
        run(old,profile,seed)
        fresh=json.loads(p.read_bytes())
        assert fresh["schema"]==13
        fresh["voyage"]["ledger"].update(food=300,herb=100,gold=600)
        for i,k in enumerate(fresh["voyage"]["ports"]):
            k.update(patients=7 if i==3 else 2,trust=117 if i==2 else 15)
            k["stock"][0]=55
        p.write_text(json.dumps(fresh),encoding="utf8")
        def load():
            send("Load",slot=1,backup=0)
            s=get()
            assert json.loads(p.read_bytes())["schema"]==14 and s["saved"] and not s["speed"]
            return s
        def refuse(key):
            send(**key,expected=400)
            report["refused"]+=1
        def host(port):
            s=get()
            v=s["voyage"]
            assert len(v.get("fair",{}).get("invitations",[]))==port
            o=next(o for o in s["fair"]["offers"] if o["port"]==port and o["kind"]==port%2 and o["host"]==1)
            key=dict(action="Fair",offer=o,generation=s["generation"],instance=v["id"])
            refuse(dict(key,instance="other"))
            refuse(dict(key,generation=s["generation"]+1))
            for field in ["tick","port","revision","food","treated","goodwill"]:
                refuse(dict(key,offer=dict(o,**{field:o[field]+10})))
            refuse(dict(key,offer=dict(o,cost=dict(o["cost"],gold=0))))
            if not port:
                frozen=p.read_bytes()
                blocked=p.with_name(p.name+".pending")
                blocked.mkdir()
                try:
                    req=request.Request(origin+"/command",json.dumps(key).encode(),{"Content-Type":"application/json","Origin":origin})
                    with http.open(req,timeout=5) as r:assert not json.load(r)["saved"]
                    assert frozen==p.read_bytes() and get()["voyage"]==v
                    report["writeFailure"]=True
                finally:blocked.rmdir()
            send(**key)
            refuse(key)
            after=get()
            refuse(dict(key,generation=after["generation"]))
            w=after["voyage"]
            assert w["ledger"]==o["after"] and w["fair"]["invitations"][-1]==o
            assert w["ports"][port]["trust"]==o["trust"]+o["goodwill"]
            assert w["ports"][port]["served"]==v["ports"][port]["served"]+o["treated"]
            assert w["ports"][port]["stock"][0]==55+o["food"]
            assert all(a["bag"]==b["bag"] for a,b in zip(s["agents"],after["agents"]))
            assert not after["cloud"]["stats"]["calls"]
            report["offers"].append(o)
        def start():
            load()
            for k in range(3):host(k)
        run(exe,profile,start)
        saved=p.read_bytes()
        run(old,profile,lambda:send("Load",slot=1,backup=0,expected=400))
        assert saved==p.read_bytes()
        def finish():
            assert load()["voyage"]==json.loads(saved)["voyage"]
            for k in range(3,5):host(k)
            s=get()
            assert s["fair"]["hometown"]==3 and not s["fair"]["offers"]
            send("Auto",instance=s["voyage"]["id"],value=False)
            send("Inherit",instance=s["voyage"]["id"])
            assert get()["voyage"]["legacy"]["fair"]==3
        run(exe,profile,finish)
        def restart():
            s=load()
            v=s["voyage"]
            assert not s["fair"] and not v.get("fair") and v["event"]==1 and v["legacy"]["fair"]==3
            assert v["ports"][3]["stock"][0]==38 and v["ports"][3]["trust"]>=6
            assert len(list(profile.glob("check.slot1.season-*.json")))==1
            report["legacy"]=v["legacy"]
        run(exe,profile,restart)
    assert report["refused"]==55
    return report
if __name__=="__main__":
    if not __debug__:raise RuntimeError("Assertions required")
    os.environ["TOKIO_WORKER_THREADS"]="1"
    report=check(Path(sys.argv[1]).resolve())
    (root/"target/fair-host.json").write_text(json.dumps(report,indent=2)+"\n",encoding="utf8")
    print("PASS 5 fairs, 55 rejects, save failure, downgrade refusal, inheritance, restart")

