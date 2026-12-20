"""Read the isolated crash fixtures, including their backups, via real engines on disposable copies."""
import sys,json,tempfile,shutil,os,ctypes
from pathlib import Path
import package as p
sys.path.insert(0,str(p.ROOT/"tests"))
import desktop_update as desktop

def run():
    assert __debug__
    here=Path(tempfile.gettempdir())/"sw-life-9at0oaqf"
    assert (here/"Installed/Soulwild Preview/Keep.me").read_bytes()==b"player file"
    assert not list((here/"Installed").rglob("*.exe"))
    for name,digest in [(p.PRIOR,"30700944cd1b2bc5722cc8e10f741e100bcbe978aacf82116b16361ff757cd17"),
                       (p.CURRENT,"7db9c86b29709cd7f17128090919bae5ee05e8883dde9a3663e3348537225539")]:
        if (here/(name+".msi")).exists():assert p.SHA((here/(name+".msi")).read_bytes())==digest
    codes={}
    for name,status in [("oldInstall",0),("upgrade",0),("downgradeRejected",1603),("repair",1641),("cleanup-"+p.CURRENT,0)]:
        data=(here/(name+".log")).read_bytes()
        log=data.decode("utf-16" if data.startswith(b"\xff\xfe") else "mbcs",errors="replace")
        assert "MainEngineThread is returning "+str(status) in log
        if status==1641:assert "requires a system restart" in log and "is being used" in log
        codes[name]=status
    cold=p.ROOT/"target/endurance-1797762681624"
    sample=json.loads((cold/"samples.jsonl").read_bytes().splitlines()[-1])
    result=dict(msiExit=codes,systemRestart=True,approved=False,offline=True,previousTick=sample["tick"],loads=[])
    hashes={}
    with tempfile.TemporaryDirectory(prefix="sw-interrupted-") as temp:
        root=Path(temp)
        for tag,folder,levels in [(p.PRIOR,"Original",2),(p.CURRENT,"Profile",3),(p.CURRENT,"Endurance",3)]:
            engine=root/tag
            engine.mkdir(exist_ok=True)
            (engine/"Engine.exe").write_bytes(p.payload(tag)["Engine.exe"])
            saves=root/folder/"Soulwild/saves"
            saves.mkdir(parents=True)
            tasks=[]
            long=folder=="Endurance"
            for i in range(1,2 if long else 4):
                for b in range(levels):
                    ext=["json","bak1","bak2"][b]
                    file=f"world.slot{i}.{ext}"
                    src=cold/file.replace("world","check") if long else here/folder/"Soulwild/saves"/file
                    raw=src.read_bytes()
                    hashes[src]=p.SHA(raw)
                    tasks.append((i,b,file,raw))
            def verify(call):
                for i,b,file,raw in tasks:
                    # Load one original generation into a new primary, independently of rotation.
                    dest=saves/f"world.slot{i}.json"
                    if dest.exists() and call()["slot"]==i:call("Load",slot=0,backup=0)
                    dest.write_bytes(raw)
                    ref=json.loads(raw)
                    call("Load",slot=i,backup=0)
                    s=call()
                    assert s["slot"]==i and s["tick"]>=ref["tick"] and s["tick"]-ref["tick"]<=1
                    assert s["voyage"]==ref["voyage"]
                    if long:
                        assert ref["voyage"]["event"]==25 and len(ref["voyage"]["history"])==24
                        if b==0:assert ref["tick"]>=sample["tick"]
                    else:
                        assert s["seed"]==740+i and s["agents"]==ref["agents"]
                        if not b:
                            assert ref["voyage"]["supplies"]==1
                            if tag==p.CURRENT:assert s["agents"][0]["persona"]["name"]==f"Test{i}"
                    result["loads"].append(dict(fixture=folder,slot=i,generation=b,tick=ref["tick"],
                        schema=ref["schema"],sha256=p.SHA(raw),event=ref["voyage"]["event"]))
            desktop.run(engine,root/folder,verify)
    assert all(p.SHA(f.read_bytes())==h for f,h in hashes.items())
    result.update(originalFilesUnchanged=True,script=p.SHA(Path(__file__).read_bytes()),engines={k:p.SHA(p.payload(k)["Engine.exe"]) for k in p.ARCHIVES})
    return result
if __name__=="__main__":
    report=run()
    path=p.ROOT/"knowledge_base/qa/restart-085.json"
    path.write_text(json.dumps(report,indent=2)+"\n",encoding="utf8")
    print("Verified copies",len(report["loads"]))
