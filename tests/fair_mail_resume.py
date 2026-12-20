"""Validate real format-12 to format-14 upgrades, signal recovery and rollback on disposable slots."""
import json,shutil,sys,tempfile
from pathlib import Path
from upgrade import run,send,get,root,sha,origin,request,http
from rescue_resume import wait_for

def check(exe):
    old=root/"dist/Soulwild-0.8.6-preview/Engine.exe"
    report=dict(engine=sha(exe.read_bytes()),prior=sha(old.read_bytes()),script=sha(Path(__file__).read_bytes()),
                calls=0,slots=[],rejected=0,writeFailures=0,restarts=0,manualRollback=False)
    assert report["prior"]=="998d2120de968f63eb7a68a56f882df9836f932eec8d90b0ec081ccd10da8004"
    with tempfile.TemporaryDirectory(prefix="sw-mail-") as tmp:
        home=Path(tmp)
        old=Path(shutil.copyfile(old,home/"previous.exe"))
        exe=Path(shutil.copyfile(exe,home/"current.exe"))
        profile=home/"new"
        profile.mkdir()
        def seed():
            for slot in range(1,4):
                send("Begin",slot=slot,auto=False,expeditions=True,difficulty=slot-1,seed=740+slot)
        run(old,profile,seed)
        safe=home/"pre-upgrade"
        shutil.copytree(profile,safe)
        for i in range(1,4):
            primary=profile/f"check.slot{i}.json"
            original=primary.read_bytes()
            assert json.loads(original)["schema"]==12
            captured={}
            def load():
                send("Load",slot=i,backup=0)
                s=get()
                assert s["saved"] and not s["speed"] and not s["cloud"]["stats"]["calls"]
                assert s["slot"]==i and s["seed"]==740+i
                return s
            def reject(data):
                send(**data,expected=400)
                report["rejected"]+=1
            def submit(s,o):
                key=dict(action="Post",instance=s["voyage"]["id"],generation=s["generation"],offer=o)
                reject(dict(key,generation=key["generation"]+1))
                reject(dict(key,instance="other"))
                for k in ("revision","tick","phase","deadline","eta"):
                    reject(dict(key,offer=dict(o,**{k:o[k]+1})))
                frozen=primary.read_bytes()
                blocked=primary.with_name(primary.name+".pending")
                blocked.mkdir()
                try:
                    req=request.Request(origin+"/command",json.dumps(key).encode(),{"Content-Type":"application/json","Origin":origin})
                    with http.open(req,timeout=5) as response:assert not json.load(response)["saved"]
                    assert primary.read_bytes()==frozen and get()["voyage"]==s["voyage"]
                    report["writeFailures"]+=1
                finally:blocked.rmdir()
                send(**key)
                reject(key)
            def first():
                s=load()
                assert not s["post"]["active"] and json.loads(primary.read_bytes())["schema"]==14
                o=next(o for o in s["post"]["offers"] if o["agent"]==i-1 and o["pick"])
                submit(s,o)
                stop=wait_for(lambda x:x["post"] and x["post"]["signal"])
                assert not stop["speed"]
                reject(dict(action="Speed",value=8))
                reject(dict(action="Decide",instance=s["voyage"]["id"],revision=0,command="skip",choice=0))
                reject(dict(action="Edit",index=i-1,generation=stop["generation"],revision=stop["agents"][i-1]["revision"],persona=s["agents"][i-1]["persona"]))
                captured["stop"]=stop
            run(exe,profile,first)
            report["restarts"]+=1
            upgraded=primary.read_bytes()
            run(old,profile,lambda:send("Load",slot=i,backup=0,expected=400))
            assert primary.read_bytes()==upgraded
            def second():
                s=load()
                stop=captured["stop"]
                assert s["voyage"]==stop["voyage"] and s["post"]==stop["post"] and s["tick"]==stop["tick"]
                m=s["voyage"]["mail"][0]
                o=next(x for x in s["post"]["offers"] if x["light"]==(i!=2) and (x["port"]!=m["first"]["port"])==(i!=2))
                submit(s,o)
                done=wait_for(lambda x:x["voyage"]["mail"][0]["arrived"] is not None)
                assert done["voyage"]["waiting"] and not done["post"] and not done["speed"]
                assert done["voyage"]["ledger"]["ore"]==s["voyage"]["ledger"]["ore"]-int(o["light"])
                assert done["tick"]==o["eta"]
                reject(dict(action="Post",instance=s["voyage"]["id"],generation=done["generation"],offer=o))
                captured["done"]=done
            run(exe,profile,second)
            report["restarts"]+=1
            def receipt():
                s=load()
                assert s["voyage"]==captured["done"]["voyage"]
                row=s["voyage"]["mail"][0]
                assert s["agents"][i-1]["pos"]==next(k["pos"] for k in s["sites"] if k["kind"]=="village" and k["island"]==row["second"]["port"]+1)
                report["slots"].append(dict(slot=i,old=sha(original),new=sha(primary.read_bytes()),mail=row))
                send("Decide",instance=s["voyage"]["id"],revision=0,choice=1,command="after-post")
                wait_for(lambda x:x["voyage"]["waiting"] and x["voyage"]["event"]==2)
            run(exe,profile,receipt)
            assert (safe/primary.name).read_bytes()==original
        def rollback():
            for i in range(1,4):
                send("Load",slot=i,backup=0)
                s=get()
                assert s["tick"]==0 and s["seed"]==740+i and "mail" not in s["voyage"]
        run(old,safe,rollback)
        report["manualRollback"]=True
    assert report["rejected"]==60 and report["writeFailures"]==6
    return report
if __name__=="__main__":
    if not __debug__:raise SystemExit("Assertions required")
    result=check(Path(sys.argv[1]).resolve())
    (root/"target/fair-resume.json").write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
    print("PASS 3 slots, 6 write failures, 60 refused commands, 6 restart checkpoints and original rollback")
