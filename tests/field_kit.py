"""Pack only unfilled forms. Synthetic examples are tested exclusively in temporary directories."""
import csv,hashlib,json,sys,tempfile,zipfile
from pathlib import Path
from playtest import score
kb=Path(__file__).resolve().parents[1]/"knowledge_base"
kit=kb/"field-kit"
sys.path.insert(0,str(kit))
from review import summarize

def inspect():
    report=summarize(kit)
    assert len(report["missing"])==24 and not report["partial"] and not report["failed"]
    assert not report["releaseApproved"] and not report["activeMinutes"]
    with (kb/"playtest-template.csv").open(encoding="utf-8-sig",newline="") as f:
        assert not score(list(csv.DictReader(f)))["observed"]
    with tempfile.TemporaryDirectory() as tmp:
        folder=Path(tmp)
        for name in ("devices","display","sessions"):
            file=name+".csv"
            with (kit/file).open(encoding="utf8",newline="") as f:
                rows=list(csv.DictReader(f))
            if name=="devices":
                rows[0].update(save="FAIL",defect="synthetic",evidence="synthetic")
            if name=="display":rows[0].update(map="PASS")
            if name=="sessions":
                rows[0].update(device="A",start_version="fixture",seed="0",chapter1_minutes="1",
                    chapter2_minutes="2",chapter3_minutes="3",idle_minutes="0",interruptions_minutes="1",
                    ending="synthetic",evidence="fixture")
                rows[1].update(device="A",chapter1_minutes="NaN")
            with (folder/file).open("w",encoding="utf8",newline="") as f:
                w=csv.DictWriter(f,fieldnames=list(rows[0]))
                w.writeheader()
                w.writerows(rows)
        result=summarize(folder)
        assert result["failed"]==["A"] and result["activeMinutes"]==[6]
        assert result["partial"]==["V01","P02"] and not result["releaseApproved"]
    print("PASS blank device, display and session templates. No human results.")

def package():
    folder=kb.parent/"dist"
    name="Soulwild-0.8.5-preview"
    sha=lambda data:hashlib.sha256(data).hexdigest()
    start=(kit/"START.md").read_text(encoding="utf8")
    info=json.loads((folder/name/"manifest.json").read_bytes())
    assert sha((folder/(name+".zip")).read_bytes()) in start and info["files"]["Engine.exe"] in start
    files=[kb/"playtest-template.csv",kb/"playtest.html",*[kit/n for n in
        ("START.md","devices.csv","display.csv","sessions.csv","review.py")]]
    target=folder/(name+"-field-kit.zip")
    if not target.exists():
        with zipfile.ZipFile(target,"x",zipfile.ZIP_DEFLATED) as z:
            for p in files:z.write(p,p.name)
    with zipfile.ZipFile(target) as z:
        assert z.testzip() is None and sorted(z.namelist())==sorted(p.name for p in files)
        assert all(p.read_bytes()==z.read(p.name) for p in files)
    print(target.name,sha(target.read_bytes()))
if __name__=="__main__":
    inspect()
    if "--pack" in sys.argv:package()
