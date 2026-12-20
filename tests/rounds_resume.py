"""Test previous campaign migration, write failures, two visits, restart and rollback. Isolated port 4388."""
import json, tempfile, sys, shutil
from pathlib import Path
from upgrade import run, send, get, root, sha, origin, request, http
from rescue_resume import wait_for,LostProcess

def test(exe):
    ref=root/"dist/Soulwild-0.8.5-preview-r2/Engine.exe"
    assert sha(ref.read_bytes())=="37a371de11d441526fbe7285fd43410dd45081762b2396c52321841e7ad73414"
    result=dict(prior=sha(ref.read_bytes()),engine=sha(exe.read_bytes()),script=sha(Path(__file__).read_bytes()),
        slots=[],rejected=0,writeFailures=0,interruptions=0,calls=0)
    with tempfile.TemporaryDirectory(prefix="sw-rounds-") as d:
        work=Path(d)
        profile=work/"new"
        profile.mkdir()
        def begin():
            for i in (1,2,3):
                send("Begin",slot=i,auto=False,expeditions=True,seed=740+i,difficulty=i-1)
                s=get()
                send("Decide",instance=s["voyage"]["id"],revision=0,choice=1,command="first")
                wait_for(lambda x:x["voyage"]["event"]==2 and x["voyage"]["waiting"])
        run(ref,profile,begin)
        safe=work/"prior"
        shutil.copytree(profile,safe)
        for i in (1,2,3):
            file=profile/f"check.slot{i}.json"
            original=file.read_bytes()
            src=json.loads(original)
            assert src["schema"]==11
            capture={}
            def reject(data):
                send(**data,expected=400)
                result["rejected"]+=1
            def load():
                send("Load",slot=i,backup=0)
                s=get()
                assert s["tick"]==src["tick"] and s["slot"]==i and s["rounds"]["row"]["event"]==2
                return s
            def dispatch(turn,agent,port,kit):
                s=get()
                key=dict(action="Visit",instance=s["voyage"]["id"],event=2,turn=turn,
                         agent=agent,port=port,kit=kit,generation=s["generation"])
                reject(dict(key,generation=key["generation"]+1))
                reject(dict(key,turn=turn+1))
                reject(dict(key,instance=key["instance"]+"-stale"))
                frozen=file.read_bytes()
                pending=file.with_name(file.name+".pending")
                pending.mkdir()
                try:
                    req=request.Request(origin+"/command",json.dumps(key).encode(),{"Content-Type":"application/json","Origin":origin})
                    with http.open(req,timeout=5) as res:assert not json.load(res)["saved"]
                    assert file.read_bytes()==frozen and s["voyage"]==get()["voyage"]
                    result["writeFailures"]+=1
                finally:pending.rmdir()
                send(**key)
                after=get()
                assert after["saved"] and after["generation"]>s["generation"]
                reject(key)
                reject(dict(key,generation=after["generation"]))
                assert after["voyage"]==get()["voyage"]
                return after
            def enter():
                s=load()
                assert s["voyage"]==src["voyage"]
                changed=dispatch(0,1,1,2)
                assert changed["voyage"]["ledger"]["wood"]==src["voyage"]["ledger"]["wood"]-2
                assert changed["voyage"]["ports"][1]["clinic"]
                capture["after"]=changed["voyage"]
                raise LostProcess()
            try:run(exe,profile,enter)
            except LostProcess:result["interruptions"]+=1
            else:raise AssertionError("Missing interruption")
            current=file.read_bytes()
            assert json.loads(current)["schema"]==12
            run(ref,profile,lambda:send("Load",slot=i,backup=0,expected=400))
            assert file.read_bytes()==current
            def finish():
                s=load()
                assert capture["after"]==s["voyage"]
                after=dispatch(1,0,2,1)
                v=after["voyage"]
                assert v["ledger"]["herb"]==src["voyage"]["ledger"]["herb"]-1
                assert not after["rounds"]["plans"]
                assert load()["voyage"]==v
                result["slots"].append(dict(slot=i,old=sha(original),current=sha(file.read_bytes()),row=v["rounds"][0]))
            run(exe,profile,finish)
            assert (safe/file.name).read_bytes()==original
        def rollback():
            for i in (1,2,3):
                send("Load",slot=i,backup=0)
                s=get()
                assert s["seed"]==740+i and s["voyage"]["event"]==2 and "rounds" not in s["voyage"]
        run(ref,safe,rollback)
        result["manualRollback"]=True
        assert result["rejected"]==30 and result["writeFailures"]==6
    return result

if __name__=="__main__":
    if not __debug__:raise SystemExit("Enable assertions")
    result=test(Path(sys.argv[1]).resolve())
    (root/"target/rounds-resume.json").write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
    print("PASS 3 slots, 6 failed replacements, 30 refused commands, 3 forced test-engine exits and rollback")
