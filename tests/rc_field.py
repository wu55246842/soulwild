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
def rights_table(package):
    rows=[]
    def add(area,name,version,source,declared,item,notes):
        assert not any(s.startswith(("=","+","-","@")) or "\n" in s for s in (name,source,declared))
        rows.append([f"C{len(rows)+1:03}",area,name,version,source,declared,item,notes])
    inventory=package["componentInventory"]
    for group in ("cargo","desktop"):
        for dep in inventory[group]:
            add(dep.get("role","rust-target"),dep["name"],dep["version"],dep.get("repository",dep.get("project")),
                dep["declared"],dep["archiveSha256"],str(len(dep["notices"])))
    add("preview-only","steam_api64.dll",version,"Steamworks","review separately",package["files"]["steam_api64.dll"],"0")
    for group,source in [("game-code","src and desktop"),("pixel-art","ui/index.html and ui/voyage.js"),
        ("sound","ui/voyage.js"),("language","ui/story.js and ui/locale.js and ui/voyage.js"),
        ("fonts","system font references"),("icons","desktop/award_art.cjs and desktop/achievements")]:
        add("project",group,version,source,"review separately",package["sources"],"")
    return rows

def lab_files(package):
    from build_lab import inspect_log
    assert package["version"]==version and package["saveFormat"]==save_format
    runner=(TESTS/"build_lab.py").read_bytes()
    files=[root/"Cargo.toml",root/"Cargo.lock"]
    files.extend(f for d in ("src","tests/internal","ui") for f in (root/d).iterdir() if f.is_file())
    paths={f.relative_to(root).as_posix():sha(f.read_bytes()) for f in sorted(files)}
    deps={p["name"]+" "+p["version"]:p["archiveSha256"] for p in package["componentInventory"]["cargo"]}
    # A nocapture run can print arbitrary test output between the name and "ok".
    log=(root/"target/rc12-release.log").read_text(encoding="utf-8-sig")
    tests=re.findall(r"^test ([a-zA-Z0-9_:]+) \.\.\. ",log,re.M)
    ignored=set(re.findall(r"^test ([a-zA-Z0-9_:]+) \.\.\. ignored",log,re.M))
    assert ignored=={"tests::real_model","tests::replay_trial"}
    assert len(set(tests))==len(tests) and len(tests)>290
    expected={name:"ignored" if name in ignored else "ok" for name in sorted(tests)}
    total=f"test result: ok. {len(tests)-2} passed; 0 failed; 2 ignored; 0 measured; 0 filtered out;"
    assert total in log
    assert "storm_review_freezes_the_original_vote_and_matches_each_departure" in log
    sample=("\n".join("test "+k+" ... "+v for k,v in expected.items())+"\n"+total+"\n").encode()
    assert inspect_log(sample,expected)==len(tests)-2
    for bad in (sample.split(b"\n",1)[1],sample.replace(b" ... ok",b" ... FAILED",1),sample+sample,
                sample.replace(b"0 failed",b"1 failed")):
        try:inspect_log(bad,expected)
        except ValueError:continue
        raise AssertionError("Invalid serial or parallel log")
    manifest=dict(version=version,engine=package["files"]["Engine.exe"],archive=package["zipSha256"],
                  sources=paths,deps=deps,runner=sha(runner),expected=expected)
    lab_checks(manifest,sample)
    return {"build_lab.py":runner,"build-check.json":(json.dumps(manifest,indent=2)+"\n").encode()}

def lab_checks(manifest,sample):
    from build_lab import copy_project,isolated,review
    def must_fail(action):
        try:action()
        except ValueError:return
        raise AssertionError("Invalid comparison accepted")
    with tempfile.TemporaryDirectory(prefix="sw-lab-check-") as path:
        tmp=Path(path)
        assert not any(re.search("SECRET|TOKEN|PASSWORD|KEY|STEAM|SOULWILD",n) for n in isolated(tmp))
        for index,name in enumerate(("Cargo.lock","../outside.rs","src/deeper/mod.rs")):
            m=dict(manifest,sources={name:"0"*64})
            must_fail(lambda:copy_project(root,tmp/str(index),m))
        session={k:manifest[k] for k in ("version","archive","engine")}
        session.update(mode="build-comparison",releaseApproved=False,status="needs-independent-review",
            manifest=sha(json.dumps(manifest,sort_keys=True).encode()),testBinary=sha(b"synthetic"),runs=[])
        for step in ["rustc","cargo","metadata","compile","serial","parallel","serial_again"]:
            data=sample if step.startswith(("serial","parallel")) else b"synthetic"
            (tmp/(step+".log")).write_bytes(data)
            session["runs"].append(dict(step=step,code=0,hex="0x00000000",digest=sha(data),casesVerified=True))
        def check(s):
            (tmp/"session.json").write_bytes(json.dumps(s).encode())
            review(manifest,tmp)
        check(session)
        must_fail(lambda:check(dict(session,releaseApproved=True)))
        must_fail(lambda:check(dict(session,status="incomplete")))
        must_fail(lambda:check(dict(session,runs=session["runs"][:-1])))
        must_fail(lambda:check(dict(session,archive="x")))
        (tmp/"parallel.log").write_bytes(b"changed")
        must_fail(lambda:check(session))

