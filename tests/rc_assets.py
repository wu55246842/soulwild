"""Reproduce project art, check audio and inventory embedded media locally.
The report does not verify authorship, sign binaries or approve use on Steam.
"""
import argparse,csv,io,json,re,subprocess,tempfile
from pathlib import Path
from package_audit import root,version,save_format,audit,sha

if not __debug__:raise RuntimeError("Assertions required")
tag=version.replace(".","").lstrip("0")
dst=root/f"knowledge_base/qa/rc{tag}-assets.json"
stage=root/f"dist/Soulwild-{version}-playtest"
awards=root/"desktop/achievements"

def run(*args):
    return subprocess.check_output(["node","--v8-pool-size=1",*args],cwd=root,timeout=90).decode("utf8")

def sources():
    files={p.name:p.read_bytes() for p in (root/"ui").iterdir() if p.is_file()}
    assert set(files)=={"index.html","voyage.css","story.js","voyage.js","locale.js"}
    code=b"\n".join(files.values()).decode("utf8")
    assert not re.search(r"(?i)@font-face|@import|url\s*\(|(?:\b|[.])src\s*=|data:(?:image|audio|video)/|new\s+(?:Image|Audio)\s*\(",code)
    fonts=["Microsoft YaHei UI","STSong","Georgia","monospace","sans-serif","serif"]
    assert all(font.lower() in code.lower() for font in fonts)
    for fn in ["banner","harborVista","stationArt","portArt","villageSprites","supplyArt","trophyIcon","chime","audioOn"]:
        assert "function "+fn+"(" in code,fn
    manifest={name:sha(blob) for name,blob in files.items()}
    return manifest,fonts

def exercise():
    manifest,fonts=sources()
    catalog=(awards/"catalog.csv").read_bytes()
    entries=list(csv.DictReader(io.StringIO(catalog.decode("utf-8-sig"))))
    names=[x["api_name"] for x in entries]
    assert len(names)==len(set(names))==40 and all(all(row.values()) for row in entries)
    expected={n+s+".png" for n in names for s in ("","_locked")}|{"catalog.png"}
    assert {x.name for x in awards.iterdir()}==expected|{"catalog.csv"}
    with tempfile.TemporaryDirectory(prefix="sw-icons-") as scratch:
        run("desktop/award_art.cjs",scratch)
        icons={}
        for name in sorted(expected):
            original=(awards/name).read_bytes()
            assert (Path(scratch)/name).read_bytes()==original,name
            if name!="catalog.png":
                assert original[:8]==b"\x89PNG\r\n\x1a\n" and original[16:24]==b"\0\0\0@\0\0\0@"
            icons[name]=sha(original)
        assert len(set(icons.values()))==81
    assert "PASS" in run("tests/harbor_art.cjs")
    panels=sha((root/"target/rc-harbors.png").read_bytes())
    raw=run("tests/audio.cjs","--worktree","--report-local")
    mix=json.loads(next(x[6:] for x in raw.splitlines() if x.startswith("MIXES ")))
    assert mix.pop("engine")=="development" and mix["ui"]==manifest["voyage.js"]
    assert len(mix["runs"])==19 and mix["sampleRate"]==48000
    peak=max(x["peak"] for x in mix["runs"].values())
    assert 0<peak<1 and all(mix["runs"][s]["peak"]==0 for s in ("muted","hidden"))
    print("PASS",len(icons)-1,"icons, 15 harbor views, 19 reference mixes, maximum peak",peak)
    return dict(ui=manifest,systemFontReferences=fonts,previewAchievementImages=icons,achievementLabels=sha(catalog),
                catalog=names,skylineSheet=panels,referenceOnly=mix,hardwareListening=False,rightsReview=False)

def verify(record=False):
    package=audit(stage)
    assert json.loads((root/f"knowledge_base/qa/rc{tag}-package.json").read_bytes())==package
    review=json.loads((stage/"review.json").read_bytes())
    info=exercise()
    assert all(review["sources"]["ui/"+path]==digest for path,digest in info["ui"].items())
    assert sorted(info["catalog"])==sorted(review["achievements"])
    assert info["achievementLabels"]==review["sources"]["desktop/achievements/catalog.csv"]
    report=dict(version=version,saveFormat=save_format,archive=package["zipSha256"],engine=package["files"]["Engine.exe"],
                scripts={f:sha((root/f).read_bytes()) for f in ("tests/rc_assets.py","tests/audio.cjs","tests/harbor_art.cjs","desktop/award_art.cjs")},
                media=info,releaseApproved=False)
    if record:dst.write_bytes((json.dumps(report,indent=2)+"\n").encode())
    assert json.loads(dst.read_bytes())==report

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    mode=parser.add_mutually_exclusive_group()
    mode.add_argument("--record",action="store_true")
    mode.add_argument("--worktree",action="store_true")
    args=parser.parse_args()
    if args.worktree:exercise()
    else:verify(args.record)
