"""Cross-check the exact detached utility, recovery report and frozen game before sharing local evidence."""
import sys, json, zipfile, re
from collections import Counter
from pathlib import Path
import build, package as p
def verify():
    p.require(__debug__,"Assertions required")
    qa=p.ROOT/"knowledge_base/qa"
    a=json.loads((qa/"manager-085.json").read_bytes())
    b=json.loads((qa/"restart-085.json").read_bytes())
    raw=build.OUTPUT.read_bytes()
    assert len(raw)==a["bytes"] and p.SHA(raw)==a["sha256"]
    assert a["archives"]==p.ARCHIVES and raw.count((p.DIST/("Soulwild-"+p.CURRENT+".zip")).read_bytes())==1
    assert b["engines"]=={v:p.SHA(p.payload(v)["Engine.exe"]) for v in p.ARCHIVES}
    assert a["scripts"]["recovery.py"]==b["script"]
    assert a["scripts"].keys()=={"test_manager.py","Manager.cs","build.py","package.py","recovery.py"}
    for name,h in a["scripts"].items():assert h==p.SHA((build.HERE/name).read_bytes())
    assert not a["releaseApproved"] and not a["uiTested"] and not a["realProfile"] and not b["approved"]
    assert a["starts"]==5 and a["slots"]==3 and not a["modelCalls"]
    assert Counter(a["events"].values())=={"ok":14,"refused":12}
    assert b["systemRestart"] and b["msiExit"]["repair"]==1641 and b["originalFilesUnchanged"]
    assert len(b["loads"])==18 and len(set((x["fixture"],x["slot"],x["generation"]) for x in b["loads"]))==18
    assert [x["tick"] for x in b["loads"] if x["fixture"]=="Endurance"]==[13392,13380,13368]
    log=p.ROOT/"target/endurance-1797762681624/samples.jsonl"
    if log.exists():
        last=json.loads(log.read_bytes().splitlines()[-1])
        assert last["tick"]==b["previousTick"] and last["history"]==24
    files=["installer/"+n for n in a["scripts"]]+["installer/evidence.py","knowledge_base/qa/manager-085.json",
        "knowledge_base/qa/restart-085.json","knowledge_base/31-installation.md","tests/desktop_update.py","tests/upgrade.py","LICENSE"]
    data={n:(p.ROOT/n).read_bytes() for n in files}
    for content in data.values():
        assert not re.search(rb"sk-(?:or-)?[a-zA-Z0-9_-]{24,}",content)
        assert str(p.ROOT).encode() not in content and str(Path.home()).encode() not in content
    assert a["sha256"].encode() in data["knowledge_base/31-installation.md"]
    path=p.DIST/("Soulwild-"+p.CURRENT+"-manager-evidence.zip")
    if not path.exists():
        with zipfile.ZipFile(path,"x",compression=zipfile.ZIP_DEFLATED) as z:
            for n,content in data.items():z.writestr(n,content)
    with zipfile.ZipFile(path) as z:
        assert z.namelist()==files and z.testzip() is None
        assert all(z.read(n)==content for n,content in data.items())
    print("Manager",a["sha256"],"Evidence",p.SHA(path.read_bytes()),"Files",len(files))
if __name__=="__main__":verify()
