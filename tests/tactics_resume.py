"""Play an old world into E17. Migrate, interrupt, replay and test the new tactics."""
from pathlib import Path
import tempfile,json,subprocess
from upgrade import sha,root,current,run,send,get,unpack
from rescue_resume import wait_for,LostProcess
from wish_recovery import reply

def main():
    import sys,upgrade,wish_recovery
    if "--preview" in sys.argv:
        upgrade.origin=wish_recovery.origin="http://127.0.0.1:4389"
    old=root/"dist/Soulwild-0.8.4-preview.zip"
    assert sha(old.read_bytes())=="79fb8be59f55455e71290be7295de72105cac49ad0a8a2e0b2359588e7e61e6b"
    with tempfile.TemporaryDirectory(prefix="sw-tactics-") as tmp:
        folder=Path(tmp)
        profile=folder/"saves"
        profile.mkdir()
        a=unpack(old,folder/"old")
        b=unpack(current,folder/"new")
        slot=profile/"check.slot1.json"
        info=dict(engine=sha(b.read_bytes()),previous=sha(a.read_bytes()),migration=[10,11],
                  script=sha(Path(__file__).read_bytes()),refused=0,faults=[],wins=[])
        def advance(e):
            return wait_for(lambda x:x["voyage"]["event"]==e and x["voyage"]["waiting"])
        def decide(e):
            s=advance(e)
            key=dict(instance=s["voyage"]["id"],revision=e-1,choice=0)
            if not s["options"][0]["enabled"]:send("Borrow",**key)
            send("Decide",**key,command="tactic-"+str(e))
            if e==1:send("Speed",value=8)
        def opening():
            send("Begin",slot=1,auto=False,seed=741,difficulty=2)
            for e in range(1,17):decide(e)
            advance(17)
        run(a,profile,opening)
        pre=json.loads(slot.read_bytes())
        assert pre["schema"]==10
        instance=pre["voyage"]["id"]
        def snapshot():
            state=get()
            assert not state["speed"] and not state["cloud"]["stats"]["calls"]
            return (state["agents"],state["voyage"],state["tactics"],slot.read_bytes())
        def reject(cmd):
            frozen=snapshot()
            send(**cmd,expected=400)
            assert snapshot()==frozen
            info["refused"]+=1
        def fail(cmd):
            frozen=snapshot()
            tmp=slot.with_name(slot.name+".pending")
            tmp.mkdir()
            try:assert not reply(cmd)["saved"] and frozen==snapshot()
            finally:tmp.rmdir()
            info["faults"].append([cmd["event"],cmd["revision"],cmd["op"]])
        def enter(e):
            s=advance(e)
            key=dict(action="Maneuver",event=e,generation=s["generation"],instance=instance)
            cmd=dict(key,revision=0,op=11)
            fail(cmd)
            send(**cmd)
            reject(cmd)
            reject(dict(key,revision=0,op=2))
            reject(dict(key,revision=0,op=13))
            reject(dict(key,revision=0,op=0,generation=s["generation"]+1))
            reject(dict(action="Auto",instance=instance,value=True))
            reject(dict(action="Respond",instance=instance,revision=e-1,play=3,round=0))
            t=get()["tactics"]
            path=json.loads(subprocess.check_output(["node","-e",
                'const plan=require("./tests/route_tactics.cjs");console.log(JSON.stringify(plan(JSON.parse(process.argv[1]),process.argv[2]==="17")))',
                json.dumps(t),str(e)],cwd=root))
            return path
        def play(e,path,start,end):
            key=dict(action="Maneuver",event=e,generation=get()["generation"],instance=instance)
            for i in range(start,end):
                cmd=dict(key,revision=i,op=path[i])
                if i==len(path)-1 or i==2:fail(cmd)
                send(**cmd)
                reject(cmd)
                assert get()["tactics"]["revision"]==i+1
        def load():
            send("Load",slot=1,backup=0)
            return get()
        def reward(i):
            s=get()
            return [s["agents"][i]["bag"]["renown"],s["voyage"]["people"][i]["xp"]]
        for e,i in [(17,0),(23,2)]:
            stage={}
            def begin():
                s=load()
                if e==23:
                    for j in range(17,23):decide(j)
                else:assert s["voyage"]==pre["voyage"]
                path=enter(e)
                stage.update(path=path,initial=reward(i))
                play(e,path,0,4)
                stage.update(frozen=get()["tactics"],tick=get()["tick"])
                raise LostProcess()
            try:run(b,profile,begin)
            except LostProcess:pass
            else:raise AssertionError("expected interruption")
            upgraded=slot.read_bytes()
            assert json.loads(upgraded)["schema"]==11
            run(a,profile,lambda:send("Load",slot=1,backup=0,expected=400))
            assert slot.read_bytes()==upgraded
            def finish():
                s=load()
                assert s["tick"]==stage["tick"] and s["tactics"]==stage["frozen"]
                play(e,stage["path"],4,len(stage["path"]))
                result=get()["tactics"]["board"]
                assert result["won"] and result["bonus"] and not result["hits"]
                delta=[a-b for a,b in zip(reward(i),stage["initial"])]
                assert delta==[7,2]
                info["wins"].append(dict(event=e,steps=result["turn"],delta=delta,tick=s["tick"],resumed=4))
                assert load()["tactics"]["board"]==result
                reject(dict(action="Maneuver",instance=instance,generation=get()["generation"],event=e,revision=result["turn"],op=10))
            run(b,profile,finish)
        info.update(oldWriteBlocked=True,interruptions=2,calls=0)
        (root/"knowledge_base/preview-tactics-resume.json").write_text(json.dumps(info,indent=2)+"\n",encoding="utf8")
        print("PASS",info)
if __name__=="__main__":main()
