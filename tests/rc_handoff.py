"""Assemble separate offline player, moderator and build-lab folders. Never sends files."""
from pathlib import Path
import argparse,hashlib,json,re,sys,tempfile,zipfile
from rc_pipeline import plan,work,logs
from rc_readiness import report,prefix,qa
from package_audit import root,version,save_format,audit
from build_lab import copy_project
from rc_viewer import collect,verify as check_media,dest as media_folder
if not __debug__:raise RuntimeError("Enable assertions")

dest=root/"dist"/("Soulwild-"+version+"-internal")
expected_members={"Engine.exe","Soulwild.exe","PLAY.txt","ThirdParty.txt","LICENSE.txt"}
def sha(b):return hashlib.sha256(b).hexdigest()
def read(name):return json.loads((qa/(prefix+name+".json")).read_bytes())

def ledger():
    steps=[json.loads(line) for line in (work/"steps.jsonl").read_bytes().splitlines()]
    assert [r["name"] for r in steps]==[name for name,cmd,env in plan()]
    for r in steps:
        f=work/(r["name"]+".log")
        assert r["exit"]==0 and r["seconds"]>=0 and r["log"]==sha(f.read_bytes())
        if r["name"] in logs:assert r["log"]==sha((root/"target"/f.name).read_bytes())
    return steps

def source_bundle(lab):
    # Only the precise build_lab whitelist. Never enumerate the user's workspace.
    with tempfile.TemporaryDirectory(prefix="sw-sources-") as tmp:
        project=Path(tmp)/"game"
        copy_project(root,project,lab)
        path=project.with_suffix(".zip")
        with zipfile.ZipFile(path,"x") as z:
            for name in sorted([*lab["sources"],"LICENSE"]):
                data=(root/"LICENSE" if name=="LICENSE" else project/name).read_bytes()
                assert not re.search(rb"(?i)sk-(?:or-)?[a-z0-9_-]{20,}|gh[pousr]_[a-z0-9_]{20,}|github_pat_[a-z0-9_]{20,}|-----BEGIN [A-Z ]*PRIVATE KEY|Bearer [a-z0-9_.-]{23,}",data),name
                z.writestr(zipfile.ZipInfo("game/"+name),data,zipfile.ZIP_DEFLATED)
        with zipfile.ZipFile(path) as z:
            assert z.testzip() is None
            assert len(z.namelist())==1+len(lab["sources"])
            assert all(sha(z.read("game/"+k))==v for k,v in lab["sources"].items())
            assert z.read("game/LICENSE")==(root/"LICENSE").read_bytes()
        return path.read_bytes()

