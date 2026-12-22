"""Generate a blank, version-bound, offline field kit. Never ingest player records."""
import argparse,csv,io,itertools,json,re,subprocess,sys,tempfile,zipfile
from pathlib import Path
from package_audit import root,version,save_format,audit,sha
if not __debug__:raise RuntimeError("Assertions required")

SOURCE=root/"knowledge_base/field-0100-5"
TESTS=root/"tests"
DEST=root/f"dist/Soulwild-{version}-playtest-field-kit.zip"
TAG=version.replace(".","").lstrip("0")
DIR=root/"knowledge_base/qa"
PIN="b79c5c3145cc1157f6e12139867c1abc5fe4f70982d5bff5586952fa6ec39b41"
PINS={
    "devices.csv":"299abe59f0a7ee3778538714ee7951fa6024577dd8c96414be7295c5566248da",
    "display.csv":"26edeb7f55e18ffaeee3f82c131d79a26d43a3a2f11d4df51263412812501988",
    "frames_090.py":"8b904f90d97c3ab43376580a0a6c3c3bd1ce0eb3c0844f9323e32a6ac19c365e",
    "observations.py":"1a05bf65c62402fb850dcfe80bf8faacaf918f123e7769a2986b59d8abe3460d",
    "playtest-template.csv":"612aba23d15c3956fcf1b3b4530968a84ec90420ce9c96a6d95453333e77bb70",
    "playtest.html":"8d262d8ca8da15cb46a22320be8d9f37e1c94836669a92325e9bd398e7b74d50",
    "sessions.csv":"2283badac746f545c7a89614c4205f7d928098d4dfc878fbfcf806b41aabfea9"
}
def encode(rows):
    f=io.StringIO(newline="")
    csv.writer(f).writerows(rows)
    return f.getvalue().encode("utf8")
def files_for(package):
    engine=package["files"]["Engine.exe"]
    archive=package["zipSha256"]
    out={"START.md":(TESTS/"field_notes.md").read_bytes(),"review.py":(TESTS/"field_review.py").read_bytes()}
    meta=dict(version=version,engine=engine,archive=archive,saveFormat=save_format,columns={})
    for name,pin in PINS.items():
        src=(SOURCE/name).read_bytes()
        assert sha(src)==pin,name
        if name.endswith(".csv"):
            header=src.decode("utf-8-sig").splitlines()[0].split(",")
            ids=[[f"P{i:02}"] for i in range(1,11)]
            if name=="devices.csv":ids=[["A"],["B"]]
            if name=="display.csv":
                configs=itertools.product(("zh-CN","en"),("960x640","1280x720","1280x800","1920x1080"),("100%","125%","150%"))
                ids=[[f"V{i:02}",*row] for i,row in enumerate(configs,1)]
                idx=header.index("three_chapters")
                header[idx:idx]="authority 600_people housing families school guild supplies bankruptcy market_orders reserve_usage worker_tools volunteer_memory warning boss_orders enemy_receipt diplomacy war_help wildlife_patrol missions requests assembly outpost field_guide after_voyage port_legacy carry_site achievements budget_guard".split()
            tags=[] if name=="playtest-template.csv" else [engine,archive]
            if tags:header.extend(["engine","archive"])
            meta["columns"][name]=header
            out[name]=encode([header]+[row+[""]*(len(header)-len(row)-len(tags))+tags for row in ids])
        else:
            text=src.decode("utf8").replace("0.10.0-preview.5",version).replace(PIN,engine)
            text=text.replace(PIN[:8],engine[:8]).replace(PIN[:8].upper(),engine[:8].upper())
            out["frames.py" if name=="frames_090.py" else name]=text.encode()
    out["BUILD.json"]=(json.dumps(meta,indent=2)+"\n").encode()
    return out

def bundle(files):
    data=io.BytesIO()
    with zipfile.ZipFile(data,"w") as z:
        for name,blob in sorted(files.items()):
            z.writestr(zipfile.ZipInfo(name),blob,zipfile.ZIP_DEFLATED)
    return data.getvalue()