def files_for(package):
    engine=package["files"]["Engine.exe"]
    archive=package["zipSha256"]
    out={"summary.py":(TESTS/"field_summary.py").read_bytes(),"START.md":(TESTS/"field_notes.md").read_bytes(),"review.py":(TESTS/"field_review.py").read_bytes(),
         "soak.py":(TESTS/"field_soak.py").read_bytes()}
    out.update(lab_files(package))
    meta=dict(version=version,engine=engine,archive=archive,saveFormat=save_format,columns={})
    for name,pin in PINS.items():
        src=(SOURCE/name).read_bytes()
        assert sha(src)==pin,name
        if name.endswith(".csv"):
            header=src.decode("utf-8-sig").splitlines()[0].split(",")
            ids=[[f"P{i:02}"] for i in range(1,11)]
            if name=="sessions.csv":header.append("waiting_minutes")
            if name=="devices.csv":ids=[["A"],["B"]]
            if name=="display.csv":
                configs=itertools.product(("zh-CN","en"),("960x640","1280x720","1280x800","1920x1080"),("100%","125%","150%"))
                ids=[[f"V{i:02}",*row] for i,row in enumerate(configs,1)]
                idx=header.index("three_chapters")
                header[idx:idx]="authority 600_people housing families school guild supplies bankruptcy drydock dock_escrow first_sale map_bindings fullscreen pause_away speed_keys recap storm_study profile_restore pilot_controls pilot_replay crew_response crew_reward market_orders reserve_usage worker_tools volunteer_memory warning boss_orders enemy_receipt diplomacy war_help wildlife_patrol missions requests assembly outpost field_guide after_voyage port_legacy carry_site achievements pinned_goal save_hold budget_guard".split()
            tags=[] if name=="playtest-template.csv" else [engine,archive]
            if tags:header.extend(["engine","archive"])
            meta["columns"][name]=header
            out[name]=encode([header]+[row+[""]*(len(header)-len(row)-len(tags))+tags for row in ids])
        else:
            text=src.decode("utf8").replace("0.10.0-preview.5",version).replace(PIN,engine)
            text=text.replace(PIN[:8],engine[:8]).replace(PIN[:8].upper(),engine[:8].upper())
            out["frames.py" if name=="frames_090.py" else name]=text.encode()
    meta["columns"]["followups.csv"]="participant session device focus elapsed_minutes active_minutes waiting_minutes idle_minutes interruptions_minutes outcome evidence engine archive".split()
    out["followups.csv"]=encode([meta["columns"]["followups.csv"]])
    meta["columns"]["defects.csv"]="id severity state case owner steps expected actual impact action evidence retest_version retest_evidence engine archive".split()
    out["defects.csv"]=encode([meta["columns"]["defects.csv"]])
    meta["rights"]=rights_table(package)
    header="id scope name version source declared digest notices conclusion reviewer evidence engine archive".split()
    meta["columns"]["rights.csv"]=header
    out["rights.csv"]=encode([header]+[row+["","","",engine,archive] for row in meta["rights"]])
    clock=dict({k:meta[k] for k in ("version","engine","archive")},columns=dict(sessions=meta["columns"]["sessions.csv"],followups=meta["columns"]["followups.csv"]))
    out["clock.html"]=(TESTS/"field_clock.html").read_bytes().replace(b"__BUILD__",json.dumps(clock).encode())
    out["BUILD.json"]=(json.dumps(meta,indent=2)+"\n").encode()
    return out

def bundle(files):
    data=io.BytesIO()
    with zipfile.ZipFile(data,"w") as z:
        for name,blob in sorted(files.items()):
            z.writestr(zipfile.ZipInfo(name),blob,zipfile.ZIP_DEFLATED)
    return data.getvalue()

