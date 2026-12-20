"""Create and independently verify companion files for 0.8.9. No player profiles or logs."""
from pathlib import Path
import csv,io,json,hashlib,subprocess,sys,zipfile,tempfile,re
root=Path(__file__).resolve().parents[1]
kb=root/"knowledge_base"
qa=kb/"qa/port-089"
game="Soulwild-0.8.9-preview"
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
    names=["devices.csv","display.csv","sessions.csv","review.py","observations.py","START.md","playtest.html","playtest-template.csv"]
    fields=kb/"field-089"
    fields.mkdir(exist_ok=True)
    kit={}
    for k in names:
        old=(kb/"field-086"/k).read_bytes()
        data=old.replace(b"0.8.6",b"0.8.9").replace(
            b"5a71b5cb1eafe52ee3948a7778ab5f20b5ed2e1a9a21b76ae94775cd05b179e0",proof["archive"].encode()).replace(
            b"998d2120de968f63eb7a68a56f882df9836f932eec8d90b0ec081ccd10da8004",proof["audit"]["engine"].encode()).replace(
            b"998d2120",proof["audit"]["engine"][:8].encode()).replace(b"998D2120",proof["audit"]["engine"][:8].upper().encode())
        kit[k]=data
    prompt=kit["START.md"].decode().replace("第二版现场表","港务现场表").replace("格式 12","格式 15").replace("格式 11","格式 14")
    prompt+="\n\n## 潮邮与存档专项\n\n独立试玩后再安排。mail 检查 E01、E11、E18 出发与改港、铜矿结算、回信和迟到。mail_reload 在信号点退出重进，核对同一旅人的路线与预计到达时间。pending 仅用额外测试账户的副本，在退出后把同一旅程的更新存档复制为 world.slot1.json.pending，主档用较早一步。检查取消、恢复到暂停状态和两份 preserved 副本。不要强制重启系统或人为断电。若电脑意外重启请停止测试。逐项在 display.csv 记录，没测的留空。\n"
    prompt+="\n\n整目录恢复中断时，本版启动器应提示用原管理器继续恢复，并且不创建新存档目录。不要手动删除 restore.pending。只有单个槽位的 .pending 时游戏应照常启动。\n"
    prompt+="\n\n## 灯会专项\n\n结束独立试玩后，暂停查看结局与集市，分别检查 fair（主持人、两种方案和取消）、fair_reserve（低储备和个人钱包）、fair_legacy（读档、五港回礼和跨季）。以实际游玩结果为准。\n"
    prompt+="\n## 港务站专项\n\n独立试玩后再查看集市与结局。service 记录展开、取消、指定及切回轮换，service_receipt 核对 07 时结算、领航生效与到期，service_reload 核对重进后的回执、保留存款和传承清账。没有实际看到的项目保持空白。\n"
    kit["START.md"]=prompt.encode()
    assert proof["archive"] in prompt and all(proof["audit"]["engine"].encode() in kit[k] for k in ["START.md","observations.py","playtest.html"])
    rows=list(csv.reader(io.StringIO(kit["display.csv"].decode("utf-8-sig"))))
    at=rows[0].index("three_chapters")
    for i,row in enumerate(rows):row[at:at]=["mail","mail_reload","pending","fair","fair_reserve","fair_legacy","service","service_receipt","service_reload"] if i==0 else [""]*9
    stream=io.StringIO()
    csv.writer(stream).writerows(rows)
    kit["display.csv"]=stream.getvalue().encode("utf-8-sig")
    for k,v in kit.items():
        if not (fields/k).exists():(fields/k).write_bytes(v)
        assert (fields/k).read_bytes()==v,k
    if "--prepare" in sys.argv:return
    result["field"]=bundle("-field-kit",kit)
    with tempfile.TemporaryDirectory() as t:
        for k,v in kit.items():(Path(t)/k).write_bytes(v)
        check=lambda:json.loads(subprocess.check_output([sys.executable,"-I","-B","review.py"],cwd=t))
        empty=check()
        assert empty["engine"]==proof["audit"]["engine"] and empty["version"]=="0.8.9-preview"
        assert len(empty["missing"])==24 and not empty["releaseApproved"] and not empty["completedSessions"]
        rows[1][at]="FAIL"
        with (Path(t)/"display.csv").open("w",newline="",encoding="utf8") as fp:csv.writer(fp).writerows(rows)
        assert check()["failed"]==["V01"]
    evidence={"knowledge_base/qa/port-089/"+f:(qa/f).read_bytes() for f in [*proof["evidence"],"summary.json"]}
    for k,v in proof["evidence"].items():assert sha((qa/k).read_bytes())==v
    for name,expected in (inv["sourceFiles"]|proof["scripts"]).items():assert sha((root/name).read_bytes())==expected
    source={f:(root/f).read_bytes() for f in [*inv["sourceFiles"],*proof["scripts"],"LICENSE",
            "tests/port_bundle.py","tests/port_update.py","tests/port_export.cjs","tests/field_089.py","knowledge_base/qa/desktop-update-089.json",
            "knowledge_base/preview-expeditions.json","knowledge_base/37-services.md"]}
    receipt=read(kb/"qa/desktop-update-089.json")
    assert receipt["script"]==sha((root/"tests/port_update.py").read_bytes())
    assert receipt["bundle"]==proof["archive"] and receipt["restored"] and receipt["retained"]
    extra=["desktop-update","content","portable","buttons"]
    for key in extra:
        name=f"knowledge_base/qa/{key}-089.json"
        evidence[name]=(root/name).read_bytes()
    for key in ("buttons","content"):
        info=read(kb/f"qa/{key}-089.json")
        assert info["archive"]==proof["archive"]
        for file,h in info["scripts"].items():
            name="tests/"+file
            source[name]=(root/name).read_bytes()
            assert sha(source[name])==h
        if key=="buttons":
            assert info["engine"]==proof["audit"]["engine"] and info["fixtureSurplus"]
            assert [(r["lang"],r["host"]) for r in info["runs"]]==[("zh","小满"),("en","小满"),("en","Man")]
            assert all(r["cancelled"]==r["accepted"]==r["receipts"]==5 and r["reload"] and r["hometown"]==3 for r in info["runs"])
            assert all(r["assigned"]==r["assignmentCancellations"]==8 and r["first"]["port"]==4 and r["saveFailure"] and r["cleanSeason"] and r["refused"]==6 and r["review"] for r in info["runs"])
        else:
            assert info["options"]["engine"]==info["letters"]["engine"]==proof["audit"]["engine"]
            assert info["options"]["mainOptions"]==51 and len(info["letters"]["letters"])==6 and info["letters"]["replayBlocked"]
    saved=read(kb/"qa/portable-089.json")
    assert saved["engine"]==proof["audit"]["engine"] and saved["archive"]==proof["archive"] and len(saved["cases"])==saved["refusals"]==9
    source["tests/port_portable.py"]=(root/"tests/port_portable.py").read_bytes()
    assert sha(source["tests/port_portable.py"])==saved["script"]
    source.update(evidence)
    for k in names:
        source["knowledge_base/field-086/"+k]=(kb/"field-086"/k).read_bytes()
    for k,v in kit.items():source["knowledge_base/field-089/"+k]=v
    result["source"]=bundle("-source",{"soulwild/"+k:v for k,v in source.items()})
    result["qa"]=bundle("-qa",evidence)
    receipt=kb/"qa/port-bundles-089.json"
    if not receipt.exists():receipt.write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
    assert read(receipt)==result
    print(result)
if __name__=="__main__":
    if not __debug__:raise SystemExit("Assertions required")
    main()
