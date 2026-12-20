"""Freeze a verified source and QA snapshot without world files, caches or credentials."""
from pathlib import Path
import hashlib
import json
import re
import zipfile
from verify_release import check, root, kb

def digest(raw):
    return hashlib.sha256(raw).hexdigest()

def freeze():
    evidence=check()
    version=evidence["version"]
    assert re.fullmatch(r"[0-9.]+-preview",version)
    inventory=json.loads((kb/"preview-inventory.json").read_text())
    files={root/name for name in inventory["sourceFiles"]}
    files.add(root/"desktop/versioned_launcher.py")
    revised=kb/"qa/launcher-085.json"
    revision=version=="0.8.5-preview" and revised.is_file()
    if revision:
        files.update({revised,root/"desktop/revise_launcher.py"})
    for name in [".gitignore","README.md","LICENSE","Play.cmd","setup-model.ps1","desktop/package.py",
                 "knowledge_base/index.html","knowledge_base/build.py","knowledge_base/PLAY.txt","knowledge_base/routes.html","tests/routes.tpl",
                 "knowledge_base/playtest.html","knowledge_base/playtest-template.csv","knowledge_base/balance-before.json"]:
        files.add(root/name)
    for pattern in ["tests/*.py","tests/*.cjs","tests/policy/*.rs","tests/policy/*.py",
                    "knowledge_base/*.md","knowledge_base/preview-*.json"]:
        files.update(root.glob(pattern))
    for name in ["preview-long-run.json","experimental-capacity-with-ships-only.json"]:
        files.add(kb/"versions/0.4.0"/name)
    files.add(kb/"versions/0.6.0/preview-long-run.json")
    files.add(kb/"versions/0.8.0/availability.py")
    for item in ("crews","restock","availability"):
        files.add(kb/"versions/0.8.0"/("preview-"+item+".json"))
    files.add(kb/"experiment-guild.json")
    files.add(kb/"campaign-audit.json")
    files.update({kb/"scene-sheet.png", kb/"music-sampler.wav"})
    files.update(kb/"field-kit"/n for n in ["START.md","devices.csv","display.csv","sessions.csv","review.py"])
    files.update(kb/"qa"/n for n in ["README.md","endurance_review.py","test_review.py"])
    package=root/"dist"/("Soulwild-"+version)
    target=package.with_name(package.name+("-source-r2.zip" if version in {"0.4.0-preview","0.8.2-preview","0.8.3-preview"} else "-source.zip"))
    report=json.loads((kb/"preview-verification.json").read_text())
    if revision:
        target=package.with_name(package.name+"-r2-source.zip")
    assert report["syntheticCampaigns"]==len(json.loads((kb/"preview-routes.json").read_text())["runs"])==36
    for field in ["engine","archive","mainOptions","httpEvents","migrationAndRollback","syntheticCampaigns","syntheticTotals","manualStages","accelerated","watch","guildComparison","guildUpgrade","guildRecoveredAt","supplyUpgrade","shipmentRestoredAt"]:
        assert report[field]==evidence[field]
    for field in ["delivery","decisions","campaignAudit","pledges","referenceMixes","referencePeak"]:
        assert report[field]==evidence[field]
    contents={}
    for p in sorted(files):
        rel=p.relative_to(root).as_posix()
        if rel=="knowledge_base/preview-rebuild.json":
            continue # Produced only after this immutable archive exists.
        assert p.resolve().is_relative_to(root) and not p.is_symlink()
        assert not set(p.parts).intersection({"saves","target","runtime",".git","dist"})
        data=p.read_bytes()
        assert not re.search(rb"sk-(?:or-)?[a-zA-Z0-9_-]{24,}|-----BEGIN [A-Z ]*PRIVATE KEY-----",data),rel
        assert str(Path.home()).encode().lower() not in data.lower(),rel
        contents[rel]=data
    manifest=dict(version=version,playtest=evidence["archive"],engine=evidence["engine"],
        files={key:digest(data) for key,data in contents.items()})
    if revision:
        record=json.loads(revised.read_bytes())
        assert record["original"]==evidence["archive"] and record["engine"]==evidence["engine"]
        manifest["revision2"]=record["archive"]
        for file,value in record["scripts"].items():
            assert manifest["files"][file]==value
    contents["snapshot.json"]=json.dumps(manifest,indent=2).encode()
    if not target.exists():
        with zipfile.ZipFile(target,"x",zipfile.ZIP_DEFLATED) as z:
            for rel,raw in contents.items():
                z.writestr("soulwild/"+rel,raw)
    with zipfile.ZipFile(target) as z:
        assert z.testzip() is None
        stored=json.loads(z.read("soulwild/snapshot.json"))
        assert stored["engine"]==manifest["engine"] and stored["playtest"]==manifest["playtest"]
        assert set(z.namelist())=={"soulwild/"+p for p in stored["files"]}|{"soulwild/snapshot.json"}
        for f,sha in stored["files"].items():
            assert digest(z.read("soulwild/"+f))==sha
        for f,sha in inventory["sourceFiles"].items():
            assert stored["files"][f]==sha
        assert json.loads(z.read("soulwild/knowledge_base/preview-verification.json"))["syntheticCampaigns"]==36
    print(target.name,len(stored["files"]),digest(target.read_bytes()))

if __name__=="__main__":
    freeze()