def files():
    state=report()
    assert state==read("readiness") and not state["candidate"] and not state["releaseApproved"]
    steps=ledger()
    board=read("field")
    package=read("package")
    assert version==state["version"] and save_format==state["saveFormat"]
    bundle=root/"dist"/f"Soulwild-{version}-playtest.zip"
    assert bundle.name==package["archive"] and audit(bundle.with_suffix(""))==package
    kit=bundle.with_name(bundle.stem+"-field-kit.zip")
    player=bundle.read_bytes()
    moderator=kit.read_bytes()
    assert sha(player)==state["archive"] and sha(moderator)==board["kit"]
    with zipfile.ZipFile(bundle) as z:
        assert sorted(z.namelist())==sorted(bundle.stem+"/"+name for name in expected_members)
        assert sha(z.read(bundle.stem+"/Engine.exe"))==state["engine"]
    with zipfile.ZipFile(kit) as z:
        assert sorted(z.namelist())==sorted(board["files"])
        assert all(sha(z.read(k))==v for k,v in board["files"].items())
        lab=json.loads(z.read("build-check.json"))
        assert lab["archive"]==state["archive"] and lab["engine"]==state["engine"] and lab["version"]==version
    src=source_bundle(lab)
    check_media(media_folder,*collect())
    data={"player/"+bundle.name:player,"moderator/"+kit.name:moderator,"lab/engine-source.zip":src}
    instructions=f"""Soulwild {version} · Windows x64 · 内部试玩，未签名，未获商业发行批准
未关闭的重要问题包括 {', '.join(state["blockers"])}。核实来源后使用。所有目录仅供本地核验。
{"本版限故障复现。传承和新季存读存在已知故障，不要分发或使用个人档。" if "SW-0007" in state["blockers"] else "升级前先备份存档，保留旧版并分目录解压。"}

player 只放游戏包，提供给试玩者时只使用这一份。准备空白账号、新目录及 WebView2 Runtime。退出旧程序，先保护已有个人存档。解压后运行 Soulwild.exe。无需密钥。

moderator 仅供主持人。先阅读套件内的 START.md。独立参与者不要提前看复核视频或评分规则。原始记录和证据只保存在受控电脑，保留空白母版。

lab 仅供独立构建机。解压 engine-source.zip 后将 game 子目录作为 build_lab.py 的源码路径。提供 Rust 引擎、测试、界面和锁文件，不含依赖缓存及桌面启动器源码。请从已核对的版本仓库取得完整工程。隔离构建和长稳为两项独立工作，不要在开发机执行。不要使用旧 MSI。

核对 SHA256SUMS.txt 与独立可信来源的指纹。清单只能帮助发现传输变动。不要将现场日志、账号或签名凭据放入此目录。
"""
    data["START.txt"]=instructions.encode()
    data["SHA256SUMS.txt"]="".join(sha(b)+"  "+path+"\n" for path,b in sorted(data.items())).encode()
    return data,dict(version=version,engine=state["engine"],archive=state["archive"],saveFormat=save_format,
        steps=[dict(name=s["name"],seconds=s["seconds"],exit=s["exit"]) for s in steps],releaseApproved=False,
        buildLabInputs=len(lab["sources"]),humanTrials=0,independentBuild=False,files={k:sha(v) for k,v in data.items()},
        driver={p.name:sha(p.read_bytes()) for p in [Path(__file__),*(root/"tests"/f for f in
        ("rc_pipeline.py","rc_viewer.py","review_viewer.cjs","review_viewer.html"))]})

def verify(d,data):
    assert d.resolve()==d and d.is_dir()
    entries=list(d.rglob("*"))
    assert all(f.resolve()==f for f in entries)
    assert {f.relative_to(d).as_posix() for f in entries}==set(data)|{"lab","player","moderator"}
    assert all((d/name).read_bytes()==b for name,b in data.items())

def create(d,data):
    assert not d.exists()
    with tempfile.TemporaryDirectory(dir=d.parent) as tmp:
        stage=Path(tmp)/"handoff"
        for path,b in data.items():
            f=stage/path
            f.parent.mkdir(parents=True,exist_ok=True)
            with f.open("xb") as out:out.write(b)
        verify(stage,data)
        stage.rename(d)

def self_test():
    data={"player/test.zip":b"test","lab/test.zip":b"test","moderator/test.zip":b"test"}
    with tempfile.TemporaryDirectory() as tmp:
        d=Path(tmp).resolve()/"new"
        create(d,data)
        verify(d,data)
        for f in [d/"player"/"other.txt",d/"lab"/"test.zip"]:
            f.write_bytes(b"wrong")
            try:verify(d,data)
            except AssertionError:pass
            else:raise AssertionError("Corrupt or extra input accepted")
            if f.name=="other.txt":f.unlink()

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    mode=parser.add_mutually_exclusive_group()
    mode.add_argument("--create",action="store_true")
    mode.add_argument("--self-test",action="store_true")
    args=parser.parse_args()
    self_test()
    if args.self_test:
        print("PASS rejects extra files and corrupted lab input")
        sys.exit(0)
    data,record=files()
    path=qa/(prefix+"handoff.json")
    if args.create and not dest.exists():create(dest,data)
    verify(dest,data)
    if args.create and not path.exists():
        with path.open("xb") as f:f.write((json.dumps(record,indent=2)+"\n").encode())
    assert read("handoff")==record
    print("PASS local player, moderator and lab folders. No external transfer or approval.")
