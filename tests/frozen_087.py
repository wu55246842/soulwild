"""Read-only audit using only the delivered 0.8.7 archives."""
from pathlib import Path
import hashlib,io,os,subprocess,sys,tempfile,zipfile,json
DIST=Path(__file__).resolve().parents[1]/"dist"
TITLE="Soulwild-0.8.7-preview"
PINS={
    TITLE+".zip":"b53145ac0358e30498ed620f27cf052c44494e70d60ef47656b26dab79db1afb",
    TITLE+"-source.zip":"e895c55d63a916fe7a2a63153214471c18ac46b7dc3a0805a30bf91d377b8b41",
    TITLE+"-qa.zip":"3cb4cd3e1f033e33de7feafa243db082611f57bfb0a2c68b266dab4f4c1d0ef5",
    TITLE+"-field-kit.zip":"f50a7b6d875a6c3b9b878673ba70fdd469fa7e2fce9c1a2723090cd91b8bace1"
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
            if name==TITLE+"-source.zip":unpack(raw,work,97)
            if name==TITLE+".zip":unpack(raw,dist,6)
        safe={k:v for k,v in os.environ.items() if not any(s in k.upper() for s in
              ("KEY","TOKEN","SECRET","SOULWILD","PYTHON","PASSWORD"))}
        for args in (["desktop/post_package.py","--verify"],["tests/post_bundle.py"],):
            subprocess.run([sys.executable,"-B","-E",*args],cwd=project,env=safe,check=True,timeout=90)
        receipt=json.loads((project/"knowledge_base/qa/post-bundles-087.json").read_bytes())
        assert {k:v["files"] for k,v in receipt.items()}=={"field":8,"source":97,"qa":13}
        print("PASS 4 pinned files / 2 independent package checks / no game launched")
if __name__=="__main__":audit()
