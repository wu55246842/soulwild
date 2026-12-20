"""Carry an earned vocation across an actual upgrade, restart and inheritance."""
import json,tempfile
from pathlib import Path
from upgrade import root,current,unpack,run,send,get,sha
from story_options import path,paused

def main():
    prior=root/"dist/Soulwild-0.3.2-preview.zip"
    assert sha(prior.read_bytes())=="47cb7e76c40c0d0a4c7c18189c837b35dc4be2acc7710f05b71e8496132305ef"
    with tempfile.TemporaryDirectory(prefix="sw-craft-") as tmp:
        home=Path(tmp)
        old=unpack(prior,home/"earlier")
        exe=unpack(current,home/"current")
        profile=home/"world"
        profile.mkdir()
        slot=profile/"check.slot1.json"
        report=dict(engine=sha(exe.read_bytes()),previous=sha(old.read_bytes()))
        def earlier():
            send("Begin",seed=741,slot=1,difficulty=1,auto=False,expeditions=True)
            send("Decide",instance=get()["voyage"]["id"],revision=0,command="work",choice=1)
            assert paused()["tick"]==95
        run(old,profile,earlier)
        original=json.loads(slot.read_bytes())
        assert original["schema"]==3 and "callings" not in original["voyage"]
        def migrate():
            send("Load",slot=1,backup=0)
            state=get()
            assert state["milestones"] is None and state["voyage"]["callings"] is None
            assert state["voyage"]["history"]==original["voyage"]["history"]
            assert state["voyage"]["ledger"]==original["voyage"]["ledger"]
        run(exe,profile,migrate)
        migrated=slot.read_bytes()
        assert json.loads(migrated)["schema"]==11
        def reject():
            send("Load",expected=400,slot=1,backup=0)
        run(old,profile,reject)
        assert slot.read_bytes()==migrated
        report["migration"]=[3,11]
        profile=home/"sponsor"
        profile.mkdir()
        party=[dict(name="C",soul="curious",prompt="Explore the ruins"),dict(name="H",soul="kind",prompt="Help at Pine Bay"),dict(name="T",soul="cautious",prompt="Build beacons")]
        def complete():
            send("Begin",expected=400,slot=1,seed=741,auto=False,difficulty=1,expeditions=True,roles=[0,1,6])
            path(1,dict(roles=[0,1,2],personas=party))
            s=get()
            v=s["voyage"]
            assert v["ending"]==2 and v["heir"]==2
            key=v["id"]
            assert s["milestones"][1]["count"]==1,s["milestones"][1]
            assert s["milestones"][2]["count"]>=3
            before=(v["ledger"]["gold"],v["ports"][1]["cash"],v["people"][1]["xp"])
            for i in (1,2):
                for j in range(3):
                    q=6*j if i==1 else 0
                    cmd=dict(instance=key,agent=i,stage=j,choice=int(i==1),sponsor=q>0,quote=q)
                    send("Milestone",expected=400,**dict(cmd,quote=q+1))
                    send("Milestone",**cmd)
                    send("Milestone",expected=400,**cmd)
            s=get()
            v=s["voyage"]
            assert v["ledger"]["gold"]==before[0]-18 and v["ports"][1]["cash"]==before[1]+18
            assert v["people"][1]["xp"]==before[2]+4
            assert v["ports"][1]["clinic"]
            report.update(calls=s["cloud"]["stats"]["calls"],debited=18,credited=18,healer=v["callings"][1]["story"],builder=v["callings"][2]["story"])
        run(exe,profile,complete)
        def restart():
            send("Load",slot=1,backup=0)
            v=get()["voyage"]
            assert v["callings"][1]["story"]==report["healer"]
            send("Milestone",expected=400,instance=v["id"],agent=1,stage=2,choice=1,sponsor=True,quote=12)
            send("Inherit",instance=v["id"])
            send("Inherit",expected=400,instance=v["id"])
            nextv=get()["voyage"]
            assert not any(c["story"] or any(c["evidence"]) for c in nextv["callings"])
            assert [p["xp"] for p in nextv["people"]]==[0,0,2]
            report.update(nextXP=[0,0,2],replayBlocked=True,stalePriceBlocked=True)
        run(exe,profile,restart)
        (root/"knowledge_base/preview-milestones.json").write_text(json.dumps(report,indent=2)+"\n",encoding="utf8")
        print("PASS upgrade 3 to 11, sponsor transfers, pending work, restart and inheritance")
if __name__=="__main__":main()
