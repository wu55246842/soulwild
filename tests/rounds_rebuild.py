"""0.8.6 clean source extraction. Re-run both builds and guided journeys from the allow-listed snapshot."""
from pathlib import Path
import tempfile,hashlib,subprocess,sys,json,os,zipfile,struct
root=Path(__file__).resolve().parents[1]
qa=root/"knowledge_base/qa"
stem="Soulwild-0.8.6-preview"
sha=lambda b:hashlib.sha256(b).hexdigest()
read=lambda p:json.loads(p.read_bytes())

def compare_pe(a,b):
    assert len(a)==len(b)
    pe=struct.unpack_from("<I",a,60)[0]
    assert a[pe:pe+4]==b"PE\0\0" and struct.unpack_from("<H",a,pe+24)[0]==0x20b
    time=pe+8
    assert a.count(a[time:time+4])==b.count(b[time:time+4])==2
    offsets=[time,a.rfind(a[time:time+4])]
    assert b.rfind(b[time:time+4])==offsets[1]
    assert a.replace(a[time:time+4],b[time:time+4])==b
    return dict(offsets=offsets,original=int.from_bytes(a[time:time+4],"little"),
        rebuilt=int.from_bytes(b[time:time+4],"little"),equalOutsideTimestampBytes=True)

def main():
    zpath=root/"dist"/(stem+"-source.zip")
    digest=sha(zpath.read_bytes())
    assert digest=="eaf8eb463aaf0cd36cf9d162ac12f1926fd63dba782ed6ad94d53d11624523ee"
    with tempfile.TemporaryDirectory(prefix="sw-source086-") as d:
        folder=Path(d)/"soulwild"
        with zipfile.ZipFile(zpath) as archive:
            assert len(set(archive.namelist()))==84 and archive.testzip() is None
            assert all((Path(d)/n).resolve().is_relative_to(folder) for n in archive.namelist())
            archive.extractall(d)
        base=folder/"knowledge_base/qa/rounds-086"
        proof=read(base/"summary.json")
        inv=read(base/"preview-inventory.json")
        for f,h in {**inv["sourceFiles"],**proof["scripts"]}.items():
            assert sha((folder/f).read_bytes())==h
        for name,h in proof["evidence"].items():assert sha((base/name).read_bytes())==h
        assert not any((folder/n).exists() for n in ("target","runtime","saves","dist","desktop/obj","desktop/bin"))
        env={k:v for k,v in os.environ.items() if not any(s in k.upper() for s in ["TOKEN","KEY","SECRET","SOULWILD","CARGO_TARGET_DIR","RUSTFLAGS"])}
        env.update(RUST_MIN_STACK="33554432",CARGO_BUILD_JOBS="3",
            RUSTFLAGS=f"--remap-path-prefix={folder}=game --remap-path-prefix={Path.home()}=user -C strip=symbols",
            DOTNET_CLI_TELEMETRY_OPTOUT="1",SOULWILD_JOURNEY_REPORT="target/actual.json",SOULWILD_ROUNDS_TEST="1")
        def cmd(*args):
            print("Checking",*args[:2],flush=True)
            result=subprocess.run(args,env=env,cwd=folder,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            if result.returncode:
                print(result.stdout.decode("utf8","replace")[-1600:])
                result.check_returncode()
            return result.stdout
        (folder/"empty-feed").mkdir()
        cmd("cargo","fmt","--check")
        cmd("node","tests/ui.cjs")
        cmd("dotnet","restore","desktop/Soulwild.csproj","--source","empty-feed","--locked-mode","--nologo")
        cmd("dotnet","publish","desktop/Soulwild.csproj","-c","Release","--no-restore","--nologo","-o","target/desktop",
            "-p:Version=0.8.6-preview","-p:IncludeSourceRevisionInInformationalVersion=false")
        cmd("cargo","build","--locked","--release","--offline","--target-dir","target/package")
        cmd("cargo","test","--locked","--release","--offline","--target-dir","target/package","--no-run")
        test_exe,=(folder/"target/package/release/deps").glob("soulwild-*.exe")
        tests=[]
        for threads in (1,4,None,None,None):
            args=[test_exe]+(["--test-threads",str(threads)] if threads else [])
            res=subprocess.run(args,cwd=folder,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            log=res.stdout.decode("utf8","replace")
            passed="83 passed; 0 failed; 2 ignored" in log and not res.returncode
            row=dict(threads=threads or "default",exit=res.returncode,passed=passed)
            if not passed:row.update(last=log.splitlines()[-12:])
            tests.append(row)
            print("Test runner",row,flush=True)
        launcher=folder/"target/desktop/Soulwild.exe"
        engine=folder/"target/package/release/soulwild.exe"
        originals=read(root/"dist"/stem/"manifest.json")["files"]
        new={k:sha(v.read_bytes()) for k,v in {"Engine.exe":engine,"Soulwild.exe":launcher}.items()}
        timestamps=compare_pe((root/"dist"/stem/"Engine.exe").read_bytes(),engine.read_bytes())
        sys.path.insert(0,str(folder/"desktop"))
        from versioned_launcher import inspect
        assert inspect(launcher)==["0.8.6-preview","0.8.6.0"]
        cmd("node","tests/desktop-engine.cjs",engine)
        cmd("node","tests/journey.cjs",engine)
        actual=read(folder/"target/actual.json")
        verify=read(base/"preview-journey.json")
        assert len(actual["runs"])==2 and actual["engine"]==new["Engine.exe"]
        for a,b in zip(actual["runs"],verify["runs"]):
            for k in ("lang","slot","events","ending","rounds","surveys","rescues","prints","tactics","apiCalls"):
                assert a[k]==b[k],(k,a[k],b[k])
        assert not any((folder/"saves").glob("*"))
        record=dict(script=sha(Path(__file__).read_bytes()),snapshot=digest,sourceFiles=len(inv["sourceFiles"]),
            actual=new,identical={k:new[k]==originals[k] for k in new},versions=inspect(launcher),
            tests=tests,comparison=timestamps,previousRun="0xc0000374 during parallel cargo test",
            desktopEngine=True,startedLauncher=False,windowsCleanMachine=False,
            runs=[{k:x[k] for k in ("lang","tick","ending","events","apiCalls")} for x in actual["runs"]],
            matchedVisits=12,offlineCaches=True,approved=False)
        (qa/"rebuild-086.json").write_text(json.dumps(record,indent=2)+"\n",encoding="utf8")
        print(record)
        assert all(r["passed"] for r in tests)
if __name__=="__main__":
    if not __debug__:raise SystemExit("Assertions required")
    main()
