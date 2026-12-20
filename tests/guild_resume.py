"""Actual 0.6 migration and opt-in spending across a forced test-engine interruption."""
import json,tempfile
from pathlib import Path
from upgrade import root,current,unpack,run,send,get,sha
from rescue_resume import LostProcess,wait_for

def main():
    prior=root/"dist/Soulwild-0.6.0-preview.zip"
    assert sha(prior.read_bytes())=="639e593e8d49a1672db18d700bda98955d003efc675c3f8c047ebc9515ccbd7c"
    with tempfile.TemporaryDirectory(prefix="sw-guild-") as tmp:
        home=Path(tmp)
        old=unpack(prior,home/"old")
        exe=unpack(current,home/"latest")
        profile=home/"profile"
        profile.mkdir()
        result=dict(engine=sha(exe.read_bytes()),previous=sha(old.read_bytes()))
        def play():
            send("Begin",seed=741,slot=1,difficulty=1,auto=True,expeditions=True)
            s=get()
            send("Subscribe",expected=400,instance=s["voyage"]["id"],day=0,revision=0,choice=1)
            send("Speed",value=8)
            s=wait_for(lambda x:x["voyage"]["ending"] is not None)
            assert s["speed"]==0 and len(s["voyage"]["alerts"])==5
        run(old,profile,play)
        slot=profile/"check.slot1.json"
        prev=json.loads(slot.read_bytes())
        assert prev["schema"]==6 and "guild" not in prev["voyage"]
        def upgrade():
            send("Load",slot=1,backup=0)
            s=get()
            v=s["voyage"]
            assert s["guild"] is None and v["guild"] is None
            for name in ("alerts","harbors","callings","history","ledger","ports"):
                assert v[name]==prev["voyage"][name]
            send("Subscribe",expected=400,instance=v["id"],revision=0,day=s["tick"]//360,choice=1)
        run(exe,profile,upgrade)
        migrated=slot.read_bytes()
        assert json.loads(migrated)["schema"]==11
        run(old,profile,lambda:send("Load",slot=1,backup=0,expected=400))
        assert slot.read_bytes()==migrated
        result.update(migration=[6,11],oldWriteBlocked=True)
        profile=home/"fresh"
        profile.mkdir()
        slot=profile/"check.slot1.json"
        def subscribe(s,rev,port,expected=200,offset=0):
            send("Subscribe",instance=s["voyage"]["id"],revision=rev,choice=port,day=s["tick"]//360+offset,expected=expected)
        def interrupt():
            play()
            s=get()
            g=s["voyage"]["guild"]
            assert g["days"]==g["revision"]==0 and g["focus"] is None
            assert s["guild"]["reserve"]==[90,24,12,48,48,48]
            subscribe(s,0,5,400)
            subscribe(s,0,1,400,-1)
            subscribe(s,0,1)
            subscribe(s,0,1,400)
            subscribe(s,1,1,400)
            send("Speed",value=8)
            wait_for(lambda x:x["voyage"]["guild"]["first"]==1)
            send("Speed",value=0)
            s=get()
            result.update(checkpoint=s["tick"],before=s["voyage"]["guild"])
            assert s["voyage"]["ports"][1]["clinic"]
            raise LostProcess()
        try:run(exe,profile,interrupt)
        except LostProcess:pass
        assert json.loads(slot.read_bytes())["voyage"]["guild"]==result["before"]
        def restart():
            send("Load",slot=1,backup=0)
            s=get()
            assert s["speed"]==0 and s["tick"]==result["checkpoint"] and s["voyage"]["guild"]==result["before"]
            subscribe(s,0,4,400)
            subscribe(s,1,5)
            paused=get()["voyage"]["guild"]
            send("Speed",value=8)
            wait_for(lambda x:x["tick"]>s["tick"]+370)
            send("Speed",value=0)
            s=get()
            assert s["voyage"]["guild"]==paused
            subscribe(s,2,4)
            send("Speed",value=8)
            wait_for(lambda x:x["voyage"]["guild"]["funding"][4]>=240 and x["voyage"]["guild"]["days"]>=9)
            send("Speed",value=0)
            s=get()
            g=s["voyage"]["guild"]
            assert g["first"]==1 and g["revision"]==3 and len(g["recent"])==7
            assert len({r["tick"] for r in g["recent"]})==7
            send("Inherit",instance=s["voyage"]["id"])
            new=get()
            inherited=new["voyage"]
            assert inherited["legacy"]["patron"]==1 and inherited["ports"][1]["trust"]>=5
            assert inherited["guild"]["focus"] is None and not inherited["guild"]["days"]
            result.update(after=g,newSeason=inherited["legacy"]["season"],patron=1,pausedAcrossDay=True,
                replayBlocked=True,calls=new["cloud"]["stats"]["calls"],recovered=True)
        run(exe,profile,restart)
        (root/"knowledge_base/preview-guild.json").write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
        print("PASS 6 to 11, legacy opt-out, interruption, pause across day, switch and inheritance",result["checkpoint"])
if __name__=="__main__":main()
