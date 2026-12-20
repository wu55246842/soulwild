"""Create and independently verify companion files for 0.8.6. No player profiles or logs."""
from pathlib import Path
import csv,io,json,hashlib,subprocess,sys,zipfile,tempfile,re
root=Path(__file__).resolve().parents[1]
kb=root/"knowledge_base"
qa=kb/"qa/rounds-086"
game="Soulwild-0.8.6-preview"
dist=root/"dist"
def read(p):return json.loads(p.read_bytes())
def sha(b):return hashlib.sha256(b).hexdigest()
def bundle(suffix,entries):
    path=dist/(game+suffix+".zip")
    for name,data in entries.items():
        assert not Path(name).is_absolute() and ".." not in Path(name).parts
        assert Path(name).suffix.lower() in {".md",".html",".py",".cjs",".css",".rs",".csv",".txt",".json",".cs",".js",".lock",".csproj",".toml",""}
        assert not re.search(rb"sk-(?:or-)?[a-zA-Z0-9_-]{24,}",data)
        for loc in (root,Path.home()):
            assert str(loc).encode() not in data and str(loc).encode("utf-16-le") not in data
    if not path.exists():
        with zipfile.ZipFile(path,"x",zipfile.ZIP_DEFLATED) as z:
            for name,data in sorted(entries.items()):z.writestr(name,data)
    with zipfile.ZipFile(path) as z:
        assert z.testzip() is None and z.namelist()==sorted(entries)
        assert all(z.read(k)==data for k,data in entries.items())
    return dict(sha256=sha(path.read_bytes()),files=len(entries))

def main():
    proof=read(qa/"summary.json")
    assert sha((dist/(game+".zip")).read_bytes())==proof["archive"]
    assert sha((dist/game/"Engine.exe").read_bytes())==proof["audit"]["engine"]
    inv=read(qa/"preview-inventory.json")
    result={}
    kit={p:(kb/"field-kit"/p).read_bytes() for p in ["devices.csv","display.csv","sessions.csv","review.py","START.md"]}
    kit.update({p:(kb/p).read_bytes() for p in ["playtest.html","playtest-template.csv"]})
    prompt=kit["START.md"].decode("utf8").replace("0.8.5","0.8.6").replace(
        "2887dde1d5b5c57497765b99d6da4a14e9bc1fde29dfe26cd75734a049d86a39",proof["archive"]).replace(
        "37a371de11d441526fbe7285fd43410dd45081762b2396c52321841e7ad73414",proof["audit"]["engine"])
    assert proof["archive"] in prompt and proof["audit"]["engine"] in prompt
    prompt+="\n\n## 巡诊专项复查\n\n在独立试玩结束后单独进行。保留格式 11 的原版备份，不要在旧游戏里打开格式 12 的新档。三个章节分别访问 E02、E10、E19。排班前切换港口和建议，确认物资未扣。首班安排搭棚，读档以后再安排另一人。核对诊所、余药、来信港、同人回访和下一季礼物。另试一次跳过。把显示、键盘、语言或存档问题分别写入 display.csv 中的 rounds、rounds_reload、rounds_legacy。未测项留空。\n"
    kit["START.md"]=prompt.encode("utf8")
    rows=list(csv.reader(io.StringIO(kit["display.csv"].decode("utf-8-sig"))))
    at=rows[0].index("three_chapters")
    for i,row in enumerate(rows):row[at:at]=["rounds","rounds_reload","rounds_legacy"] if i==0 else [""]*3
    stream=io.StringIO()
    csv.writer(stream).writerows(rows)
    kit["display.csv"]=stream.getvalue().encode("utf-8-sig")
    result["field"]=bundle("-field-kit",kit)
    with tempfile.TemporaryDirectory() as t:
        for k,v in kit.items():(Path(t)/k).write_bytes(v)
        check=lambda:json.loads(subprocess.check_output([sys.executable,"-I","-B","review.py"],cwd=t))
        empty=check()
        assert len(empty["missing"])==24 and not empty["releaseApproved"] and not empty["completedSessions"]
        rows[1][at]="FAIL"
        with (Path(t)/"display.csv").open("w",newline="",encoding="utf8") as fp:csv.writer(fp).writerows(rows)
        assert check()["failed"]==["V01"]
    evidence={"knowledge_base/qa/rounds-086/"+f:(qa/f).read_bytes() for f in [*proof["evidence"],"summary.json"]}
    for k,v in proof["evidence"].items():assert sha((qa/k).read_bytes())==v
    for name,expected in (inv["sourceFiles"]|proof["scripts"]).items():assert sha((root/name).read_bytes())==expected
    source={f:(root/f).read_bytes() for f in [*inv["sourceFiles"],*proof["scripts"],"LICENSE",
            "tests/endurance.cjs","tests/rounds_bundle.py","knowledge_base/qa/endurance_review.py","knowledge_base/qa/test_review.py",
            "knowledge_base/preview-expeditions.json","knowledge_base/32-rounds.md"]}
    source.update(evidence)
    for k in ["devices.csv","display.csv","sessions.csv","review.py","START.md"]:
        source["knowledge_base/field-kit/"+k]=(kb/"field-kit"/k).read_bytes()
    for k in ["playtest.html","playtest-template.csv"]:source["knowledge_base/"+k]=(kb/k).read_bytes()
    result["source"]=bundle("-source",{"soulwild/"+k:v for k,v in source.items()})
    result["qa"]=bundle("-qa",evidence)
    receipt=kb/"qa/rounds-bundles-086.json"
    if not receipt.exists():receipt.write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
    assert read(receipt)==result
    print(result)
if __name__=="__main__":
    if not __debug__:raise SystemExit("Assertions required")
    main()
