"""Offline regression of the compiled manager with a disposable test profile and real desktop engines."""
import tempfile, sys, json, os, subprocess, uuid, shutil, time, datetime
from pathlib import Path
import build, package as p
from package import CURRENT, PRIOR
sys.path.insert(0,str(p.ROOT/"tests"))
import desktop_update as desktop
def exercise(package):
    p.require(__debug__,"Run without -O")
    code="sw-portable-"+uuid.uuid4().hex
    with tempfile.TemporaryDirectory(prefix="sw-test-build-") as work:
        base=Path(work)
        old=base/"Old.exe"
        build.build(old,PRIOR)
        if package is None:
            package=base/"New.exe"
            build.build(package,CURRENT)
        else:
            assert package==build.OUTPUT
            assert package.read_bytes().count((p.DIST/("Soulwild-"+CURRENT+".zip")).read_bytes())==1
        root=Path(tempfile.gettempdir())/code
        root.mkdir()
        marker=root/".qa"
        marker.write_text(code)
        app=root/"Programs/Soulwild Preview"
        live=app/"Game"
        saves=root/"Soulwild/saves"
        backups=root/"Soulwild/Backups"
        events={}
        def cmd(step,action,exe=package,blocked=False):
            env={k:v for k,v in os.environ.items() if not any(x in k for x in ["KEY","TOKEN","SECRET"])}
            r=subprocess.run([exe,"--isolated",code,action],creationflags=subprocess.CREATE_NO_WINDOW,env=env,cwd=base,timeout=60)
            assert r.returncode==(9 if blocked else 0),(step,r.returncode)
            events[step]="refused" if blocked else "ok"
            print(step,events[step],flush=True)
        def check(tag):
            assert (live/"Soulwild.build").read_text()==tag
            assert sorted(f.name for f in live.iterdir())==sorted([*p.FILES,"Soulwild.build"])
            for name,data in p.payload(tag).items():assert (live/name).read_bytes()==data
        def begin(call):
            for i in range(1,4):
                call("Begin",slot=i,seed=740+i,auto=False,difficulty=i-1,expeditions=True)
                v=call()["voyage"]
                call("Trade",instance=v["id"],person=0,port=0,order=0,quote=v["ports"][0]["quote"][0],good=0)
                assert call()["voyage"]["supplies"]==1
            cmd("runningGame","install",blocked=True)
        def validate(call,edit=False,changed=False):
            for i in range(1,4):
                call("Load",slot=i,backup=0)
                s=call()
                assert s["slot"]==i and s["tick"]==0 and s["seed"]==740+i
                ref=refs[i]
                assert s["voyage"]==ref["voyage"] and s["agents"][1:]==ref["agents"][1:]
                a=s["agents"][0]
                if changed:assert a["revision"]==ref["agents"][0]["revision"]+1 and a["persona"]["name"]==f"Test{i}"
                else:assert a==ref["agents"][0]
                if edit:
                    call("Edit",index=0,generation=s["generation"],revision=a["revision"],persona=dict(a["persona"],name=f"Test{i}"))
                    call()
        try:
            cmd("emptyBackup","backup",blocked=True)
            cmd("oldInstall","install",old)
            check(PRIOR)
            desktop.run(live,root,begin)
            read=lambda i:json.loads((saves/f"world.slot{i}.json").read_bytes())
            refs={i:read(i) for i in range(1,4)}
            assert all(s["schema"]==10 for s in refs.values())
            before=desktop.digest_saves(root)
            cmd("interruptBeforeCommit","fail",blocked=True)
            check(PRIOR)
            assert desktop.digest_saves(root)==before
            snapshot,=backups.iterdir()
            cmd("upgrade","install")
            check(CURRENT)
            assert desktop.digest_saves(root)==before
            cmd("verify","check")
            import ctypes
            k=ctypes.WinDLL("kernel32")
            k.CreateMutexW.restype=ctypes.c_void_p
            mutex=ctypes.c_void_p(k.CreateMutexW(None,True,r"Local\SoulwildGame"))
            assert mutex.value
            try:cmd("launcherBusy","remove",blocked=True)
            finally:
                k.ReleaseMutex(mutex)
                k.CloseHandle(mutex)
            check(CURRENT)
            cmd("downgrade","install",old,True)
            check(CURRENT)
            desktop.run(live,root,lambda c:validate(c,edit=True))
            assert all(read(i)["schema"]==11 for i in refs)
            after=desktop.digest_saves(root)
            (live/"PLAY.txt").unlink()
            cmd("missingDetected","check",blocked=True)
            cmd("repair","install")
            check(CURRENT)
            (live/"ThirdParty.txt").write_bytes(b"truncated")
            cmd("modifiedDetected","check",blocked=True)
            cmd("replaceCorrupt","install")
            check(CURRENT)
            assert any((d/"ThirdParty.txt").read_bytes()==b"truncated" for d in app.glob(".kept-*") if (d/"ThirdParty.txt").exists())
            assert desktop.digest_saves(root)==after
            extra=live/"Keep.me"
            extra.write_bytes(b"unowned")
            cmd("unexpectedFileUpdate","install",blocked=True)
            cmd("unexpectedFileRemoval","remove",blocked=True)
            assert extra.read_bytes()==b"unowned"
            extra.rename(base/"Keep.me")
            previous=set(backups.iterdir())
            cmd("manualBackup","backup")
            new,=set(backups.iterdir())-previous
            assert set(f.name for f in new.iterdir())==set(after)|{"SHA256.txt","Version.txt"}
            tamper=backups/"20201010-101010-00000000"
            shutil.copytree(new,tamper)
            (tamper/"world.slot1.json").write_bytes(b"broken")
            cmd("corruptBackup","restore-"+tamper.name,blocked=True)
            cmd("pathRejected","restore-..",blocked=True)
            assert desktop.digest_saves(root)==after
            (saves/"other-game.txt").write_bytes(b"keep")
            cmd("unknownSaveFile","restore-"+snapshot.name,blocked=True)
            assert (saves/"other-game.txt").read_bytes()==b"keep"
            (saves/"other-game.txt").rename(base/"other-game.txt")
            cmd("rollbackSaves","restore-"+snapshot.name)
            assert desktop.digest_saves(root)==before
            cmd("removeForRollback","remove")
            assert not live.exists() and desktop.digest_saves(root)==before
            cmd("oldReinstall","install",old)
            check(PRIOR)
            desktop.run(live,root,validate)
            cmd("newReinstall","install")
            cmd("returnSaves","restore-"+new.name)
            assert desktop.digest_saves(root)==after
            desktop.run(live,root,lambda c:validate(c,changed=True))
            last=desktop.digest_saves(root)
            cmd("remove","remove")
            assert not live.exists() and desktop.digest_saves(root)==last and new.exists()
            cmd("fresh","install")
            check(CURRENT)
            desktop.run(live,root,lambda c:validate(c,changed=True))
            cmd("finalCleanup","remove")
            assert not live.exists()
            return dict(timeUTC=datetime.datetime.now(datetime.timezone.utc).isoformat(),version=CURRENT,
                sha256=p.SHA(package.read_bytes()),bytes=package.stat().st_size,archives=p.ARCHIVES,
                scripts={s.name:p.SHA(s.read_bytes()) for s in build.HERE.iterdir() if s.suffix in (".cs",".py")},
                events=events,slots=3,schemas=[10,11],starts=5,desktopEngine=True,uiTested=False,
                realProfile=False,modelCalls=0,releaseApproved=False,original=before,updated=after)
        finally:
            if root.parent==Path(tempfile.gettempdir()) and root.name==code and marker.read_text()==code:
                for _ in range(20):
                    try:
                        if root.exists():shutil.rmtree(root)
                        for f in [old,base/"New.exe"]:f.unlink(missing_ok=True)
                        break
                    except PermissionError:time.sleep(.2)
if __name__=="__main__":
    dest=build.OUTPUT if build.OUTPUT.exists() else None
    report=exercise(dest)
    if dest:
        record=p.ROOT/"knowledge_base/qa/manager-085.json"
        if not record.exists():record.write_text(json.dumps(report,indent=2)+"\n",encoding="utf8")
        else:assert json.loads(record.read_bytes())["sha256"]==report["sha256"]
    print(report["sha256"])
