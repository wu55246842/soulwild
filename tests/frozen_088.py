"""Read-only audit using only the delivered 0.8.8 archives."""
from pathlib import Path
import hashlib,io,os,subprocess,sys,tempfile,zipfile,json
DIST=Path(__file__).resolve().parents[1]/"dist"
TITLE="Soulwild-0.8.8-preview"
PINS={
    TITLE+".zip":"dcbda821b7c0f8ff37991516f74e39c87c683e8e19ff1426203c96e0c733cfc7",
    TITLE+"-source.zip":"b84f876fb49e650e275896c742715af4ce4445dc9a214b609d19e05c817aa19d",
    TITLE+"-qa.zip":"114cbed9b2a8e33f88a9134752f0e0369809e442d3a259637d56cd6b9a12b8ee",
    TITLE+"-field-kit.zip":"e6ceef382e2cba646ab9e1a87279dfaf88cc900c02d413099bb66f7e3cea2350"
}
def unpack(data,base,count):
    with zipfile.ZipFile(io.BytesIO(data)) as z:
        assert len(z.namelist())==len(set(z.namelist()))==count and z.testzip() is None
        for n in z.namelist():
            out=(base/n).resolve()
            assert out.is_relative_to(base) and "\\" not in n and ":" not in n
            content=z.read(n)
            out.parent.mkdir(parents=True,exist_ok=True)
            if out.exists():assert out.read_bytes()==content,n
            else:
                with out.open("xb") as f:f.write(content)
def audit():
    if not __debug__:raise RuntimeError("Assertions are required")
    with tempfile.TemporaryDirectory(prefix="sw-archive-088-") as folder:
        work=Path(folder).resolve()
        project=work/"soulwild"
        dist=project/"dist"
        dist.mkdir(parents=True)
        for name,pin in PINS.items():
            raw=(DIST/name).read_bytes()
            if hashlib.sha256(raw).hexdigest()!=pin:raise ValueError("Archive changed: "+name)
            with (dist/name).open("xb") as f:f.write(raw)
            if name==TITLE+"-source.zip":unpack(raw,work,120)
            if name==TITLE+".zip":unpack(raw,dist,6)
        safe={k:v for k,v in os.environ.items() if not any(s in k.upper() for s in
              ("KEY","TOKEN","SECRET","SOULWILD","PYTHON","PASSWORD"))}
        for args in (["desktop/fair_package.py","--verify"],["tests/fair_bundle.py"],["tests/field_088.py"],):
            subprocess.run([sys.executable,"-B","-E",*args],cwd=project,env=safe,check=True,timeout=90)
        receipt=json.loads((project/"knowledge_base/qa/fair-bundles-088.json").read_bytes())
        assert {k:v["files"] for k,v in receipt.items()}=={"field":8,"source":120,"qa":21}
        print("PASS 4 pinned files / 3 independent package checks / no game launched")
if __name__=="__main__":audit()
