"""Check the shipping utility, frozen game, prior package, and the isolated regression record."""
import re,zipfile,json
from collections import Counter
from pathlib import Path
from test_manager import p,report,measure,prior,OUTPUT
def verify():
    p.require(__debug__,"Assertions required")
    record=json.loads(report.read_bytes())
    assert record["version"]==p.CURRENT and record["archives"]==p.ARCHIVES
    assert record["scripts"]==measure()
    for version in p.ARCHIVES:p.payload(version)
    assert p.SHA(prior.read_bytes())==record["priorManager"]
    raw=OUTPUT.read_bytes()
    assert len(raw)==record["bytes"] and p.SHA(raw)==record["sha256"]
    assert raw.count((p.DIST/("Soulwild-"+p.CURRENT+".zip")).read_bytes())==1
    assert not any(record[k] for k in ("models","ui","approved","systemInstaller","realProfile"))
    assert record["desktopStarts"]==5 and len(record["events"])==51
    assert record["simulatedInterruptions"]==["ready","gap","done"]
    for stage in record["simulatedInterruptions"]:
        assert record["events"][stage+"Interruption"]=="refused" and record["events"][stage+"Recovery"]=="ok"
    for step in ("changedOriginal","changedAfterSwap","unknownSave","corruptSeason","missingSeason",
                 "pendingStopsUpdate","brokenRecord","unknownFileRemove","busy"):
        assert record["events"][step]=="refused"
    for step in ("upgrade","rollback","switchBack","repair","zipRestore","newReturn","final"):
        assert record["events"][step]=="ok"
    for name,n in (("original",1),("updated",2)):
        files=record[name]
        assert len([k for k in files if ".season-" in k])==n
        assert all(f"world.slot{i}.json" in files for i in (1,2,3))
    for k,v in record["original"].items():
        if ".season-" in k:assert record["updated"][k]==v
    guide="knowledge_base/33-recovery.md"
    names=sorted([*record["scripts"],"installer/rounds/evidence.py",guide,"knowledge_base/qa/manager-086.json","LICENSE"])
    data={n:(p.ROOT/n).read_bytes() for n in names}
    for content in data.values():
        assert not re.search(rb"sk-(?:or-)?[a-zA-Z0-9_-]{24,}",content)
        assert str(p.ROOT).encode() not in content and str(Path.home()).encode() not in content
    assert record["sha256"].encode() in data[guide]
    dest=OUTPUT.with_name(OUTPUT.stem+"-evidence.zip")
    if not dest.exists():
        with zipfile.ZipFile(dest,"x",compression=zipfile.ZIP_DEFLATED) as z:
            for n,content in data.items():z.writestr(n,content)
    with zipfile.ZipFile(dest) as z:
        assert z.namelist()==names and z.testzip() is None and all(z.read(n)==data[n] for n in names)
    print(Counter(record["events"].values()),"evidence",p.SHA(dest.read_bytes()),len(names),"files")
if __name__=="__main__":verify()
