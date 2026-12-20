"""Exercise only disposable, marked profiles. Never launch a window or use Windows Installer."""
import datetime,json,os,shutil,subprocess,sys,tempfile,time,uuid
from pathlib import Path
from build import HERE,OUTPUT,p,build
sys.path.insert(0,str(p.ROOT/"tests"))
import desktop_update as desktop
from upgrade import run,get,send
from rescue_resume import wait_for

prior=p.DIST/("Soulwild-"+p.PRIOR+"-manager.exe")
report=p.ROOT/"knowledge_base/qa/manager-086.json"
files=["installer/rounds/"+n for n in ("Manager.cs","build.py","test_manager.py")]+[
       "installer/package.py","tests/upgrade.py","tests/rescue_resume.py","tests/desktop_update.py"]
def measure():
    return {f:p.SHA((p.ROOT/f).read_bytes()) for f in files}

def play(exe,base,slot,version):
    base.mkdir()
    def journey():
        send("Begin",seed=740+slot,slot=slot,difficulty=slot-1,auto=True,expeditions=True)
        send("Speed",value=8)
        v=wait_for(lambda x:x["voyage"]["ending"] is not None)["voyage"]
        assert len(v["history"])==24
        send("Inherit",instance=v["id"])
        assert get()["voyage"]["legacy"] is not None
    # --test-world also creates an empty saves/ beside its own executable.
    worker=base/"Engine.exe"
    shutil.copyfile(exe,worker)
    assert worker.read_bytes()==exe.read_bytes()
    run(worker,base,journey)
    archive,=base.glob(f"check.slot{slot}.season-*.json")
    original=json.loads(archive.read_bytes())
    assert original["schema"]==version and original["voyage"]["ending"] is not None
    assert len(original["voyage"]["history"])==24
    return archive

