"""0.8.9 companion to the frozen 0.8.6 build pipeline. All tests use private profiles."""
from pathlib import Path
import json,sys,os,subprocess,hashlib,zipfile,tempfile,shutil,re,statistics
from versioned_launcher import publish,inspect
root=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(root/"tests"))
import inventory
os.chdir(root)
version="0.8.9-preview"
dest=root/"dist"/("Soulwild-"+version)
output=dest.parent/(dest.name+".zip")
kb=root/"knowledge_base"
proof=kb/"qa/port-089"
prior=root/"dist/Soulwild-0.8.6-preview"
engine=root/"target/package/release/soulwild.exe"
sha=lambda b:hashlib.sha256(b).hexdigest()
read=lambda f:json.loads(f.read_bytes())
files=["Soulwild.exe","Engine.exe","ThirdParty.txt","LICENSE.txt","PLAY.txt","manifest.json"]
sources=[Path("Cargo.toml"),Path("Cargo.lock"),Path("desktop/packages.lock.json"),Path("desktop/Soulwild.csproj"),Path("desktop/Program.cs")]+sorted(Path("src").glob("*.rs"))+sorted(Path("ui").glob("*"))+sorted(Path("tests/internal").glob("*.rs"))
def source():return sha(b"".join(s.read_bytes() for s in sources))
def scan(data):
    for path in (root,Path.home()):
        assert not any(str(path).encode(enc) in data for enc in ("utf8","utf-16-le"))
    assert not re.search(rb"sk-(?:or-)?[a-zA-Z0-9_-]{24,}",data)
