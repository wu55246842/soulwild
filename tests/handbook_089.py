"""Package versioned editable articles, offline reader and paired traces without profiles or logs."""
from pathlib import Path
from frozen_089 import PINS,DIST,TITLE,unpack
import zipfile,hashlib,os,re,tempfile,subprocess,sys,json
root=DIST.parent
kb=root/"knowledge_base"
sha=lambda raw:hashlib.sha256(raw).hexdigest()
def main():
    if not __debug__:raise SystemExit("Use assertions")
    dest=DIST/(TITLE+"-knowledge.zip")
    receipt=kb/"qa/handbook-089.json"
    pins=dict(PINS)
    pins[TITLE+"-checks.zip"]=json.loads((kb/"qa/checks-089.json").read_bytes())["archive"]
    for k,v in pins.items():assert sha((DIST/k).read_bytes())==v
    base=["README.md","index.html","build.py","music-sampler.wav","scene-sheet.png","routes.html","routes-088.html","routes-089.html","playtest.html"]
    base+=[k+"/playtest.html" for k in ["field-086","field-087-r2","field-088","field-089"]]
    base+=["qa/"+n+"-089.json" for n in ("checks","review","port-bundles","personas")]
    pages=sorted(f.name for f in kb.glob("[0-9][0-9]-*.md"))
    assert len(pages)==37
    entries={"knowledge_base/"+n:(kb/n).read_bytes() for n in pages+base}
    for n in ("personas_089.py","personas.py","upgrade.py","traces.py","trace-ui-089.cjs","routes.tpl","handbook_089.py","frozen_089.py"):
        entries["tests/"+n]=(root/"tests"/n).read_bytes()
    for path,data in entries.items():
        assert not re.search(rb"sk-(?:or-)?[a-zA-Z0-9_-]{24,}",data),path
        for loc in [root,Path.home()]:
            assert all(str(loc).encode(enc) not in data for enc in ["utf8","utf-16-le"]),path
    with tempfile.TemporaryDirectory(prefix="sw-reader-") as tmp:
        work=Path(tmp).resolve()
        stage=work/dest.name
        if not dest.exists():
            with zipfile.ZipFile(stage,"x",zipfile.ZIP_DEFLATED) as z:
                for n,data in sorted(entries.items()):z.writestr(n,data)
        raw=(dest if dest.exists() else stage).read_bytes()
        folder=work/"reader"
        unpack(raw,folder,len(entries))
        assert all((folder/n).read_bytes()==data for n,data in entries.items())
        (folder/"dist").mkdir()
        (folder/"dist"/(TITLE+".zip")).write_bytes((DIST/(TITLE+".zip")).read_bytes())
        safe={k:v for k,v in os.environ.items() if not any(w in k.upper() for w in ("KEY","SECRET","PASSWORD","TOKEN","SOULWILD","PYTHON"))}
        for cmd in [["knowledge_base/build.py","--check"],["tests/personas_089.py"]]:
            subprocess.run([sys.executable,"-B","-E",*cmd],check=True,cwd=folder,env=safe,timeout=45)
        if not dest.exists():
            with dest.open("xb") as f:f.write(raw)
    result={"pins":pins,"files":len(entries),"digest":sha(raw),"articles":38,"traces":6}
    if not receipt.exists():receipt.write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
    assert json.loads(receipt.read_bytes())==result
    print("PASS",dest.name,len(entries),sha(raw))
if __name__=="__main__":main()