def exercise(package,root,base):
    code=root.name
    live=root/"Programs/Soulwild Preview/Game"
    saves=root/"Soulwild/saves"
    backups=root/"Soulwild/Backups"
    journal=saves.parent/"restore.pending"
    result=dict(version=p.CURRENT,archives=p.ARCHIVES,sha256=p.SHA(package.read_bytes()),bytes=package.stat().st_size,
                scripts=measure(),priorManager=p.SHA(prior.read_bytes()),events={},models=0,desktopStarts=0,
                approved=False,realProfile=False,ui=False,systemInstaller=False,simulatedInterruptions=[])
    assert result["priorManager"]=="0b2af8ba76cad860e58e269511148fe7be5e95a1d538176c19e83bcee2ec5cd5"
    assert package.read_bytes().count((p.DIST/("Soulwild-"+p.CURRENT+".zip")).read_bytes())==1
    def op(step,action,refuse=False,exe=package):
        assert step not in result["events"]
        env={k:v for k,v in os.environ.items() if not any(x in k for x in ("KEY","TOKEN","SECRET"))}
        env["LOCALAPPDATA"]=str(root)
        r=subprocess.run([exe,"--isolated",code,action],cwd=base,env=env,creationflags=subprocess.CREATE_NO_WINDOW,timeout=75,capture_output=True)
        assert r.returncode==(9 if refuse else 0),(step,r.returncode,r.stderr[:220],list(digest()) if saves.exists() else [])
        result["events"][step]="refused" if refuse else "ok"
        print(step,result["events"][step],flush=True)
    def verify(tag):
        assert (live/"Soulwild.build").read_text()==tag
        for name,raw in p.payload(tag).items():assert (live/name).read_bytes()==raw
    def digest():return desktop.digest_saves(root)
    def snapshot(step):
        before=set(backups.iterdir()) if backups.exists() else set()
        op(step,"backup")
        folder,=set(backups.iterdir())-before
        assert {f.name:p.SHA(f.read_bytes()) for f in folder.iterdir() if f.name.startswith("world.")}==digest()
        return folder
    def start(callback):
        desktop.run(live,root,callback)
        result["desktopStarts"]+=1
    def check(call):
        for i in (1,2,3):
            data=json.loads((saves/f"world.slot{i}.json").read_bytes())
            call("Load",slot=i,backup=0)
            state=call()
            assert state["slot"]==i and state["tick"]==data["tick"] and state["voyage"]==data["voyage"]
    def seed(call):
        for i in (2,3):
            call("Begin",slot=i,seed=740+i,difficulty=i-1,auto=False,expeditions=True)
        op("busy","backup",True)
    op("empty","backup",True)
    op("oldInstall","install",exe=prior)
    verify(p.PRIOR)
    def stage(slot,version):
        scratch=base/str(slot)
        archive=play(live/"Engine.exe",scratch,slot,version)
        for f in scratch.glob(f"check.slot{slot}.*"):
            dest=saves/("world"+f.name[5:])
            if dest.exists():dest.rename(base/("prior-"+dest.name))
            shutil.copyfile(f,dest)
        return saves/("world"+archive.name[5:])
    saves.mkdir(parents=True)
    oldArchive=stage(1,11)
    start(seed)
    assert all(json.loads((saves/f"world.slot{i}.json").read_bytes())["schema"]==11 for i in (1,2,3))
    original=snapshot("oldSeasons")
    result["original"]=digest()
    pending=saves/"world.slot2.json.pending"
    pending.write_bytes(b"unfinished")
    op("pendingStopsUpdate","install",True)
    op("pendingStopsBackup","backup",True)
    verify(p.PRIOR)
    assert pending.read_bytes()==b"unfinished"
    pending.rename(base/"pending")
    op("interruptedUpgrade","fail",True)
    verify(p.PRIOR)
    assert digest()==result["original"]
    op("upgrade","install")
    verify(p.CURRENT)
    assert digest()==result["original"]
    for folder in backups.iterdir():
        assert (folder/oldArchive.name).read_bytes()==oldArchive.read_bytes()
    op("legacyDowngrade","install",True,prior)
    op("verify","check")
    start(check)
    assert all(json.loads((saves/f"world.slot{i}.json").read_bytes())["schema"]==12 for i in (1,2,3))
    newArchive=stage(2,12)
    start(check)
    preserved=saves/"world.slot3.preserved-7890123456789012345"
    preserved.write_bytes(b"preserved test data")
    updated=snapshot("twoSeasons")
    result["updated"]=digest()
    assert len(list(updated.glob("*.season-*.json")))==2
    bad=backups/"20261212-121212-abcdef12"
    shutil.copytree(updated,bad)
    (bad/newArchive.name).write_bytes(b"damaged")
    op("corruptSeason","restore-"+bad.name,True)
    (bad/newArchive.name).unlink()
    op("missingSeason","restore-"+bad.name,True)
    op("invalidName","restore-..",True)
    extra=saves/"world.slot4.season-01234.json"
    extra.write_bytes(b"preserve")
    op("unknownSave","restore-"+original.name,True)
    assert extra.read_bytes()==b"preserve"
    extra.rename(base/"unknown")
    assert digest()==result["updated"]
    for stageName in ("ready","gap","done"):
        op(stageName+"Interruption",stageName+"-"+original.name,True)
        assert journal.exists() and saves.exists()==(stageName!="gap")
        result["simulatedInterruptions"].append(stageName)
        op(stageName+"Busy","install",True)
        op(stageName+"BusyRestore","restore-"+updated.name,True)
        if stageName=="gap":
            retained=saves.parent/("saves.before-"+journal.read_text().splitlines()[0])
            change=retained/newArchive.name
            good=change.read_bytes()
            change.write_bytes(b"changed")
            op("changedOriginal","recover",True)
            assert not saves.exists() and change.read_bytes()==b"changed" and journal.exists()
            change.write_bytes(good)
        if stageName=="done":
            stale=saves/"world.slot3.json"
            data=stale.read_bytes()
            stale.write_bytes(b"other progress")
            op("changedAfterSwap","recover",True)
            assert stale.read_bytes()==b"other progress" and journal.exists()
            stale.write_bytes(data)
        op(stageName+"Recovery","recover")
        assert not journal.exists() and digest()==result["original" if stageName=="done" else "updated"]
    op("noRepeat","recover",True)
    op("switchBack","restore-"+updated.name)
    assert digest()==result["updated"]
    op("rollback","restore-"+original.name)
    assert digest()==result["original"]
    op("uninstall","remove")
    assert not live.exists() and digest()==result["original"]
    op("oldReturn","install",exe=prior)
    verify(p.PRIOR)
    start(check)
    op("reinstall","install")
    op("newReturn","restore-"+updated.name)
    assert digest()==result["updated"]
    op("removeKeepSaves","remove")
    assert not live.exists() and digest()==result["updated"]
    journal.write_text("invalid")
    op("brokenRecord","recover",True)
    op("brokenRecordLocksRestore","restore-"+original.name,True)
    assert journal.read_text()=="invalid" and digest()==result["updated"]
    journal.rename(base/"broken-record")
    saves.rename(base/"detached-saves")
    op("noProfileStop","gap-"+original.name,True)
    op("noProfileResume","recover")
    assert not journal.exists() and not saves.exists()
    saves.mkdir()
    op("emptyProfileStop","gap-"+original.name,True)
    op("emptyProfileResume","recover")
    assert saves.is_dir() and not digest() and not journal.exists()
    op("zipRollback","restore-"+original.name)
    assert digest()==result["original"]
    op("zipRestore","restore-"+updated.name)
    assert digest()==result["updated"]
    op("fresh","install")
    start(check)
    (live/"PLAY.txt").rename(base/"PLAY.txt")
    beforeRepair=digest()
    op("missingFile","check",True)
    op("repair","install")
    verify(p.CURRENT)
    assert digest()==beforeRepair
    unexpected=live/"another-game.txt"
    unexpected.write_bytes(b"keep")
    op("unknownFileRepair","install",True)
    op("unknownFileRemove","remove",True)
    assert unexpected.read_bytes()==b"keep"
    unexpected.rename(base/"another-game.txt")
    assert newArchive.read_bytes()==(updated/newArchive.name).read_bytes()
    assert oldArchive.read_bytes()==(updated/oldArchive.name).read_bytes()
    assert preserved.read_bytes()==b"preserved test data"
    op("final","remove")
    assert not live.exists() and preserved.exists()
    result["timeUTC"]=datetime.datetime.now(datetime.timezone.utc).isoformat()
    return result

