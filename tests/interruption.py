"""Interrupt an isolated copy of the packed engine during an active expedition."""
import json
import tempfile
import time
from pathlib import Path
from urllib import request
from upgrade import current,root,run,get,send,sha,unpack,http,origin

def main():
    with tempfile.TemporaryDirectory(prefix="sw-interrupt-") as tmp:
        home=Path(tmp)
        exe=unpack(current,home/"bin")
        profile=home/"profile"
        profile.mkdir()
        slot=profile/"check.slot1.json"
        payload=dict(revision=0,choice=0,command="loan")
        def failure():
            send("Begin",slot=1,seed=741,auto=False,difficulty=1,expeditions=True)
            payload["instance"]=get()["voyage"]["id"]
            before=slot.read_bytes()
            # Block only the temporary replacement file, never the primary.
            pending=profile/"check.slot1.json.pending"
            pending.mkdir()
            req=request.Request(origin+"/command",json.dumps(dict(action="Decide",**payload)).encode(),{"Content-Type":"application/json","Origin":origin})
            with http.open(req,timeout=5) as res:
                assert not json.load(res)["saved"]
            assert slot.read_bytes()==before
            assert get()["voyage"]["history"]==[]
            pending.rmdir()
            failed=get()
            if failed.get("saveHold"):
                send("RetrySave",slot=1,generation=failed["generation"])
            send("Decide",**payload)
            for _ in range(200):
                if get()["voyage"]["waiting"]:
                    break
                time.sleep(.02)
            send("Decide",instance=payload["instance"],revision=1,choice=0,command="promise")
            assert get()["field"]["mission"]["agent"] is None
        run(exe,profile,failure)
        report=dict(engine=sha(exe.read_bytes()),temporaryWriteRejected=True,primaryUnchanged=True)
        def crash():
            send("Load",slot=1,backup=0)
            send("Scout",instance=payload["instance"],id=0,agent=2,detour=True)
            for _ in range(180):
                s=get()
                if s["tick"]>=110 and s["field"]["mission"]["arrived"] is None:
                    report["lastSeenTick"]=s["tick"]
                    raise SimulatedPowerLoss()
                time.sleep(.008)
            raise RuntimeError("missed in-flight window")
        # run() kills and waits for its own process on exceptional exit,
        # bypassing both Quit and the normal save-on-close path.
        try:
            run(exe,profile,crash)
        except SimulatedPowerLoss:
            pass
        checkpoint=json.loads(slot.read_bytes())
        report["checkpoint"]=checkpoint["tick"]
        assert 96<=checkpoint["tick"]<=report["lastSeenTick"]+8
        assert checkpoint["voyage"]["journal"]["missions"][0]["agent"]==2
        def resume():
            key=payload["instance"]
            send("Load",slot=1,backup=0)
            send("Decide",**payload)
            send("Scout",expected=400,instance=key,id=0,agent=2,detour=True)
            for _ in range(400):
                state=get()
                if state["field"]["mission"]["arrived"] is not None:
                    break
                time.sleep(.02)
            assert state["field"]["mission"]["via"] is not None
            assert state["speed"]==0 and state["voyage"]["debt"]==6
            before=state["voyage"]["ledger"]["herb"]
            send("Report",instance=key,id=0,answer=1)
            send("Report",expected=400,instance=key,id=0,answer=1)
            result=get()
            report["herbsAdded"]=result["voyage"]["ledger"]["herb"]-before
            assert report["herbsAdded"]==4
            assert len(result["voyage"]["history"])==2
            report["recoveredArrival"]=state["tick"]
            report["calls"]=result["cloud"]["stats"]["calls"]
        run(exe,profile,resume)
        (root/"knowledge_base/preview-interruption.json").write_text(json.dumps(report,indent=2)+"\n",encoding="utf8")
        print(report)
class SimulatedPowerLoss(Exception):
    pass
if __name__=="__main__":
    main()

