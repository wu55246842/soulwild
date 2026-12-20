"""Read-only audit using only the delivered 0.8.6 archives and two historical payloads."""
from pathlib import Path
import hashlib,io,os,subprocess,sys,tempfile,zipfile,json
DIST=Path(__file__).resolve().parents[1]/"dist"
TITLE="Soulwild-0.8.6-preview"
PINS={
    TITLE+".zip":"5a71b5cb1eafe52ee3948a7778ab5f20b5ed2e1a9a21b76ae94775cd05b179e0",
    TITLE+"-source.zip":"eaf8eb463aaf0cd36cf9d162ac12f1926fd63dba782ed6ad94d53d11624523ee",
    TITLE+"-qa.zip":"da036985fe82026f81d57b856f0ef110c2140e3aeff38fcfe196fddc4e8b3492",
    TITLE+"-field-kit.zip":"93a512ad13f4285ed15de529460559e8c92964420432537ba364f27f847152a4",
    TITLE+"-manager.exe":"82d2f64417e7d9153043bc3d71e66b121cebbc1e8d56f56d22833baa30569569",
    TITLE+"-manager-evidence.zip":"3e93c1e8a8d754ade679a78dbb89fe0abefbe107c04f9e8acdc9c35090bf6ae3",
    "Soulwild-0.8.5-preview-r2.zip":"247f15660fa8bd5b0c5201f26af48e81849378546887b6106bda48352fbc75ab",
    "Soulwild-0.8.5-preview-r2-manager.exe":"0b2af8ba76cad860e58e269511148fe7be5e95a1d538176c19e83bcee2ec5cd5",
    "Soulwild-0.8.4-preview.zip":"79fb8be59f55455e71290be7295de72105cac49ad0a8a2e0b2359588e7e61e6b"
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
    with tempfile.TemporaryDirectory(prefix="sw-archive-086-") as folder:
        work=Path(folder).resolve()
        project=work/"soulwild"
        dist=project/"dist"
        dist.mkdir(parents=True)
        for name,pin in PINS.items():
            raw=(DIST/name).read_bytes()
            if hashlib.sha256(raw).hexdigest()!=pin:raise ValueError("Archive changed: "+name)
            with (dist/name).open("xb") as f:f.write(raw)
            if name==TITLE+"-source.zip":unpack(raw,work,84)
            if name==TITLE+"-manager-evidence.zip":unpack(raw,project,11)
            if name==TITLE+".zip":unpack(raw,dist,6)
        safe={k:v for k,v in os.environ.items() if not any(s in k.upper() for s in
              ("KEY","TOKEN","SECRET","SOULWILD","PYTHON","PASSWORD"))}
        for args in (["desktop/rounds_package.py","--verify"],["tests/rounds_bundle.py"],["installer/rounds/evidence.py"]):
            subprocess.run([sys.executable,"-B","-E",*args],cwd=project,env=safe,check=True,timeout=90)
        receipt=json.loads((project/"knowledge_base/qa/rounds-bundles-086.json").read_bytes())
        assert {k:v["files"] for k,v in receipt.items()}=={"field":7,"source":84,"qa":10}
        print("PASS 9 pinned files / 3 independent package checks / no game launched")
if __name__=="__main__":audit()
