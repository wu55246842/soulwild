"""Package only the reviewed auxiliary fixtures, source and results. All data is local."""
from pathlib import Path
import hashlib,json,subprocess,sys,os,tempfile,re,zipfile
from frozen_087_r2 import PINS,TITLE,unpack,DIST
root=DIST.parent
qa=root/"knowledge_base/qa"
sha=lambda b:hashlib.sha256(b).hexdigest()
def main():
    if not __debug__:raise RuntimeError("Assertions required")
    frozen=DIST/(TITLE+"-checks.zip")
    if frozen.exists() and sha(frozen.read_bytes())!="c7f6c6692ce3df36440d051dded5de05bdfd0f5922262d0a4ef313ddfe3131f6":
        raise ValueError("Frozen supplement differs")
    entries={}
    for parent,files in [
        ("tests",["ag01_probe.rs","ag01_probe.py","portable_save.py","guard_content.py","story_options.py","letters.py",
                  "upgrade.py","guard_update.py","frozen_087_r2.py","guard_evidence.py"]),
        ("knowledge_base",["35-evidence.md"]),
        ("knowledge_base/qa",["content-087-r2.json","ag01-087-r2.json","portable-087-r2.json","review-087-r2.json",
            "release_087.py","test_release_087.py","endurance_review.py","test_review.py","rounds_review.py","test_rounds_review.py"])]:
        for f in files:
            key=parent+"/"+f
            source=root/key
            if f.startswith("ag01_") and (root/"probes"/f).is_file():source=root/"probes"/f
            if frozen.exists():
                with zipfile.ZipFile(frozen) as pin:value=pin.read("soulwild/"+key)
            else:value=source.read_bytes()
            assert not re.search(rb"sk-(?:or-)?[a-zA-Z0-9_-]{24,}",value)
            for p in (root,Path.home()):
                assert str(p).encode() not in value and str(p).encode("utf-16-le") not in value
            entries["soulwild/"+key]=value
    summary=json.loads((qa/"review-087-r2.json").read_bytes())
    assert not summary["releaseApproved"] and not summary["field"]["observations"]["observed"]
    doc=DIST/(TITLE+"-checks.zip")
    with tempfile.TemporaryDirectory(prefix="sw-review-") as tmp:
        work=Path(tmp).resolve()
        project=work/"soulwild"
        dist=project/"dist"
        dist.mkdir(parents=True)
        for n,digest in PINS.items():
            raw=(DIST/n).read_bytes()
            assert sha(raw)==digest
            (dist/n).write_bytes(raw)
            if n.endswith("-source.zip"):unpack(raw,work,103)
        stage=work/doc.name
        if not doc.exists():
            with zipfile.ZipFile(stage,"x",zipfile.ZIP_DEFLATED) as z:
                for k,v in sorted(entries.items()):z.writestr(k,v)
        archive=doc if doc.exists() else stage
        with zipfile.ZipFile(archive) as z:
            assert z.namelist()==sorted(entries)
            assert all(z.read(k)==v for k,v in entries.items())
        unpack(archive.read_bytes(),work,len(entries))
        env={k:v for k,v in os.environ.items() if not any(s in k.upper() for s in ("KEY","SECRET","PASSWORD","TOKEN","SOULWILD","PYTHON"))}
        def run(name,*args):
            return subprocess.run([sys.executable,"-B","-E","knowledge_base/qa/"+name+".py",*args],
                capture_output=True,env=env,cwd=project,timeout=15)
        for n in ("test_release_087","test_review","test_rounds_review"):
            result=run(n)
            assert result.returncode==0,result.stderr
        check=run("release_087","--require-release")
        assert check.returncode==2,check.stderr
        assert json.loads(check.stdout)==summary
        if not doc.exists():
            with doc.open("xb") as f:f.write(stage.read_bytes())
        receipt={"archive":sha(doc.read_bytes()),"files":len(entries),"required":PINS,"releaseApproved":False}
        saved=qa/"checks-087-r2.json"
        if not saved.exists():saved.write_text(json.dumps(receipt,indent=2)+"\n",encoding="utf8")
        assert json.loads(saved.read_bytes())==receipt
        print("PASS",len(entries),"supplement files, 23 reader tests, 4 pinned inputs, release blocked as expected",receipt["archive"])
if __name__=="__main__":main()
