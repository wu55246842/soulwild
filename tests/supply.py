"""Exercise a real schema 4 upgrade and interrupt an isolated QA engine mid-shipment."""
import json,tempfile
from pathlib import Path
from upgrade import root,current,unpack,run,send,get,sha
from rescue_resume import wait_for,LostProcess

def main():
    prior=root/"dist/Soulwild-0.4.0-preview.zip"
    assert sha(prior.read_bytes())=="6ce9f86a4486b5f8ba52ce4fffb0ea2d6a18561565414480fab91d5fbc2fcfc7"
    with tempfile.TemporaryDirectory(prefix="sw-supply-") as tmp:
        home=Path(tmp)
        old=unpack(prior,home/"older")
        exe=unpack(current,home/"latest")
        profile=home/"profile"
        profile.mkdir()
        slot=profile/"check.slot1.json"
        result=dict(engine=sha(exe.read_bytes()),previous=sha(old.read_bytes()))
        def begin():
            send("Begin",seed=741,slot=1,difficulty=1,auto=False,expeditions=True)
            send("Decide",instance=get()["voyage"]["id"],revision=0,choice=1,command="first")
            send("Speed",value=8)
            state=wait_for(lambda s:s["voyage"]["waiting"])
            assert state["tick"]==95
        run(old,profile,begin)
        original=json.loads(slot.read_bytes())
        assert original["schema"]==4 and "harbors" not in original["voyage"]
        def upgrade():
            send("Load",slot=1,backup=0)
            v=get()["voyage"]
            assert v["harbors"] is None and v["callings"]
            for k in ("callings","history","ports","ledger","contracts"):
                assert v[k]==original["voyage"][k],k
            send("Priority",expected=400,instance=v["id"],day=0,port=4)
        run(exe,profile,upgrade)
        updated=slot.read_bytes()
        assert json.loads(updated)["schema"]==11
        run(old,profile,lambda:send("Load",expected=400,slot=1,backup=0))
        assert slot.read_bytes()==updated
        result.update(migration=[4,11],oldWriteBlocked=True)
        profile=home/"new"
        profile.mkdir()
        slot=profile/"check.slot1.json"
        def init():
            send("Begin",seed=741,slot=1,difficulty=1,auto=False,expeditions=True)
            key=get()["voyage"]["id"]
            cmd=dict(instance=key,day=0,port=4)
            send("Priority",**cmd)
            send("Priority",expected=400,**cmd)
            send("Priority",expected=400,**dict(cmd,port=2))
            assert get()["voyage"]["harbors"]["priority"]==4
        run(exe,profile,init)
        checkpoint=slot.read_bytes()
        key=json.loads(checkpoint)["voyage"]["id"]
        def start():
            send("Load",slot=1,backup=0)
            send("Decide",instance=key,revision=0,choice=1,command="first")
        def end():
            s=wait_for(lambda x:x["voyage"]["waiting"])
            assert s["tick"]==95
            send("Priority",expected=400,instance=key,day=0,port=4)
            send("Decide",instance=key,revision=1,choice=0,command="second")
            send("Scout",instance=key,id=0,agent=0,detour=True)
            send("Speed",value=8)
            s=wait_for(lambda x:x["speed"]==0)
            send("Report",instance=key,id=0,answer=0)
            s=wait_for(lambda x:x["voyage"]["waiting"])
            h=s["voyage"]["harbors"]
            assert h["shipped"]==h["staff"][4]["received"]==5 and not h["sailings"],h
            return [s["tick"],s["voyage"],s["agents"]]
        control=[]
        def baseline():
            start()
            send("Speed",value=8)
            control.extend(end())
        run(exe,profile,baseline)
        slot.write_bytes(checkpoint)
        def crash():
            start()
            s=wait_for(lambda x:x["tick"]>=38)
            assert s["voyage"]["harbors"]["sailings"]
            raise LostProcess()
        try:run(exe,profile,crash)
        except LostProcess:pass
        mid=json.loads(slot.read_bytes())
        h=mid["voyage"]["harbors"]
        assert h["staff"][4]["received"]==0 and h["shipped"]==h["sailings"][0]["qty"]==5
        result.update(tick=mid["tick"],remaining=len(h["sailings"][0]["path"]))
        def resume():
            send("Load",slot=1,backup=0)
            send("Speed",value=8)
            actual=end()
            assert actual==control
            h=actual[1]["harbors"]
            result.update(delivered=h["staff"][4]["last_drop"],port=4,received=h["staff"][4]["received"],
                pausedAt=actual[0],calls=get()["cloud"]["stats"]["calls"],replayBlocked=True,matchesControl=True)
        run(exe,profile,resume)
        (root/"knowledge_base/preview-supply.json").write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
        print(result)
if __name__=="__main__":main()
