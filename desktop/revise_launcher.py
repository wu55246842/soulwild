"""Apply only the 0.8.5 Windows file-version fix. Never alter frozen archives."""
import hashlib,json,re,zipfile,subprocess,tempfile,sys
from pathlib import Path
from versioned_launcher import publish,inspect
root=Path(__file__).resolve().parents[1]
dist=root/"dist"
name="Soulwild-0.8.5-preview"
prefix=name+"/"
revised=name+"-r2"
def sha(data):return hashlib.sha256(data).hexdigest()
def read(suffix,expected):
    archive=dist/(name+suffix+".zip")
    assert sha(archive.read_bytes())==expected
    with zipfile.ZipFile(archive) as z:
        assert z.testzip() is None
        return {n:z.read(n) for n in z.namelist()}
def save(suffix,files):
    archive=dist/(revised+suffix+".zip")
    for n,raw in files.items():
        assert not Path(n).is_absolute() and ".." not in Path(n).parts
        assert not re.search(rb"sk-(?:or-)?[a-zA-Z0-9_-]{24,}|-----BEGIN [A-Z ]*PRIVATE KEY-----",raw)
        assert all(str(p).encode(enc) not in raw for p in (root,Path.home()) for enc in ("utf8","utf-16-le"))
    if not archive.exists():
        with zipfile.ZipFile(archive,"x",zipfile.ZIP_DEFLATED) as z:
            for n,raw in files.items():z.writestr(n,raw)
    with zipfile.ZipFile(archive) as z:
        assert z.testzip() is None and sorted(files)==sorted(z.namelist())
        for n,raw in files.items():assert z.read(n)==raw,n
    return sha(archive.read_bytes())
def main():
    game=read("","2887dde1d5b5c57497765b99d6da4a14e9bc1fde29dfe26cd75734a049d86a39")
    original=game.copy()
    kit=read("-field-kit","65e74a969675b82a46de21bf600352d2a290802a8d80eccaec83d4b2f4cc2e1f")
    data=json.loads(game[prefix+"manifest.json"])
    assert all(sha(game[prefix+f])==h for f,h in data["files"].items())
    dst=dist/revised
    dst.mkdir(exist_ok=True)
    target=root/"target/launcher085r2"
    if not (dist/(revised+".zip")).exists() and not (target/"Soulwild.exe").exists():
        publish(root,data["version"],target)
    if (dist/(revised+".zip")).exists():
        with zipfile.ZipFile(dist/(revised+".zip")) as z:launcher=z.read(prefix+"Soulwild.exe")
    else:launcher=(target/"Soulwild.exe").read_bytes()
    assert launcher!=original[prefix+"Soulwild.exe"]
    game[prefix+"Soulwild.exe"]=launcher
    data["files"]["Soulwild.exe"]=sha(launcher)
    data["revision"]=2
    data["launcherVersion"]=data["version"]
    game[prefix+"manifest.json"]=json.dumps(data,indent=2).encode()
    unchanged=[n for n in game if game[n]==original[n]]
    assert len(unchanged)==4 and prefix+"Engine.exe" in unchanged
    for n,b in game.items():
        out=dst/Path(n).name
        if not out.exists():
            with out.open("xb") as f:f.write(b)
        assert out.read_bytes()==b
    assert len(list(dst.iterdir()))==6
    version=inspect(dst/"Soulwild.exe")
    assert version==["0.8.5-preview","0.8.5.0"]
    digest=save("",game)
    kit["START.md"]=kit["START.md"].replace(b"2887dde1d5b5c57497765b99d6da4a14e9bc1fde29dfe26cd75734a049d86a39",digest.encode()).replace((name+".zip").encode(),(revised+".zip").encode())
    assert digest.encode() in kit["START.md"] and (revised+".zip").encode() in kit["START.md"]
    kit_digest=save("-field-kit",kit)
    subprocess.run(["node","tests/desktop-engine.cjs",dst/"Engine.exe"],cwd=root,check=True)
    with tempfile.TemporaryDirectory() as tmp:
        with zipfile.ZipFile(dist/(revised+"-field-kit.zip")) as z:z.extractall(tmp)
        d=json.loads(subprocess.check_output([sys.executable,"-I","-B","review.py"],cwd=tmp))
        assert len(d["missing"])==24 and not d["releaseApproved"]
    summary=dict(archive=digest,kit=kit_digest,versions=version,launcher=sha(launcher),engine=data["files"]["Engine.exe"],
        original="2887dde1d5b5c57497765b99d6da4a14e9bc1fde29dfe26cd75734a049d86a39",unchanged=unchanged,launcherTested=False,engineRetested=True,shippedSource=data["source"],
        scripts={p:sha((root/p).read_bytes()) for p in ["desktop/package.py","desktop/revise_launcher.py","desktop/versioned_launcher.py","tests/snapshot.py","tests/rebuild.py"]})
    (root/"knowledge_base/qa/launcher-085.json").write_text(json.dumps(summary,indent=2)+"\n",encoding="utf8")
    print(digest,kit_digest)
if __name__=="__main__":
    if not __debug__:raise SystemExit("Run without -O")
    main()