def verify_soak(run,folder,files):
    # Synthetic parser tests only. These never leave the temp directory.
    build=json.loads(files["BUILD.json"])
    events=[]
    def add(stage,t,**data):
        events.append(dict(stage=stage,run="synthetic",seconds=t,time=1600000000+t,**data))
    add("start",0,mode="lab",version=build["version"],archive=build["archive"],
        engine=build["engine"],script=sha(files["soak.py"]))
    for n in range(289):
        point=dict(tick=n*200,history=24,snapshot=str(n),saved=True,calls=0,cloud=False,expanded=True)
        add("sample",1+300*n,n=n,pid=100,memory=512000,speed=[1,3,8][n%3] if n<288 else 0,
            shipped=n,jobs=n,delivered=n,quests=[3]*3,boards=5,rescues=3,surveys=6,guildDays=1,
            guildGold=240,active=550,kept=4,accepted=4,**point)
        if n%12==11:add("reload",3+300*n,n=n,pid=100,matched=True,pause=1.2,**point)
    add("cold",86405,pid=101,matched=True,**point)
    add("end",86406)
    path=folder/"synthetic.jsonl"
    def check(rows,fail=False):
        path.write_text("".join(json.dumps(r)+"\n" for r in rows),encoding="utf8")
        return run("soak.py","--review",path,fail=fail)
    sample=check(events)
    base=folder/"evidence"
    base.mkdir()
    log=base/"samples.jsonl"
    log.write_bytes(path.read_bytes())
    assert "soak" in run("summary.py")["inspect"]
    log.unlink()
    assert sample["status"]=="needs-human-review" and not sample["releaseApproved"] and sample["reloads"]==24
    for i,field,value in [(0,"archive","wrong"),(4,"calls",1),(1,"pid",55),(3,"run","other"),(-2,"snapshot","bad")]:
        check([*events[:i],dict(events[i],**{field:value}),*events[i+1:]],True)
    check(events[:-1],True)
    check([e for e in events if e["stage"]!="reload"],True)
    check([dict(e,seconds=e["seconds"]/2,time=1600000000+e["seconds"]/2) for e in events],True)
    check([dict(e,stage="failure") if e["stage"]=="end" else e for e in events],True)
    rising=[dict(e,memory=e["memory"]+e["n"]*1024) if e["stage"]=="sample" else e for e in events]
    assert check(rising)["status"]=="investigate"
    events[0]["mode"]="smoke"
    check(events,True)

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
        clocked,exited,returning=json.loads(subprocess.check_output(["node","--v8-pool-size=1",str(TESTS/"field_clock.cjs")],cwd=tmp,timeout=12))
        verify_soak(run,folder,files)
        checked=subprocess.check_output([sys.executable,"-B","build_lab.py","--check",root],cwd=tmp,timeout=60)
        assert checked.decode().strip()==version+" inputs-checked"
        blank=run()
        combined=run("summary.py","--out","results.json")
        assert {"soak","compiler","framesA","framesB","devices","firstChapter","journeys","followups","rights","screens"}==set(combined["missing"])
        assert not combined["failed"] and combined["requiresManualReview"]
        assert not any(combined[k] for k in ("releaseApproved","identityVerified","sourceVerified","issuesClosed"))
        run("summary.py","--out","results.json",fail=True)
        assert json.loads((folder/"results.json").read_bytes())==combined
        assert len(blank["missing"])==36 and not (blank["observations"]["observed"] or blank["releaseApproved"])
        rights=folder/"rights.csv"
        table=list(csv.reader(io.StringIO(files["rights.csv"].decode())))
        assert blank["rights"]["pending"]==len(table)-1 and not blank["rights"]["reviewed"]
        for i,row in enumerate(table[1:],1):
            row[-5:-2]=["CHECKED","TEAM","NOTE"+str(i)]
        rights.write_bytes(encode(table))
        full=run()
        assert not full["releaseApproved"] and full["rights"]["reviewed"]==len(table)-1
        for idx,bad in [(0,table[2][0]),(5,"other"),(6,"invalid"),(8,"APPROVED"),(9,""),(10,"NOTE2"),(12,"wrong")]:
            old=table[1][idx]
            table[1][idx]=bad
            rights.write_bytes(encode(table))
            run(fail=True)
            table[1][idx]=old
        table[1][-5]="HOLD"
        rights.write_bytes(encode(table))
        assert run()["rights"]["holds"]==["C001"]
        assert "rights" in run("summary.py")["failed"]
        rights.write_bytes(encode(table[:-1]))
        run(fail=True)
        rights.write_bytes(files["rights.csv"])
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
            run("summary.py",fail=True)
            rows[1][index]=old
        rows[1][2]="301"
        sheet.write_bytes(encode(rows))
        assert not run()["observations"]["thresholdsReached"]
        assert "firstChapter" in run("summary.py")["failed"]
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
                grid[1]=exited
                file.write_bytes(encode(grid))
                assert run()["completedSessions"]==0
                grid[1]=clocked
                file.write_bytes(encode(grid))
                stats=run()
                assert stats["inTargetDuration"]==1 and stats["activeMinutes"]==[240] and stats["waitingMinutes"]==[5]
                setval("waiting_minutes","")
                file.write_bytes(encode(grid))
                assert run()["completedSessions"]==0
                setval("waiting_minutes","5.000000")
                file.write_bytes(encode(grid))
                assert {"firstChapter","journeys"}<=set(run("summary.py")["inspect"])
                follow=folder/"followups.csv"
                header=next(csv.reader(io.StringIO(files["followups.csv"].decode())))
                archive=json.loads(files["BUILD.json"])["archive"]
                follow.write_bytes(encode([header,returning]))
                depth=run()["followups"]
                assert depth["open"]["under30h"]==1 and depth["subsequentWaitingMinutes"]==1.000017
                assert depth["subsequentActiveMinutesByFocus"]=={"family":6.000033}
                extra=[["P01",str(i),"A","drydock","140","130","7","1","2","open","EV"+str(i),engine,archive] for i in range(1,13)]
                follow.write_bytes(encode([header,*extra]))
                depth=run()["followups"]
                assert depth["open"]["from30to50h"]==1 and depth["closed"]["players"]==0
                assert depth["subsequentWaitingMinutes"]==84 and depth["subsequentActiveMinutesByFocus"]=={"drydock":1560}
                assert "followups" in run("summary.py")["inspect"]
                for key,val in [("participant","P02"),("device","B"),("session","13"),("outcome","skip"),
                                ("evidence","ev1"),("evidence","qa0"),("elapsed_minutes","139"),("active_minutes","NaN"),
                                ("engine",PIN),("archive",PIN),("focus","=test")]:
                    bad=extra[-1].copy()
                    bad[header.index(key)]=val
                    follow.write_bytes(encode([header,*extra[:-1],bad]))
                    run(fail=True)
                extra[-1][9]="lost_interest"
                follow.write_bytes(encode([header,*extra]))
                depth=run()["followups"]
                assert depth["closed"]["from30to50h"]==1 and depth["reasons"]=={"lost_interest":1}
                assert depth["open"]["players"]==0
                extra[-1][4:6]=["139.999999","129.999999"]
                follow.write_bytes(encode([header,*extra]))
                assert run()["followups"]["closed"]["under30h"]==1
                extra[0][9]="finished"
                follow.write_bytes(encode([header,*extra]))
                run("summary.py",fail=True)
                follow.write_bytes(files["followups.csv"])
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
                setval("defect","SW-0012")
                file.write_bytes(encode(grid))
                assert run()["defects"]["unlinkedFailures"]==["SW-0012"]
                defect=folder/"defects.csv"
                header=next(csv.reader(io.StringIO(files["defects.csv"].decode())))
                row=["SW-0012","P1","FIXED","V01","QA","select","works","failed","story","fix","Q3","","",engine,json.loads(files["BUILD.json"])["archive"]]
                defect.write_bytes(encode([header,row]))
                assert {"screens","fieldDefects"}<=set(run("summary.py")["failed"])
                assert run()["defects"]["blocking"]==["SW-0012"] and not run()["defects"]["unlinkedFailures"]
                wrong=row.copy()
                wrong[3]="V02"
                defect.write_bytes(encode([header,wrong]))
                run(fail=True)
                run("summary.py",fail=True)
                wrong[3]="GAME"
                defect.write_bytes(encode([header,wrong]))
                assert run()["defects"]["blocking"]==["SW-0012"]
                defect.write_bytes(encode([header,row,row]))
                run(fail=True)
                row[2]="RETESTED"
                row[11:13]=[version,"Q4"]
                defect.write_bytes(encode([header,row]))
                run(fail=True)
                setval("defect","")
                setval("boss_orders","PASS")
                file.write_bytes(encode(grid))
                assert run()["defects"]["reportedRetested"]==["SW-0012"]
                setval("recap","")
                file.write_bytes(encode(grid))
                run(fail=True)
                setval("recap","PASS")
                file.write_bytes(encode(grid))
                for idx,val in [(1,"UNKNOWN"),(3,"B"),(3,"V02"),(13,PIN),(11,"0.0"),(12,"q3"),(4,""),(9,"")]:
                    bad=row.copy()
                    bad[idx]=val
                    defect.write_bytes(encode([header,bad]))
                    run(fail=True)
                defect.write_bytes(files["defects.csv"])
                del grid[0][7]
                file.write_bytes(encode(grid))
                run(fail=True)
        trace=[["device","engine","trace","width","height","speed","scene","frame","present_ms"]]
        for scene in ("travel","storm","journal"):
            trace.extend([["A",engine,"1","1920","1080",1,scene,i,i] for i in range(1,101)])
        path=folder/"trace.csv"
        path.write_bytes(encode(trace))
        assert run("frames.py",path,"--devices","devices.csv","--svg","tmp.svg")["summaryMatches"]
        (folder/"display.csv").write_bytes(files["display.csv"])
        base=folder/"evidence"
        for label in ("framesA","framesB"):(base/(label+".csv")).write_bytes(path.read_bytes())
        (base/"samples.jsonl").write_bytes(b"{}\n")
        (base/"build").mkdir()
        combined=run("summary.py")
        assert "framesA" in combined["inspect"] and {"framesB","soak","compiler"}<=set(combined["failed"])
        assert all(token not in json.dumps(combined) for token in ("NOTE1","=sample","QA1"))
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
    lab=json.loads(files["build-check.json"])
    report=dict(blank=blank,kit=sha(blob),labInputs=dict(sources=len(lab["sources"]),deps=len(lab["deps"]),
        tests=len(lab["expected"]),inputsChecked=True,independentBuild=False),files={k:sha(v) for k,v in files.items()},
        scripts={n:sha((TESTS/n).read_bytes()) for n in ("rc_field.py","field_notes.md","field_review.py","field_export.cjs","field_soak.py","field_clock.html","field_clock.cjs","build_lab.py","field_summary.py")},
        syntheticSelfTest=True,humanParticipants=0,wallClockSoak=False,releaseApproved=False)
    target=DIR/f"rc{TAG}-field.json"
    if record:
        if not DEST.exists():DEST.write_bytes(blob)
        assert DEST.read_bytes()==blob,"Existing kit differs. Preserve it separately before generating a new kit."
        with tempfile.TemporaryDirectory(prefix="sw-short-") as tmp:
            folder=Path(tmp)
            for name in ("BUILD.json","soak.py"):(folder/name).write_bytes(files[name])
            game=root/"dist"/package["archive"]
            subprocess.run([sys.executable,"-B","soak.py","--smoke",game],cwd=tmp,timeout=70,check=True,capture_output=True)
            [log]=folder.glob("soak-*/samples.jsonl")
            report["smoke"]=json.loads(subprocess.check_output([sys.executable,"-B","soak.py","--review",log],cwd=tmp,timeout=12))
            report["smoke"]["engine"]=package["files"]["Engine.exe"]
            # Only the disposable, offline smoke run. Never ingest lab profiles or participant data.
            report["smokeLog"]=log.read_bytes().decode("ascii")
        target.write_bytes((json.dumps(report,indent=2)+"\n").encode())
    stored=json.loads(target.read_bytes())
    smoke=stored.pop("smoke")
    raw=stored.pop("smokeLog").encode("ascii")
    report.pop("smokeLog",None)
    assert sha(raw)==smoke["log"]
    with tempfile.TemporaryDirectory(prefix="sw-smoke-audit-") as tmp:
        folder=Path(tmp)
        for name in ("BUILD.json","soak.py"):(folder/name).write_bytes(files[name])
        (folder/"recheck.jsonl").write_bytes(raw)
        reviewed=json.loads(subprocess.check_output([sys.executable,"-B","soak.py","--review","recheck.jsonl"],cwd=tmp,timeout=12))
        assert dict(reviewed,engine=package["files"]["Engine.exe"])==smoke
    report.pop("smoke",None)
    assert smoke["engine"]==package["files"]["Engine.exe"] and re.fullmatch("[0-9a-f]{64}",smoke["log"])
    assert smoke["status"]=="short-smoke-only" and not smoke["releaseApproved"]
    assert smoke["samples"]==5 and smoke["reloads"]==4 and smoke["cloudCalls"]==0 and smoke["tick"]>0
    assert DEST.read_bytes()==blob and stored==report
    print("PASS",version,"offline field kit, 2 devices, 24 screen configurations, 10 empty slots, only synthetic checks",report["kit"])

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--record",action="store_true")
    verify(parser.parse_args().record)
