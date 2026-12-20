"""Read-only audit using only the delivered 0.8.7 archives."""
from pathlib import Path
import hashlib,io,os,subprocess,sys,tempfile,zipfile,json
DIST=Path(__file__).resolve().parents[1]/"dist"
TITLE="Soulwild-0.8.7-preview.r2"
PINS={
    TITLE+".zip":"9ca368d7286e987c424308591b89fe7e931bc3ed71451a8fab45f5e69f7ec312",
    TITLE+"-source.zip":"8aada32781bee85c9387e0391b71d675e11400678674f36629b364c1ee3c5b68",
    TITLE+"-qa.zip":"9d40ae14bfeb5842ed5d9b71496f2e85ab8c83512f61d59e0e14e23549c2ef8c",
    TITLE+"-field-kit.zip":"7b4068ba4efe9b495dd0ae86da708215987727e22f4be0cdb36ed1cd658a7133"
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
    with tempfile.TemporaryDirectory(prefix="sw-archive-087-") as folder:
        work=Path(folder).resolve()
        project=work/"soulwild"
        dist=project/"dist"
        dist.mkdir(parents=True)
        for name,pin in PINS.items():
            raw=(DIST/name).read_bytes()
            if hashlib.sha256(raw).hexdigest()!=pin:raise ValueError("Archive changed: "+name)
            with (dist/name).open("xb") as f:f.write(raw)
            if name==TITLE+"-source.zip":unpack(raw,work,103)
            if name==TITLE+".zip":unpack(raw,dist,6)
        safe={k:v for k,v in os.environ.items() if not any(s in k.upper() for s in
              ("KEY","TOKEN","SECRET","SOULWILD","PYTHON","PASSWORD"))}
        for args in (["desktop/guard_package.py","--verify"],["tests/guard_bundle.py"],["tests/field_087_r2.py"],):
            subprocess.run([sys.executable,"-B","-E",*args],cwd=project,env=safe,check=True,timeout=90)
        receipt=json.loads((project/"knowledge_base/qa/post-bundles-087-r2.json").read_bytes())
        assert {k:v["files"] for k,v in receipt.items()}=={"field":8,"source":103,"qa":14}
        print("PASS 4 pinned files / 3 independent package checks / no game launched")
if __name__=="__main__":audit()
