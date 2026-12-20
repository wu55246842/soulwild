"""Compare a season after a process interruption with a clean run from the same signal."""
import json
import tempfile
import time
from pathlib import Path
from upgrade import current,previous,root,run,get,send,sha,unpack

class LostProcess(Exception):
    pass

def wait_for(predicate):
    for _ in range(2200):
        state=get()
        assert state["saved"] and state["cloud"]["stats"]["calls"]==0
        if predicate(state):
            return state
        time.sleep(.012)
    raise TimeoutError("No progress toward the next stop")

def main():
    with tempfile.TemporaryDirectory(prefix="sw-rescue-") as tmp:
        home=Path(tmp)
        exe=unpack(current,home/"bin")
        earlier=unpack(previous,home/"old")
        profile=home/"test"
        profile.mkdir()
        slot=profile/"check.slot1.json"
        result=dict(engine=sha(exe.read_bytes()),oldEngine=sha(earlier.read_bytes()))
        def old_full():
            send("Begin",slot=1,seed=741,auto=False,difficulty=1,expeditions=True)
            key=get()["voyage"]["id"]
            for i in range(2):
                send("Decide",instance=key,revision=i,choice=0,command=f"old-{i}")
                if not i:
                    send("Speed",value=8)
                    wait_for(lambda g:g["voyage"]["waiting"])
            assert get()["field"]["mission"]["id"]==0
        run(earlier,profile,old_full)
        old=json.loads(slot.read_bytes())
        assert old["schema"]==2
        def upgraded_full():
            send("Load",slot=1,backup=0)
            v=get()["voyage"]
            assert v["journal"]==old["voyage"]["journal"] and v["rescues"] is None
            send("Auto",instance=v["id"],value=True)
            send("Speed",value=8)
            v=wait_for(lambda g:g["voyage"]["ending"] is not None)["voyage"]
            assert len(v["history"])==24 and len(v["journal"]["missions"])==6 and v["rescues"] is None
            result["legacyFull"]=[len(v["history"]),len(v["journal"]["missions"]),v["rescues"]]
        run(exe,profile,upgraded_full)
        assert json.loads(slot.read_bytes())["schema"]==11
        def begin():
            send("Begin",slot=2,seed=741,auto=True,difficulty=1,expeditions=True)
            send("Speed",value=8)
            wait_for(lambda g:g["rescue"] is not None)
            send("Auto",instance=get()["voyage"]["id"],value=False)
            s=wait_for(lambda g:g["speed"]==0)
            assert s["voyage"]["rescues"][0]["stage"]=="Signal"
            result["signal"]=s["tick"]
        run(exe,profile,begin)
        slot=profile/"check.slot2.json"
        checkpoint=slot.read_bytes()
        key=json.loads(checkpoint)["voyage"]["id"]
        dispatch=dict(instance=key,event=8,stage="Signal",choice=1,term="favor")
        escort=dict(instance=key,event=8,stage="Triage",choice=1)
        def proceed():
            send("Load",slot=2,backup=0)
            s=get()
            assert s["voyage"]["people"][1]["favor"][2]==1
            send("Assist",**dispatch)
            wait_for(lambda g:g["speed"]==0)
            send("Assist",**escort)
        def finish():
            send("Assist",expected=400,**escort)
            send("Assist",expected=400,**dispatch)
            s=wait_for(lambda g:g["voyage"]["waiting"])
            v=s["voyage"]
            assert v["event"]==9 and v["people"][1]["favor"][2]==0
            assert v["rescues"][0]["repaid"]
            return [s["tick"],v["rescues"],v["people"],v["ledger"],v["ports"],[a["bag"] for a in s["agents"]],v["callings"]]
        control=[]
        def baseline():
            proceed()
            control.extend(finish())
        run(exe,profile,baseline)
        slot.write_bytes(checkpoint)
        def crash():
            proceed()
            s=wait_for(lambda g:g["voyage"]["rescues"][0]["stage"]=="Carry")
            send("Speed",value=1)
            goal=s["tick"]+6
            s=wait_for(lambda g:g["tick"]>=goal)
            assert s["voyage"]["rescues"][0]["stage"]=="Carry"
            raise LostProcess()
        try:
            run(exe,profile,crash)
        except LostProcess:
            pass
        interrupted=json.loads(slot.read_bytes())
        assert interrupted["voyage"]["rescues"][0]["stage"]=="Carry"
        result["carryTick"]=interrupted["tick"]
        def resume():
            send("Load",slot=2,backup=0)
            send("Speed",value=8)
            assert finish()==control
            result.update(matchedUninterrupted=True,pausedAt=control[0],repaid=control[1][0]["repaid"],calls=get()["cloud"]["stats"]["calls"])
        run(exe,profile,resume)
        (root/"knowledge_base/preview-resume.json").write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
        print(result)
if __name__=="__main__":
    main()

