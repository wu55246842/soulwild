"""Exercise epilogue and market actions with the actual packaged UI in a DOM stub."""
from upgrade import root,sha,unpack,run,get,send
from pathlib import Path
import json,os,time,tempfile,subprocess
def main():
    os.environ["TOKIO_WORKER_THREADS"]="1"
    archive=root/"dist/Soulwild-0.8.8-preview.zip"
    assert sha(archive.read_bytes())=="dcbda821b7c0f8ff37991516f74e39c87c683e8e19ff1426203c96e0c733cfc7"
    files=["fair_ui.py","fair_ui.cjs","dom.cjs","upgrade.py"]
    with tempfile.TemporaryDirectory(prefix="sw-fair-buttons-") as tmp:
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
                data=json.loads(subprocess.check_output(["node","tests/fair_ui.cjs",lang,name],cwd=root,timeout=30))
                assert data["lang"]==lang and data["host"]==name
                report["runs"].append(data)
            run(exe,folder,check)
            def reload():
                send("Load",slot=1,backup=0)
                s=get()
                assert s["saved"] and s["fair"]["hometown"]==3 and not s["fair"]["offers"]
                assert len(s["voyage"]["fair"]["invitations"])==5 and not s["cloud"]["stats"]["calls"]
                report["runs"][-1]["reload"]=True
            run(exe,folder,reload)
    (root/"target/fair-buttons.json").write_text(json.dumps(report,indent=2)+"\n",encoding="utf8")
    print("PASS", report["runs"])
if __name__=="__main__":
    if not __debug__:raise RuntimeError("Assertions required")
    main()
