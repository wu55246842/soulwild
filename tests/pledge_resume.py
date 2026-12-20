"""Use isolated profiles and actual shipped engines. Test both forms of restitution."""
import json
import re
import tempfile
from pathlib import Path
from upgrade import root, current, unpack, run, send, get, sha
from rescue_resume import LostProcess, wait_for
from letters import buy

def sign():
    send("Begin", seed=741, slot=1, difficulty=1, auto=False, expeditions=True)
    key=get()["voyage"]["id"]
    send("Decide", instance=key, revision=0, choice=1, command="pier")
    wait_for(lambda x:x["voyage"]["waiting"] and x["tick"]==95)
    send("Letter", instance=key, id=4, choice=0)
    send("Letter", instance=key, id=4, choice=1, expected=400)
    return key

def finish(key):
    send("Auto", instance=key, value=True)
    send("Speed", value=8)
    return wait_for(lambda x:x["voyage"]["event"]==25)

def main():
    prior=root/"dist/Soulwild-0.7.0-preview.zip"
    assert sha(prior.read_bytes())=="3742bd9b1b4ff65504b4884dd278a27beb6d44da5eb25ddd86d3c5448d686443"
    with tempfile.TemporaryDirectory(prefix="sw-pledges-") as tmp:
        home=Path(tmp)
        old=unpack(prior,home/"old")
        exe=unpack(current,home/"new")
        profile=home/"legacy"
        profile.mkdir()
        result=dict(engine=sha(exe.read_bytes()),previous=sha(old.read_bytes()))
        run(old,profile,sign)
        slot=profile/"check.slot1.json"
        prev=json.loads(slot.read_bytes())
        assert prev["schema"]==7 and "pledges" not in prev["voyage"]
        def load():
            send("Load",slot=1,backup=0)
            return get()["voyage"]
        def migrate():
            v=load()
            assert v["pledges"] is None
            for k in ["letters","history","ports","ledger","guild"]:
                assert v[k]==prev["voyage"][k]
            send("Notify",instance=v["id"],id=4,version=1,expected=400)
        run(exe,profile,migrate)
        upgraded=slot.read_bytes()
        assert json.loads(upgraded)["schema"]==11
        run(old,profile,lambda:send("Load",slot=1,backup=0,expected=400))
        assert slot.read_bytes()==upgraded
        result.update(migration=[7,11],oldWriteBlocked=True)
        profile=home/"extension"
        profile.mkdir()
        slot=profile/"check.slot1.json"
        def start():
            key=sign()
            send("Notify",instance=key,id=4,version=0,expected=400)
            send("Notify",instance=key,id=4,version=1)
            send("Notify",instance=key,id=4,version=1,expected=400)
            send("Notify",instance=key,id=4,version=2,expected=400)
            send("Dispatch",instance=key,serial=0,agent=0,port=0)
            s=get()
            assert s["speed"]==0 and s["threads"][4]["state"]=="notice"
            result["checkpoint"]=s["tick"]
            result["pending"]=s["voyage"]["contracts"]["current"]
            assert result["pending"]["deposit"]==0
            raise LostProcess
        try:run(exe,profile,start)
        except LostProcess:pass
        else:raise AssertionError("Interruption not run")
        def resume():
            v=load()
            assert v["contracts"]["current"]==result["pending"]
            assert v["pledges"]["version"]==2 and v["pledges"]["entries"][4]["notice"]==95
            s=finish(v["id"])
            v=s["voyage"]
            record=v["pledges"]["entries"][4]
            receipt=v["contracts"]["past"][0]
            assert s["threads"][4]["state"]=="extended" and record["order"]==receipt["serial"]==1
            assert record["arrived"]==receipt["delivered"]<record["benefit"]==v["history"][14]["tick"]
            assert v["pledges"]["version"]==4
            result.update(recovered=True,extension=record,receipt=receipt,replayBlocked=True)
        run(exe,profile,resume)
        profile=home/"missed"
        profile.mkdir()
        def make_amends():
            key=sign()
            s=finish(key)
            assert s["threads"][4]["state"]=="missed" and s["offers"][0]["deposit"]==[4,0,0]
            assert s["voyage"]["pledges"]["entries"][4]["missed"]==s["voyage"]["history"][8]["tick"]
            send("Notify",instance=key,id=4,version=2,expected=400)
            for _ in range(5):
                send("Speed",value=3)
                wait_for(lambda x:x["offers"][0]["available"] and x["agents"][0]["hp"]>=30)
                send("Speed",value=0)
                if get()["offers"][0]["available"]:break
            buy(get(),0,2)
            before=get()["voyage"]["ledger"]
            def dispatch(serial):
                send("Dispatch",instance=key,serial=serial,agent=0,port=0)
                v=get()["voyage"]
                assert v["contracts"]["current"]["deposit"]==4
                assert v["ledger"]["gold"]==before["gold"]-4
            dispatch(0)
            send("Recall",instance=key,serial=1)
            send("Recall",instance=key,serial=1,expected=400)
            assert get()["voyage"]["ledger"]==before
            dispatch(1)
            result["depositGold"]=before["gold"]
            raise LostProcess
        try:run(exe,profile,make_amends)
        except LostProcess:pass
        else:raise AssertionError("No interruption during deposit")
        def complete():
            v=load()
            assert v["contracts"]["current"]["deposit"]==4
            send("Speed",value=3)
            wait_for(lambda x:x["threads"][4]["state"]=="repaired")
            send("Speed",value=0)
            s=get()
            v=s["voyage"]
            record=v["pledges"]["entries"][4]
            done,canceled=v["contracts"]["past"]
            assert canceled["canceled"] and canceled["deposit"]==done["deposit"]==4
            assert record["benefit"] is None and record["missed"]<record["arrived"]==done["delivered"]
            assert record["order"]==done["serial"]==2
            assert s["offers"][0]["deposit"]==[0,0,0]
            # Other travelers keep trading during the trip. Reconcile each
            # shared share of wages from the independent transaction log.
            dues=[]
            for i,a in enumerate(s["agents"]):
                assert len(a["log"])<40 or a["log"][-1]["tick"]<=done["origin"]
                for entry in a["log"]:
                    m=re.search(r"入公账 (\d+) 金",entry["text"])
                    if m and entry["tick"]>done["origin"]:
                        dues.append([i,entry["tick"],int(m.group(1))])
            result["dues"]=dues
            assert v["ledger"]["gold"]==result["depositGold"]+done["reward"]+sum(x[2] for x in dues), (v["ledger"]["gold"],result["depositGold"],done,dues)
            result.update(repair=record,repairReceipt=done,refundGold=v["ledger"]["gold"],calls=s["cloud"]["stats"]["calls"])
        run(exe,profile,complete)
        run(exe,profile,lambda:load())
        (root/"knowledge_base/preview-pledges.json").write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
        print("PASS 7 to 11, two forced interruptions, notice, expiry, recall, restitution and gift")
if __name__=="__main__":main()
