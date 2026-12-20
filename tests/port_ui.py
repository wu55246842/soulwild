"""Exercise epilogue and market actions with the actual packaged UI in a DOM stub."""
from upgrade import root,sha,unpack,run,get,send,http,request,origin
from pathlib import Path
import json,os,time,tempfile,subprocess
def main():
    os.environ["TOKIO_WORKER_THREADS"]="1"
    archive=root/"dist/Soulwild-0.8.9-preview.zip"
    assert sha(archive.read_bytes())=="c048e71e6be4d794aeea5aca60a2615049465b2e903378af8ad338c75ebf2bbd"
    files=["port_ui.py","port_ui.cjs","port_receipt.cjs","dom.cjs","upgrade.py"]
    with tempfile.TemporaryDirectory(prefix="sw-port-buttons-") as tmp:
        home=Path(tmp)
        exe=unpack(archive,home/"bin")
        report=dict(archive=sha(archive.read_bytes()),engine=sha(exe.read_bytes()),mode="mock-dom-real-engine",fixtureSurplus=True,
                    scripts={k:sha((root/"tests"/k).read_bytes()) for k in files},runs=[])
        profile=home/"campaign"
        profile.mkdir()
        slot=profile/"check.slot1.json"
        def seed():
            send("Begin",slot=1,seed=741,auto=True,difficulty=1,expeditions=True)
            send("Speed",value=8)
            for _ in range(700):
                s=get()
                if s["voyage"]["event"]==25 and not s["speed"]:return
                time.sleep(.06)
            raise RuntimeError("No ending")
        run(exe,profile,seed)
        fresh=json.loads(slot.read_bytes())
        for a in fresh["agents"]:a["bag"]["gold"]=750
        fresh["voyage"]["warehouse"]=True
        fresh["voyage"]["garden"]=True
        fresh["voyage"]["ledger"].update(gold=600,food=300,herb=100)
        for i,k in enumerate(fresh["voyage"]["ports"]):
            k.update(patients=7 if i==3 else 2)
            k["stock"][0]=55
        for lang,name in [("zh","小满"),("en","小满"),("en","Man")]:
            fresh["agents"][1]["persona"]["name"]=name
            folder=home/(lang+name)
            folder.mkdir()
            (folder/slot.name).write_text(json.dumps(fresh),encoding="utf8")
            def check():
                send("Load",slot=1,backup=0)
                s=get()
                bad=dict(action="HarborService",generation=s["generation"],instance=s["voyage"]["id"],choice=0,revision=0)
                for k,v in [("generation",s["generation"]+1),("instance","other"),("choice",6),("revision",1)]:
                    send(**dict(bad,**{k:v}),expected=400)
                p=folder/slot.name
                digest=sha(p.read_bytes())
                denied=p.with_name(p.name+".pending")
                denied.mkdir()
                try:
                    req=request.Request(origin+"/command",json.dumps(bad).encode(),{"Content-Type":"application/json","Origin":origin})
                    with http.open(req,timeout=5) as resp:assert not json.load(resp)["saved"]
                    assert sha(p.read_bytes())==digest and get()["voyage"]==s["voyage"]
                finally:denied.rmdir()
                data=json.loads(subprocess.check_output(["node","tests/port_ui.cjs",lang,name],cwd=root,timeout=30))
                assert data["lang"]==lang and data["host"]==name
                state=get()
                assert state["voyage"]["surplus"]["focus"]==4 and state["service"]["revision"]==8
                send(**bad,expected=400)
                send(**dict(bad,generation=state["generation"]),expected=400)
                data.update(saveFailure=True,refused=6)
                report["runs"].append(data)
            run(exe,folder,check)
            def reload():
                send("Load",slot=1,backup=0)
                s=get()
                assert s["saved"] and s["fair"]["hometown"]==3 and not s["fair"]["offers"]
                assert len(s["voyage"]["fair"]["invitations"])==5 and not s["cloud"]["stats"]["calls"]
                assert s["voyage"]["surplus"]["focus"]==4 and s["service"]["revision"]==8
                report["runs"][-1]["reload"]=True
                send("Speed",value=8)
                for _ in range(260):
                    if get()["voyage"]["surplus"]["recent"]:break
                    time.sleep(.02)
                send("Speed",value=0)
                s=get()
                h=s["voyage"]["surplus"]
                assert h["days"]==1 and h["recent"][0]["port"]==4
                assert s["voyage"]["guild"]["days"]==0
                report["runs"][-1]["first"]=h["recent"][0]
            run(exe,folder,reload)
            def revisit():
                send("Load",slot=1,backup=0)
                s=get()
                assert s["voyage"]["surplus"]["recent"]==[report["runs"][-1]["first"]]
                assert not s["cloud"]["stats"]["calls"]
                summary=json.loads(subprocess.check_output(["node","tests/port_receipt.cjs",lang],cwd=root,timeout=30))
                assert summary==dict(lang=lang,review=True)
                report["runs"][-1].update(summary)
                send("Auto",instance=s["voyage"]["id"],value=False)
                send("Inherit",instance=s["voyage"]["id"])
                s=get()
                assert s["service"] is None and "surplus" not in s["voyage"]
                assert s["voyage"]["legacy"]["fair"]==3
                report["runs"][-1]["cleanSeason"]=True
            run(exe,folder,revisit)
    (root/"target/port-buttons.json").write_text(json.dumps(report,indent=2)+"\n",encoding="utf8")
    print("PASS", report["runs"])
if __name__=="__main__":
    if not __debug__:raise RuntimeError("Assertions required")
    main()
