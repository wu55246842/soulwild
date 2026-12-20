"""Read-only audit using only the delivered 0.8.9 archives."""
from pathlib import Path
import hashlib,io,os,subprocess,sys,tempfile,zipfile,json
DIST=Path(__file__).resolve().parents[1]/"dist"
TITLE="Soulwild-0.8.9-preview"
PINS={
    TITLE+".zip":"c048e71e6be4d794aeea5aca60a2615049465b2e903378af8ad338c75ebf2bbd",
    TITLE+"-source.zip":"7bfd3bb5a8c48be0511905f806b09280c28a24da0b2aa17fbd921499f252dc02",
    TITLE+"-qa.zip":"1dff2d906a52fd581f57cca0ff8e17966d83aa4b603e445a52a885ff50dd5730",
    TITLE+"-field-kit.zip":"3ea6632dcf1af0ba9a9d931bb57ae3b7c0e03f7500b295442b03b7f312d155fd"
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
    with tempfile.TemporaryDirectory(prefix="sw-archive-089-") as folder:
        work=Path(folder).resolve()
        project=work/"soulwild"
        dist=project/"dist"
        dist.mkdir(parents=True)
        for name,pin in PINS.items():
            raw=(DIST/name).read_bytes()
            if hashlib.sha256(raw).hexdigest()!=pin:raise ValueError("Archive changed: "+name)
            with (dist/name).open("xb") as f:f.write(raw)
            if name==TITLE+"-source.zip":unpack(raw,work,121)
            if name==TITLE+".zip":unpack(raw,dist,6)
        safe={k:v for k,v in os.environ.items() if not any(s in k.upper() for s in
              ("KEY","TOKEN","SECRET","SOULWILD","PYTHON","PASSWORD"))}
        for args in (["desktop/port_package.py","--verify"],["tests/port_bundle.py"],["tests/field_089.py"],):
            subprocess.run([sys.executable,"-B","-E",*args],cwd=project,env=safe,check=True,timeout=90)
        receipt=json.loads((project/"knowledge_base/qa/port-bundles-089.json").read_bytes())
        assert {k:v["files"] for k,v in receipt.items()}=={"field":8,"source":121,"qa":21}
        print("PASS 4 pinned files / 3 independent package checks / no game launched")
if __name__=="__main__":audit()
