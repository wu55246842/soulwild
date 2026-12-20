"""Reach all optional stories through real deliveries. Use a separate temporary profile."""
import json
import tempfile
import time
from pathlib import Path
from upgrade import root, current, run, get, send, unpack, sha

def wait_for(test):
    for _ in range(2000):
        state=get()
        assert state["saved"] and state["cloud"]["stats"]["calls"]==0
        if test(state):
            return state
        time.sleep(.025)
    raise RuntimeError("Timed out during delivery")

def buy(state,good,qty):
    ledger=state["voyage"]["ledger"]
    for _ in range(max(0,qty-ledger[["food","wood","herb","ore"][good]])):
        state=get()
        v=state["voyage"]
        price,k=min((state["prices"][k][good]+(0 if port["route"] else 3),k)
                    for k,port in enumerate(v["ports"]) if port["stock"][good])
        send("Trade",instance=v["id"],port=k,good=good,person=0,order=v["supplies"],quote=price)

def main():
    with tempfile.TemporaryDirectory(prefix="sw-letters-") as tmp:
        home=Path(tmp)
        exe=unpack(current,home/"bin")
        profile=home/"profile"
        profile.mkdir()
        report={"engine":sha(exe.read_bytes()),"letters":[]}
        def start():
            send("Begin",slot=1,seed=741,auto=True,difficulty=1,expeditions=True)
            send("Speed",value=8)
            state=wait_for(lambda s:s["voyage"]["ending"] is not None)
            key=state["voyage"]["id"]
            for idx,letter in enumerate(state["threads"]):
                assert letter["opened"]
                send("Letter",instance=key,id=idx,choice=0)
                send("Letter",expected=400,instance=key,id=idx,choice=1)
            assert all(not l["fulfilled"] for l in get()["threads"])
            for idx in [4,1,2,0,3,5]:
                entry=state["threads"][idx]
                k=entry["port"]
                agent=entry["agent"]
                # GET and pause are separate requests. A shift or storm may
                # change between them. Only buy once the frozen offer is valid.
                def ready(s):
                    return s["offers"][k]["available"] and s["agents"][agent]["hp"]>=30
                for attempt in range(4):
                    send("Speed",value=8 if attempt==0 else 3)
                    seen=wait_for(ready)
                    send("Speed",value=0)
                    frozen=get()
                    assert frozen["speed"]==0 and frozen["tick"]>=seen["tick"]
                    if ready(frozen):
                        break
                    assert frozen["tick"]>seen["tick"],"Offer changed while paused"
                    report.setdefault("shiftChanges",[]).append([k,seen["tick"],frozen["tick"]])
                else:
                    raise AssertionError(f"Unable to pause during shift at port {k}")
                buy(get(),*[ (0,2),(2,2),(1,1),(3,1),(2,1) ][k])
                before=get()
                assert before["tick"]==frozen["tick"] and ready(before)
                order=before["voyage"]["contracts"]["serial"]
                assert before["offers"][k]["available"]
                send("Dispatch",instance=key,serial=order,agent=agent,port=k)
                send("Dispatch",expected=400,instance=key,serial=order,agent=agent,port=k)
                send("Speed",value=8)
                wait_for(lambda s:s["threads"][idx]["fulfilled"])
                send("Speed",value=0)
                after=get()
                record=after["voyage"]["contracts"]["past"][0]
                assert record["delivered"] is not None and record["island"]==k and record["agent"]==agent
                assert not record["canceled"]
                w=after["voyage"]["harbors"]["staff"][k]
                assert w["last"]==agent and w["until"]==record["delivered"]+720
                assert w["met"][agent]==before["voyage"]["harbors"]["staff"][k]["met"][agent]+1
                assert after["voyage"]["people"][agent]["xp"]-before["voyage"]["people"][agent]["xp"]==4
                report["letters"].append({"thread":idx,"source":entry["source"],"callback":entry["callback"],"courier":agent,"port":k,"delivered":record["delivered"],"xpGain":4})
            report["tick"]=get()["tick"]
            report["calls"]=get()["cloud"]["stats"]["calls"]
            report["staff"]=get()["voyage"]["harbors"]["staff"]
        run(exe,profile,start)
        def restart():
            send("Load",slot=1,backup=0)
            before=get()
            assert before["tick"]==report["tick"]
            assert before["voyage"]["harbors"]["staff"]==report["staff"]
            assert all(t["fulfilled"] for t in before["threads"])
            for idx in range(6):
                send("Letter",expected=400,instance=before["voyage"]["id"],id=idx,choice=0)
            assert get()["voyage"]["people"]==before["voyage"]["people"]
        run(exe,profile,restart)
        report["replayBlocked"]=True
        (root/"knowledge_base/preview-letters.json").write_text(json.dumps(report,indent=2)+"\n",encoding="utf8")
        print(json.dumps(report))
if __name__=="__main__":
    main()