def main():
    p.require(__debug__,"Assertions required")
    with tempfile.TemporaryDirectory(prefix="sw-rounds-manager-") as d:
        base=Path(d)
        package=OUTPUT
        if not package.exists():
            package=base/"Candidate.exe"
            build(package,p.CURRENT)
        code="sw-portable-"+uuid.uuid4().hex
        root=Path(tempfile.gettempdir())/code
        root.mkdir()
        marker=root/".qa"
        marker.write_text(code)
        try:
            result=exercise(package,root,base)
            if package==OUTPUT:
                if report.exists():
                    earlier=json.loads(report.read_bytes())
                    for field in ("sha256","scripts","events","archives","priorManager","desktopStarts","simulatedInterruptions"):
                        assert earlier[field]==result[field]
                else:
                    with report.open("x",encoding="utf8") as f:json.dump(result,f,indent=2)
            print("PASS",result["sha256"],len(result["events"]))
        finally:
            if root.parent==Path(tempfile.gettempdir()) and root.name==code and marker.read_text()==code:
                for i in range(20):
                    try:
                        if root.exists():shutil.rmtree(root)
                        if package.parent==base:package.unlink(missing_ok=True)
                        break
                    except PermissionError:
                        if i==19:raise
                        time.sleep(.2)
if __name__=="__main__":main()