def exercise(blob,files,engine):
    # All input and exports live in scratch space. Archive is never updated from here.
    with tempfile.TemporaryDirectory(prefix="sw-field-") as tmp:
        folder=Path(tmp)
        with zipfile.ZipFile(io.BytesIO(blob)) as z:
            assert z.testzip() is None and sorted(z.namelist())==sorted(files)
            for name,body in files.items():
                assert z.read(name)==body
                (folder/name).write_bytes(body)
        def run(name="review.py",*args,fail=False):
            p=subprocess.run([sys.executable,"-B",name,*args],cwd=tmp,capture_output=True,timeout=12)
            assert bool(p.returncode)==fail,p.stderr[-450:]
            if not fail:return json.loads(p.stdout)
        blank=run()
        assert len(blank["missing"])==36 and not (blank["observations"]["observed"] or blank["releaseApproved"])
        js=(TESTS/"field_export.cjs").read_text(encoding="utf8")
        js=re.sub(r"assert\.match\(anchor\.download,.*",f'assert.ok(anchor.download.startsWith("soulwild-{version}-{engine[:8]}-"));',js)
        raw=subprocess.check_output(["node","--v8-pool-size=1","-e",js],cwd=tmp,timeout=12)
        sheet=folder/"playtest-template.csv"
        sheet.write_bytes(raw)
        metrics=run()["observations"]
        assert metrics==dict(observed=10,independentGuidance=8,consequenceAndAlternative=7,choseToContinue=6,thresholdsReached=True)
        rows=list(csv.reader(io.StringIO(raw.decode("utf-8-sig"))))
        assert rows[1][10].startswith("'=sample")
        for index,value in [(12,PIN),(1,"0"),(9,"qa1")]:
            old=rows[1][index]
            rows[1][index]=value
            sheet.write_bytes(encode(rows))
            run(fail=True)
            rows[1][index]=old
        rows[1][2]="301"
        sheet.write_bytes(encode(rows))
        assert not run()["observations"]["thresholdsReached"]
        sheet.write_bytes(raw)
        for name in ("devices.csv","sessions.csv","display.csv"):
            file=folder/name
            grid=list(csv.reader(io.StringIO(files[name].decode())))
            labels=grid[0]
            def setval(k,v):grid[1][labels.index(k)]=v
            setval("engine",PIN)
            file.write_bytes(encode(grid))
            run(fail=True)
            setval("engine",engine)
            if name=="devices.csv":
                for k in labels[1:-2]:
                    if k!="defect":setval(k,"1")
                for k in labels[labels.index("standard_account"):labels.index("preserved_saves")+1]:
                    setval(k,"PASS" if k!="network_record" else "N1")
                setval("resolution","1920x1080")
                setval("evidence","A1")
                setval("p99_ms","NaN")
                file.write_bytes(encode(grid))
                assert "A" in run()["partial"]
                setval("p99_ms","1")
                file.write_bytes(encode(grid))
                assert run()["deviceRecords"]==1
            elif name=="sessions.csv":
                for k,v in dict(start_version=version,device="A",seed="741",ending="2",chapter1_minutes="50",
                                chapter2_minutes="90",chapter3_minutes="100",idle_minutes="0",
                                interruptions_minutes="0",evidence="QA0").items():setval(k,v)
                file.write_bytes(encode(grid))
                assert run()["inTargetDuration"]==1
                setval("evidence","QA1")
                file.write_bytes(encode(grid))
                assert run()["completedSessions"]==0
            else:
                setval("device","A")
                setval("os_scale","100%")
                setval("evidence","E0")
                for k in labels[6:labels.index("three_chapters")+1]:setval(k,"PASS")
                file.write_bytes(encode(grid))
                assert run()["displayRecords"]==1
                setval("boss_orders","FAIL")
                file.write_bytes(encode(grid))
                assert run()["failed"]==["V01"] and not run()["displayRecords"]
                del grid[0][7]
                file.write_bytes(encode(grid))
                run(fail=True)
        trace=[["device","engine","trace","width","height","speed","scene","frame","present_ms"]]
        for scene in ("travel","storm","journal"):
            trace.extend([["A",engine,"1","1920","1080",1,scene,i,i] for i in range(1,101)])
        path=folder/"trace.csv"
        path.write_bytes(encode(trace))
        assert run("frames.py",path,"--devices","devices.csv","--svg","tmp.svg")["summaryMatches"]
        trace[-1][1]=PIN
        path.write_bytes(encode(trace))
        run("frames.py",path,fail=True)
        return blank

def verify(record=False):
    package=audit(root/f"dist/Soulwild-{version}-playtest")
    assert package==json.loads((DIR/f"rc{TAG}-package.json").read_bytes())
    files=files_for(package)
    blob=bundle(files)
    blank=exercise(blob,files,package["files"]["Engine.exe"])
    report=dict(blank=blank,kit=sha(blob),files={k:sha(v) for k,v in files.items()},
        scripts={n:sha((TESTS/n).read_bytes()) for n in ("rc_field.py","field_notes.md","field_review.py","field_export.cjs")},
        syntheticSelfTest=True,humanParticipants=0,releaseApproved=False)
    target=DIR/f"rc{TAG}-field.json"
    if record:
        if not DEST.exists():DEST.write_bytes(blob)
        assert DEST.read_bytes()==blob,"Existing kit differs. Preserve it separately before generating a new kit."
        target.write_bytes((json.dumps(report,indent=2)+"\n").encode())
    assert DEST.read_bytes()==blob and json.loads(target.read_bytes())==report
    print("PASS",version,"offline field kit, 2 devices, 24 screen configurations, 10 empty slots, only synthetic checks",report["kit"])

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--record",action="store_true")
    verify(parser.parse_args().record)
