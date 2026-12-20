"""Validate a launcher-only revision without changing either frozen snapshot."""
import hashlib,zipfile,json,sys,tempfile,subprocess,os,re
from pathlib import Path
base=Path(__file__).resolve().parent
root=base.parents[1]
name="Soulwild-0.8.5-preview"
dist=root/"dist"
def digest(data):return hashlib.sha256(data).hexdigest()
def check():
    record=json.loads((base/"launcher-085.json").read_bytes())
    path=dist/(name+"-r2-source.zip")
    previous=dist/(name+"-source.zip")
    assert digest(previous.read_bytes())=="ae5a60a42714b32e09690a13c9c4c6956e03e8ae82eb56e3bff06fa84b659131"
    assert digest(path.read_bytes())=="2ce9bb5756ccac6a0586166718ffc38b87a55248faf5c8b52942765c9896fc2d"
    with tempfile.TemporaryDirectory(prefix="sw-launcher-") as d:
        home=Path(d)
        with zipfile.ZipFile(previous) as old,zipfile.ZipFile(path) as new:
            assert new.testzip() is None
            before=json.loads(old.read("soulwild/snapshot.json"))
            after=json.loads(new.read("soulwild/snapshot.json"))
            assert after["revision2"]==record["archive"] and after["engine"]==before["engine"]==record["engine"]
            diff=[k for k,h in after["files"].items() if before["files"].get(k)!=h]
            assert not set(before["files"])-set(after["files"])
            assert not any(k.startswith(("src/","ui/","tests/internal/")) or k.endswith((".cs",".csproj",".lock")) for k in diff)
            for k,h in after["files"].items():
                assert not Path(k).is_absolute() and ".." not in Path(k).parts
                content=new.read("soulwild/"+k)
                assert digest(content)==h
                if k.startswith("desktop/"):
                    target=home/k
                    target.parent.mkdir(exist_ok=True,parents=True)
                    target.write_bytes(content)
            assert set(new.namelist())=={"soulwild/snapshot.json",*("soulwild/"+k for k in after["files"])}
            assert all(after["files"][k]==h for k,h in record["scripts"].items())
        feed=home/"empty-feed"
        feed.mkdir()
        env=dict(os.environ)
        env.pop("OPENROUTER_API_KEY",None)
        subprocess.run(["dotnet","restore","desktop/Soulwild.csproj","--source",str(feed),"--locked-mode","--nologo"],cwd=home,check=True,env=env)
        sys.path.insert(0,str(home/"desktop"))
        from versioned_launcher import publish,inspect
        publish(home,after["version"],home/"published")
        fresh=digest((home/"published/Soulwild.exe").read_bytes())
        for suffix,key in (("-r2","archive"),("-r2-field-kit","kit")):
            archive=dist/(name+suffix+".zip")
            assert digest(archive.read_bytes())==record[key]
            with zipfile.ZipFile(archive) as z:
                assert z.testzip() is None
                for f in z.namelist():
                    raw=z.read(f)
                    assert not re.search(rb"sk-(?:or-)?[a-zA-Z0-9_-]{24,}|-----BEGIN [A-Z ]*PRIVATE KEY-----",raw)
                if key=="kit":
                    assert record["archive"].encode() in z.read("START.md")
                    assert (name+"-r2.zip").encode() in z.read("START.md")
                else:
                    assert len(z.namelist())==6
                    assert digest(z.read(name+"/Soulwild.exe"))==record["launcher"]
                    assert inspect(dist/(name+"-r2")/"Soulwild.exe")==record["versions"]
                    with zipfile.ZipFile(dist/(name+".zip")) as old:
                        assert set(z.namelist())==set(old.namelist())
                        assert sorted(f for f in z.namelist() if z.read(f)==old.read(f))==sorted(record["unchanged"])
        result=dict(changes=diff,gameCodeUnchanged=True,freshLauncher=fresh,launcherMatches=fresh==record["launcher"],
                    source=digest(path.read_bytes()),engine=record["engine"],windows=record["versions"],archive=record["archive"],
                    launcherStarted=False,approved=False)
        print(result)
        (base/"launcher-rebuild-085.json").write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
if __name__=="__main__":
    if not __debug__:raise SystemExit("Run without -O")
    check()