def audit(folder,base):
    m=read(folder/"manifest.json")
    assert m["source"]==source() and m["version"]==version and m["target"]=="windows-x64"
    assert set(x.name for x in folder.iterdir())==set(files)
    assert inspect(folder/"Soulwild.exe")==[version,"0.8.9.0"]
    assert "format 15" in (folder/"PLAY.txt").read_text(encoding="utf8")
    for name in files:
        data=(folder/name).read_bytes()
        if name!="manifest.json":assert m["files"][name]==sha(data)
        scan(data)
    h=m["files"]["Engine.exe"]
    for test in ["http","journey","branches","resume","inventory"]:
        assert read(base/("preview-"+test+".json"))["engine"]==h
    gate=read(base/"preview-preflight.json")
    assert gate["program"]==sha(Path("desktop/Program.cs").read_bytes()) and gate["script"]==sha(Path("tests/preflight.py").read_bytes()) and gate["tests"]==11
    host=read(base/"preview-host.json")
    assert host["engine"]==h and host["previous"]=="e26c95ff938fdae98498fca3350de6b9b6d4b0eeb367dc5b00ecc5541832c1e5"
    assert host["script"]==sha(Path("tests/port_resume.py").read_bytes())
    assert host["fixtureSurplus"] and host["refused"]==55 and host["writeFailure"] and len(host["offers"])==5 and host["legacy"]["fair"]==3
    assert '"finalTrust":117' in (base/"effects.txt").read_text() and '"servedDelta":3' in (base/"effects.txt").read_text()
    rows=(base/"economy.txt").read_text().splitlines()
    studies=[json.loads(x.split("audit ",1)[1]) for x in rows if "audit {" in x]
    assert {s["seed"] for s in studies}=={741,0,49283,4294967295}
    assert all(s["days"]==120 and s["foodEmpty"]==[0]*5 and len(s["balances"])==4 and all(b[:3]==[480,120,60] and all(x==max(480,y) for x,y in zip(b[3:],s["start"][3:])) for b in s["balances"]) for s in studies)
    twin=next(json.loads(x.rsplit("twin ",1)[1]) for x in rows if "twin {" in x)
    assert [a+b for a,b in zip(twin["received"],twin["routed"])]==twin["gross"] and min(twin["routed"])>0
    j=read(base/"preview-journey.json")["runs"]
    assert {x["lang"] for x in j}=={"zh","en"}
    assert len(j)==2 and all(x["fairPlans"]==2 and x["events"]==24 and not x["apiCalls"] and len(x["prints"])==6 and len(x["tactics"])==2 for x in j)
    for x in j:
        assert [r["event"] for r in x["rounds"]]==[2,10,19]
        assert [r["event"] for r in x["mail"]]==[1,11,18]
        assert all(r["second"]["eta"]==r["arrived"]<=r["answered"] and r["second"]["light"]==(x["lang"]=="zh") for r in x["mail"])
        for row in x["rounds"]:
            visits=row["visits"]
            assert len(visits)==len({r["agent"] for r in visits})==len({r["port"] for r in visits})==2
            assert all(r["before"]>=r["served"]>0 for r in visits)
    b=read(base/"preview-branches.json")["paths"]
    assert [x["branch"] for x in b]==[0,1,2,3] and all(not x["calls"] for x in b) and {x["ending"] for x in b}=={0,1,2}
    r=read(base/"preview-resume.json")
    assert r["manualRollback"] and not r["calls"] and r["writeFailures"]==6 and r["rejected"]==60 and r["restarts"]==6 and len(r["slots"])==3
    assert r["script"]==sha(Path("tests/port_mail_resume.py").read_bytes())
    c=read(base/"preview-cold.json")
    res=c["recovery"]
    assert len(c["coldReads"])==14 and len(c["logs"])==2 and not any(l["complete"] for l in c["logs"])
    assert c["script"]==sha(Path("tests/port_interrupted_mail.py").read_bytes())
    assert res["engine"]==h and res["before"]==34296 and res["after"]==34308 and res["paused"] and res["refused"]==3
    assert all(x["engine"]==h and x["after"]==15 for x in c["coldReads"] if x["mode"]=="upgrade")
    assert "PASS recovery offer" in (base/"ui.txt").read_text()
    a=read(base/"preview-expeditions.json")
    previous=read(kb/"preview-expeditions.json")
    assert len(a)==len(previous)==72
    variable={"gold","sharedGold","renown","averageStock","actions","maxActionGap","hunts","noSales","minHp"}
    for current,prior in zip(a,previous):
        assert current.keys()==prior.keys() and all(current[k]==prior[k] for k in current.keys()-variable)
        assert current["sharedGold"]<=480 and current["maxActionGap"]<400
    assert all(len(x["alerts"])==5 and len(x["surveys"])==6 and len(x["rescues"])==3 for x in a)
    inv=read(base/"preview-inventory.json")
    assert inv["checkedNoticeBodies"]==133 and inv["source"]==m["source"] and inv["manualRightsReview"]=="pending"
    assert all(sha(Path(n).read_bytes())==digest for n,digest in inv["sourceFiles"].items())
    assert len(read(base/"preview-http.json")["history"])==24
    return dict(engine=h,source=m["source"],fullBuildDays=sum(s["days"] for s in studies),fairs=5,guardChecks=11,visits=12,mail=6,coldReads=14,endurance=False,branches=len(b),campaigns=len(a),
        medianSeconds=statistics.median(x["endingStep"] for x in a)*.42,approvals=False)
def verify():
    summary=audit(dest,proof)
    with zipfile.ZipFile(output) as z:
        assert z.testzip() is None and sorted(z.namelist())==sorted(dest.name+"/"+n for n in files)
        for n in files:assert z.read(dest.name+"/"+n)==(dest/n).read_bytes()
    report=read(proof/"summary.json")
    assert report["archive"]==sha(output.read_bytes()) and report["audit"]==summary
    for name,value in report["evidence"].items():assert sha((proof/name).read_bytes())==value
    for name,value in report["scripts"].items():assert sha(Path(name).read_bytes())==value
    print(report["archive"],summary)
