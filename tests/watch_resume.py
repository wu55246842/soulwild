"""Shipped engine comparison. Kill one isolated process after a confirmed board move."""
import json, tempfile
from pathlib import Path
from upgrade import root,current,unpack,run,send,get,sha
from rescue_resume import wait_for,LostProcess

def main():
    prior=root/"dist/Soulwild-0.5.0-preview.zip"
    assert sha(prior.read_bytes())=="f2163a94f2feff5affdc4647eeac00919da57c4b0b40d545e54d3673d6988dfd"
    with tempfile.TemporaryDirectory(prefix="sw-watch-") as tmp:
        home=Path(tmp)
        old=unpack(prior,home/"older")
        exe=unpack(current,home/"latest")
        profile=home/"world"
        profile.mkdir()
        result=dict(engine=sha(exe.read_bytes()),previous=sha(old.read_bytes()))
        def arrive(slot):
            send("Begin",seed=741,slot=slot,difficulty=1,auto=False,expeditions=True)
            key=get()["voyage"]["id"]
            send("Decide",instance=key,revision=0,choice=1,command="first")
            send("Speed",value=8)
            wait_for(lambda s:s["voyage"]["waiting"])
            send("Decide",instance=key,revision=1,choice=0,command="second")
            send("Scout",instance=key,id=0,agent=0,detour=False)
            wait_for(lambda s:s["speed"]==0)
            send("Report",instance=key,id=0,answer=0)
            s=wait_for(lambda s:s["voyage"]["waiting"])
            assert s["voyage"]["event"]==3
            send("Decide",instance=key,revision=2,choice=1,command="store")
        def old_start():
            arrive(1)
            wait_for(lambda s:s["voyage"]["waiting"])
        run(old,profile,old_start)
        slot=profile/"check.slot1.json"
        prev=json.loads(slot.read_bytes())
        assert prev["schema"]==5 and "alerts" not in prev["voyage"]
        def load_older():
            send("Load",slot=1,backup=0)
            v=get()["voyage"]
            assert v["alerts"] is None and v["event"]==4
            assert all(v[k]==prev["voyage"][k] for k in ("harbors","ports","ledger","callings","history"))
            send("Direct",expected=400,instance=v["id"],id=0,turn=0,order=25)
        run(exe,profile,load_older)
        after=slot.read_bytes()
        assert json.loads(after)["schema"]==11
        run(old,profile,lambda:send("Load",slot=1,backup=0,expected=400))
        assert slot.read_bytes()==after
        result.update(migration=[5,11],oldWriteBlocked=True)
        run(exe,profile,lambda:arrive(2))
        slot=profile/"check.slot2.json"
        initial=slot.read_bytes()
        before=json.loads(initial)
        assert before["speed"]==0 and before["voyage"]["alerts"][0]["prepared"]
        key=before["voyage"]["id"]
        start=before["tick"]
        origin=before["voyage"]["ports"][0]
        def direct(n,p,ok=True):
            send("Direct",instance=key,id=0,turn=n,order=p,expected=200 if ok else 400)
        def pack():
            send("Load",slot=2,backup=0)
            assert get()["watch"]["left"]==15
            direct(0,26)
            direct(0,26,False)
            direct(1,26,False)
            assert get()["watch"]["left"]==18
            send("Speed",expected=400,value=8)
            direct(1,14,False)
            plan=get()["watch"]["plans"][1]
            assert plan["flags"]&4 and plan["path"][-1]==14
            for n,p in enumerate(plan["path"][:2],1):
                direct(n,p)
                direct(n,p,False)
            assert get()["tick"]==start
            return plan
        def finish(plan):
            assert get()["watch"]["at"]==plan["path"][1]
            for n,p in enumerate(plan["path"][2:],3):direct(n,p)
            direct(3,25,False)
            s=wait_for(lambda s:s["voyage"]["waiting"])
            v=s["voyage"]
            assert v["event"]==4 and v["alerts"][0]["secured"]==plan["flags"]
            return [s["tick"],v,s["agents"]]
        reference=[]
        def clean():reference.extend(finish(pack()))
        run(exe,profile,clean)
        slot.write_bytes(initial)
        def crash():
            result["plan"]=pack()
            raise LostProcess()
        try:run(exe,profile,crash)
        except LostProcess:pass
        restored=json.loads(slot.read_bytes())
        r=restored["voyage"]["alerts"][0]
        assert r["moves"]==[26]+result["plan"]["path"][:2] and r["closed"] is None
        p=restored["voyage"]["ports"][0]
        assert p["spent"][1]==origin["spent"][1]+2 and p["stock"][1]==origin["stock"][1]-2
        def load():
            send("Load",slot=2,backup=0)
            direct(0,26,False)
            direct(1,25,False)
            assert finish(result["plan"])==reference
            result.update(charged=2,pausedAt=reference[0],interruptedAt=start,moves=r["moves"],calls=get()["cloud"]["stats"]["calls"],
                matchesControl=True,replayBlocked=True)
        run(exe,profile,load)
        slot.write_bytes(initial)
        def auto():
            send("Load",slot=2,backup=0)
            direct(0,11)
            send("Auto",instance=key,value=True)
            send("Speed",value=1)
            s=wait_for(lambda x:x["watch"] is None)
            r=s["voyage"]["alerts"][0]
            assert r["moves"][0]==11 and r["automatic"] and r["closed"]==start+20
            result.update(autoDelay=r["closed"]-start,autoPath=r["moves"])
        run(exe,profile,auto)
        (root/"knowledge_base/preview-watch.json").write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
        print(result)
if __name__=="__main__":main()
