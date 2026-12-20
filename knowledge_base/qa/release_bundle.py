"""Validate the shipped ZIPs and extract only QA scripts in private temporary directories."""
from pathlib import Path
import zipfile,tempfile,json,hashlib,subprocess,re,sys
base=Path(__file__).resolve().parent
root=base.parents[1]
name="Soulwild-0.8.5-preview"
def sha(b):return hashlib.sha256(b).hexdigest()
def validate():
    dist=root/"dist"
    proof=json.loads((base.parent/"preview-verification.json").read_bytes())
    rebuild=json.loads((base.parent/"preview-rebuild.json").read_bytes())
    sizes={"":6,"-field-kit":7,"-crossing":8,"-source":rebuild["files"]+1}
    expected={"":proof["archive"],"-source":rebuild["snapshot"],
       "-field-kit":"65e74a969675b82a46de21bf600352d2a290802a8d80eccaec83d4b2f4cc2e1f",
       "-crossing":"83795aea7391b55e5084b7a4e9de10fb2bbe5ddefba287a0d05545b5c347e741"}
    assert proof["version"]=="0.8.5-preview" and expected[""]=="2887dde1d5b5c57497765b99d6da4a14e9bc1fde29dfe26cd75734a049d86a39"
    assert proof["engine"]==rebuild["engine"]=="37a371de11d441526fbe7285fd43410dd45081762b2396c52321841e7ad73414"
    assert rebuild["rebuiltOfflineEvents"]==24 and not rebuild["rebuiltCloudCalls"]
    assert not proof["commercialReleaseApproved"]
    result={}
    for suffix in sizes:
        path=dist/(name+suffix+".zip")
        assert sha(path.read_bytes())==expected[suffix]
        with zipfile.ZipFile(path) as z:
            names=z.namelist()
            assert z.testzip() is None and len(names)==len(set(names))==sizes[suffix]
            for n in names:
                assert not Path(n).is_absolute()
                assert not {".git","saves",".env","runtime",".."}.intersection(Path(n).parts)
                raw=z.read(n)
                assert not re.search(rb"sk-(?:or-)?[a-zA-Z0-9_-]{24,}|-----BEGIN [A-Z ]*PRIVATE KEY-----",raw)
                assert str(Path.home()).encode().lower() not in raw.lower()
            if suffix=="-source":
                manifest=json.loads(z.read("soulwild/snapshot.json"))
                assert manifest["engine"]==proof["engine"] and manifest["playtest"]==expected[""]
                assert len(manifest["files"])==rebuild["files"]
                for file,h in manifest["files"].items():assert sha(z.read("soulwild/"+file))==h
            if not suffix:
                assert sha(z.read(name+"/Engine.exe"))==proof["engine"]
            if suffix in ("-crossing","-field-kit"):
                with tempfile.TemporaryDirectory() as folder:
                    z.extractall(folder)
                    sub="review.py" if suffix=="-field-kit" else "verify.py"
                    raw=subprocess.check_output([sys.executable,"-I","-B",sub],cwd=folder)
                    if suffix=="-crossing":
                        assert b"PASS E07 + four E09 outcomes" in raw
                        receipt=json.loads(z.read("proof.json"))
                        assert receipt["engine"]==proof["engine"] and receipt["script"]==sha((base/"crossing.py").read_bytes())
                    else:
                        d=json.loads(raw)
                        assert len(d["missing"])==24 and not d["releaseApproved"] and not d["activeMinutes"]
        result[path.name]=dict(sha256=expected[suffix],files=sizes[suffix])
    return result
if __name__=="__main__":
    if not __debug__:raise SystemExit("Run without -O")
    result=validate()
    out=base/"release-085.json"
    if "--record" in sys.argv:out.write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
    else:assert json.loads(out.read_bytes())==result
    print("PASS",len(result),"bundles, 5 generated fixtures, 24 unfilled records")