def build():
    assert not any(p.exists() for p in [output,dest,proof]),"Use a new revision"
    os.environ.pop("OPENROUTER_API_KEY",None)
    os.environ["RUST_MIN_STACK"]="33554432"
    os.environ["CARGO_BUILD_JOBS"]="1"
    os.environ["DOTNET_PROCESSOR_COUNT"]="1"
    before=source()
    env=dict(os.environ,RUSTFLAGS=f"--remap-path-prefix={root}=game --remap-path-prefix={Path.home()}=user -C strip=symbols")
    subprocess.run(["cargo","build","--release","--target-dir","target/package","--locked","--offline"],env=env,check=True)
    assert sha(engine.read_bytes())==read(root/"target/port-journey.json")["engine"]
    with tempfile.TemporaryDirectory(dir=root/"target",prefix="pack089-") as temp:
        path=Path(temp)
        folder=path/dest.name
        folder.mkdir()
        base=path/"proof"
        base.mkdir()
        publish(root,version,path/"publish")
        for name,src in [("Soulwild.exe",path/"publish/Soulwild.exe"),("Engine.exe",engine),("LICENSE.txt",root/"LICENSE"),("ThirdParty.txt",prior/"ThirdParty.txt")]:
            shutil.copyfile(src,folder/name)
        old=(kb/"PLAY.txt").read_text(encoding="utf8").splitlines()
        info=[old[0],(kb/"PLAY-089.txt").read_text(encoding="utf8").strip(),""]
        info.extend(x for x in old[3:] if "format 11" not in x and "格式 11" not in x)
        (folder/"PLAY.txt").write_text("\n".join(info)+"\n",encoding="utf8")
        m=dict(version=version,target="windows-x64",source=before,files={n:sha((folder/n).read_bytes()) for n in files[:-1]})
        (folder/"manifest.json").write_text(json.dumps(m,indent=2),encoding="utf8")
        inventory.dst=folder
        inventory.kb=base
        inventory.main()
        for n in ["http","journey","branches","resume","cold","preflight","host"]:
            shutil.copyfile(root/("target/"+("post-" if n=="preflight" else "port-")+n+".json"),base/("preview-"+n+".json"))
        shutil.copyfile(root/"target/port-matrix/knowledge_base/preview-expeditions.json",base/"preview-expeditions.json")
        for name,required in [("unit","98 passed; 0 failed; 2 ignored"),("desktop-engine","PASS desktop engine"),("ui","PASS 24 scenes"),("mail","36 letters, 26 on time, 10 late"),("matrix","campaign_balance_matrix ... ok"),("effects","port 4 tick 9360")]:
            log=(root/("target/port-"+name+".log")).read_text(encoding="utf8")
            assert required in log
            (base/(name+".txt")).write_text(log,encoding="utf8")
        study=(root/"target/service-economy.log").read_text(encoding="utf8")
        assert "6 passed; 0 failed" in study
        (base/"economy.txt").write_text(study[study.index("running 6 tests"):],encoding="utf8")
        assert before==source()
        result=audit(folder,base)
        for item in base.iterdir():scan(item.read_bytes())
        zipfile_path=path/output.name
        with zipfile.ZipFile(zipfile_path,"x",compression=zipfile.ZIP_DEFLATED) as z:
            for name in files:z.write(folder/name,folder.name+"/"+name)
        scripts=["desktop/port_package.py","desktop/versioned_launcher.py","knowledge_base/PLAY-089.txt","knowledge_base/PLAY.txt","knowledge_base/preview-expeditions.json",
            *["tests/"+n for n in ["preflight.py","inventory.py","dom.cjs","fair_journey.cjs","port_resume.py","branches.cjs","desktop-engine.cjs","service.cjs","ui.cjs","route_tactics.cjs","solve_print.cjs","port_mail_resume.py","port_interrupted_mail.py","desktop_update.py","upgrade.py","rescue_resume.py"]]]
        out=dict(audit=result,archive=sha(zipfile_path.read_bytes()),evidence={f.name:sha(f.read_bytes()) for f in base.iterdir()},
                 scripts={f:sha(Path(f).read_bytes()) for f in scripts},webview=False,humanTrials=0)
        (base/"summary.json").write_text(json.dumps(out,indent=2)+"\n",encoding="utf8")
        import time
        for src,target in [(folder,dest),(base,proof),(zipfile_path,output)]:
            for retry in range(8):
                try:
                    src.rename(target)
                    break
                except PermissionError:
                    if retry==7 or target.exists(): raise
                    time.sleep(.25*(retry+1))
if __name__=="__main__":
    if not __debug__:raise SystemExit("Assertions required")
    if not sys.argv[1:]:build()
    verify()
