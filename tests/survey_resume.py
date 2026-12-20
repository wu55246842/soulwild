"""Schema 9 migration, lamp travel and a restored impression using isolated release engines."""
from pathlib import Path
import json,tempfile
from upgrade import root,current,run,get,send,unpack,sha
from rescue_resume import wait_for,LostProcess
from wish_recovery import reply

def main():
    old_bundle=root/"dist/Soulwild-0.8.3-preview.zip"
    assert sha(old_bundle.read_bytes())=="bf428a28e43e66190ce079987668772d5a5814da8b2c504a88637470d0adb1b8"
    with tempfile.TemporaryDirectory(prefix="sw-print-") as tmp:
        base=Path(tmp)
        a=unpack(old_bundle,base/"old")
        b=unpack(current,base/"new")
        profile=base/"profile"
        profile.mkdir()
        slot=profile/"check.slot1.json"
        summary=dict(previous=sha(a.read_bytes()),engine=sha(b.read_bytes()),script=sha(Path(__file__).read_bytes()),migration=[9,11],refused=0,faults=[])
        def frozen():
            s=get()
            assert not s["speed"] and not s["cloud"]["stats"]["calls"]
            return (s["tick"],s["agents"],s["voyage"],slot.read_bytes())
        def reject(payload):
            before=frozen()
            send(**payload,expected=400)
            assert frozen()==before
            summary["refused"]+=1
        def fault(payload):
            before=frozen()
            temp=slot.with_name(slot.name+".pending")
            temp.mkdir()
            try:
                assert not reply(payload)["saved"] and frozen()==before
            finally:temp.rmdir()
            summary["faults"].append(payload["action"])
        def start():
            send("Begin",slot=1,auto=False,seed=741,difficulty=1,expeditions=True)
            key=get()["voyage"]["id"]
            send("Decide",instance=key,command="survey-prep",revision=0,choice=1)
            wait_for(lambda x:x["voyage"]["event"]==2 and x["voyage"]["waiting"])
            send("Decide",instance=key,command="survey-promise",revision=1,choice=0)
            assert get()["field"]["mission"]["agent"] is None
        run(a,profile,start)
        before=json.loads(slot.read_bytes())
        key=before["voyage"]["id"]
        assert before["schema"]==9 and "strategy" not in before["voyage"]["journal"]
        context=dict(instance=key,id=0)
        def load():
            send("Load",slot=1,backup=0)
            return get()
        def depart():
            s=load()
            assert s["voyage"]==before["voyage"] and s["field"]["strategy"]["priority"]==0
            policy=dict(action="SurveyPolicy",**context,generation=s["generation"],revision=0,priority=2,lamps=True)
            reject(dict(policy,priority=3))
            reject(dict(policy,generation=s["generation"]+1))
            fault(policy)
            send(**policy)
            reject(policy)
            s=get()
            i=max(range(3),key=lambda n:s["field"]["estimates"][n]["detour"]-s["field"]["estimates"][n]["lit_detour"])
            expected=s["field"]["estimates"][i]
            assert expected["detour"]>expected["lit_detour"]
            cmd=dict(action="Scout",**context,generation=s["generation"],agent=i,detour=True,lamp=True,revision=1)
            reject(cmd)
            v=s["voyage"]
            price,port=min((p["quote"][2]+4+3*int(not p["route"])-2*int(v["people"][i]["xp"]>=5),n)
                for n,p in enumerate(v["ports"]) if p["stock"][2])
            send("Trade",instance=key,port=port,good=6,person=i,quote=price,order=v["supplies"])
            assert get()["voyage"]["people"][i]["lamp"]==3
            reject(dict(cmd,revision=0))
            fault(cmd)
            send(**cmd)
            send("Speed",value=0)
            snap=get()
            summary.update(actor=i,depart=snap["field"]["mission"]["departure"],checkpoint=snap["tick"])
            assert summary["depart"]["expected"]==s["tick"]+expected["lit_detour"]
            assert snap["voyage"]["people"][i]["lamp"]==2 and not snap["field"]["mission"]["arrived"]
            reject(cmd)
            raise LostProcess()
        def interrupt(test):
            try:run(b,profile,test)
            except LostProcess:return
            raise AssertionError("No interruption")
        interrupt(depart)
        upgraded=slot.read_bytes()
        assert json.loads(upgraded)["schema"]==11
        run(a,profile,lambda:send("Load",slot=1,backup=0,expected=400))
        assert slot.read_bytes()==upgraded
        summary.update(oldWriteBlocked=True)
        def recover():
            s=load()
            assert s["tick"]==summary["checkpoint"] and s["voyage"]["people"][summary["actor"]]["lamp"]==2
            send("Speed",value=8)
            s=wait_for(lambda x:x["field"]["mission"]["arrived"] is not None)
            m=s["field"]["mission"]
            assert m["via"] and m["arrived"]==summary["depart"]["expected"]
            summary.update(via=m["via"],arrived=m["arrived"])
            r=dict(action="RestorePrint",**context,generation=s["generation"],revision=0,op=1,cell=2)
            reject(dict(r,cell=25))
            reject(dict(r,op=6))
            fault(r)
            send(**r)
            reject(r)
            send(**dict(r,revision=1,cell=7))
            assert get()["field"]["mission"]["rubbing"]["revision"]==2
            raise LostProcess()
        interrupt(recover)
        def solve():
            s=load()
            assert s["field"]["mission"]["rubbing"]["revision"]==2
            i=summary["actor"]
            def rewards():
                s=get()
                p=s["voyage"]["people"][i]
                return [p["rope"],p["xp"],s["agents"][i]["bag"]["renown"]]
            old=rewards()
            cmd=dict(action="RestorePrint",**context,generation=s["generation"],cell=0,op=5,revision=2)
            send(**cmd)
            reject(cmd)
            assert rewards()==old
            for j,c in enumerate([10,11,12,13,14,17,22]):
                send(**dict(cmd,op=1,cell=c,revision=3+j))
            check=dict(cmd,revision=10)
            fault(check)
            send(**check)
            reject(check)
            reject(dict(check,revision=11))
            new=rewards()
            assert [x-y for x,y in zip(new,old)]==[1,1,3]
            s=load()
            assert rewards()==new
            reject(dict(check,revision=11,generation=s["generation"]))
            summary.update(old=old,new=new,solved=s["field"]["mission"]["rubbing"],calls=s["cloud"]["stats"]["calls"])
            send("Report",**context,answer=0)
            send("RestorePrint",expected=400,**context,generation=s["generation"],op=5,cell=0,revision=11)
            assert get()["voyage"]["journal"]["missions"][0]["rubbing"]["solved"]
        run(b,profile,solve)
        (root/"knowledge_base/preview-survey-resume.json").write_text(json.dumps(summary,indent=2)+"\n",encoding="utf8")
        print("PASS schema 9 to 11, access failures, two interruptions and print reward",summary["refused"])
if __name__=="__main__":main()
