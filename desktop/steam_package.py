"""Create a Windows playtest and isolated preview-only SteamPipe tree. No network or uploads."""
from pathlib import Path
import argparse, hashlib, json, os, re, subprocess, zipfile

root=Path(__file__).resolve().parents[1]
version="0.37.7"
save_format=int(re.findall(r"^pub const LATEST: u32 = (\d+);$",(root/"src/storage.rs").read_text(encoding="utf8"),re.M)[0])
ids=["FIRST_CHOICE","LANDFALL","TWELVE","NEW_LIFE","TRADE_WINDS","FIVE_TOWNS","DELVER","FIVE_CROWNS","LONG_TIDE","DEEP_LIGHT","CAVE_SMITH","CAVE_GIFT","THREE_DEPTHS","CHARTERED","NINE_BEACONS","RUBBING","LIFELINE","KEEP_WORD","BUILDER","UNDERTOW","NEW_SEASON","PORT_CALL","REOPEN","STORM_RUN","REFUGE","LESSON","THREE_GENERATIONS","GRADUATE","HEIR","MEDIATOR","EMBASSY","COMMONWEALTH","METROPOLIS","FIELD_MEDIC","MASTERWORK","VETERAN","SUPPLY_ORDER","PUBLIC_WORK","ALL_CAUSES","TWO_WAYS"]


def notices():
    packages=json.loads(subprocess.check_output(["cargo","metadata","--offline","--locked",
        "--format-version=1","--filter-platform","x86_64-pc-windows-msvc"],cwd=root))["packages"]
    parts=[]
    def add(name,f):
        parts.append("\n\n--- "+name+" / "+f.name+" ---\n"+f.read_text(encoding="utf8",errors="replace"))
    for p in sorted(packages,key=lambda p:p["name"]):
        if not p["source"]:continue
        base=Path(p["manifest_path"]).parent
        files=[f for f in base.rglob("*") if f.is_file() and
               f.name.lower().startswith(("license","copying","notice"))]
        if not files:raise ValueError(p["name"])
        for f in sorted(files):
            if not f.resolve().is_relative_to(base.resolve()):raise ValueError(p["name"])
            title=p["name"]+" "+p["version"]
            if f.parent!=base:title+=" ("+f.parent.relative_to(base).as_posix()+")"
            add(title,f)
    nuget=Path(os.environ.get("NUGET_PACKAGES",Path.home()/".nuget"/"packages"))
    for lib,files in {"microsoft.web.webview2/1.0.3650.58":["LICENSE.txt","NOTICE.txt"],
        "microsoft.netcore.app.runtime.win-x64/8.0.21":["LICENSE.TXT","THIRD-PARTY-NOTICES.TXT"],
        "microsoft.windowsdesktop.app.runtime.win-x64/8.0.21":["LICENSE"]}.items():
        for f in files:add(lib,nuget/lib/f)
    add("Facepunch.Steamworks 2.3.3",root/"desktop/Facepunch-LICENSE.txt")
    return "".join(parts).encode()


def scripts(app=None,depot=None):
    if (app is None)!=(depot is None):raise ValueError("Supply both IDs")
    for n in (app,depot):
        if n is not None and (not 0<n<2**32 or n==480):raise ValueError("Invalid Steam ID")
    return f'''"AppBuild"
{{
    "AppID" "{app or '@APP_ID@'}"
    "Desc" "Soulwild {version} preview"
    "Preview" "1"
    "BuildOutput" "../output"
    "ContentRoot" "../content"
    "Depots"
    {{
        "{depot or '@DEPOT_ID@'}"
        {{
            "FileMapping" {{ "LocalPath" "*" "DepotPath" "." "Recursive" "0" }}
        }}
    }}
}}
'''


def assemble(app,depot,tag):
    pipe=scripts(app,depot)
    if len(set(ids))!=40 or len(ids)!=40:raise ValueError("Invalid catalog")
    if not (root/"desktop/Soulwild.csproj").read_text().count("<Version>"+version+"</Version>")==1:
        raise ValueError("Launcher version mismatch")
    if not re.fullmatch(r"[a-z0-9-]+",tag):raise ValueError("Invalid build tag")
    name="Soulwild-"+version+"-"+tag
    dst=root/"dist"/name
    archive=dst.with_suffix(dst.suffix+".zip")
    if dst.exists() or archive.exists():raise FileExistsError("Use a fresh --tag")
    win=root/"target/steam-win"
    launcher=win/"Soulwild.exe"
    subprocess.run([launcher,"--platform-check"],check=True,timeout=25)
    for path in ("desktop/SteamBridge.cs","src/society.rs","ui/voyage.js"):
        text=(root/path).read_text(encoding="utf8")
        if any('"'+i+'"' not in text for i in ids):raise ValueError(path)
    files={"Soulwild.exe":launcher.read_bytes(),"Engine.exe":(root/"target/release/soulwild.exe").read_bytes(),
           "LICENSE.txt":(root/"LICENSE").read_bytes(),"ThirdParty.txt":notices(),
           "PLAY.txt":(f"Soulwild {version} / Windows x64 · WebView2 Runtime\n"
             "解压后运行 Soulwild.exe。请先备份旧存档，选择空槽开启完整旅程，按 O 进入外岛航图。\n"
             "Extract and run Soulwild.exe. Back up old saves, start a full voyage in an empty slot and press O to chart the outer islands.\n"
             "启动器首次发现已有存档时按版本自动备份。按住 Shift 启动或使用 --backups 可备份及恢复全部槽位。\n"
             "The launcher backs up existing saves once per version. Hold Shift at launch or use --backups to back up or restore all slots.\n"
             "备份在当前资料目录的 Snapshots 文件夹，请另存到其他磁盘。恢复后重新启动。请勿删除 snapshot.pending。\n"
             "Keep a second copy of Snapshots on another drive. Relaunch after restore. Keep snapshot.pending if interrupted.\n"
             "按 G 查看指南，在群岛议会的世界管理中批准扩建，暂停后在委托中查看港口来信。\n"
             "Press G for help. Authorize growth under Council > World. Pause and read port letters under Requests.\n"
             "第一幕选择后按 G 打开引航图，第二幕后可分派三人救援。管理模式下暂停操作。按空格暂停或继续。\n"
             "Press G after scene 1 for Pilot charts and after scene 2 for Crew rescue. Pause in Manage mode. Space pauses or resumes.\n"
             "引航时用方向键移动，W 等潮，Z 撤回。点亮全部浮标再进入灯塔。三人救援中每轮选一组领队与支援，完成三条任务线。\n"
             "At sea use the arrows, W to wait and Z to undo. Light all buoys and reach the lighthouse. In Crew rescue choose a lead and support each turn to clear three lanes.\n"
             "若提示保存失败，请检查存档目录与空间，重试成功后再继续。保存退出后再移动文件。内部试玩版，未签名。\n"
             "On a save error check the folder and free space, then retry. Save and quit before moving files. Unsigned internal playtest.\n"
             f"格式 {save_format}。回退请恢复升级前的完整副本，并使用对应旧程序。\n"
             f"Save format {save_format}. For rollback, restore the complete pre-upgrade copy with the older game.\n"
             "%LOCALAPPDATA%\\Soulwild\\saves · Offline by default. No API key required.\n").encode()}
    runtime=(win/"steam_api64.dll").read_bytes()
    for n,b in {**files,"steam_api64.dll":runtime}.items():
        if any(str(p).encode(enc) in b for p in (root,Path.home()) for enc in ("utf8","utf-16-le")):
            raise ValueError(n)
        token=rb"(?i)sk-(?:or-)?[a-z0-9_-]{20,}|gh[pousr]_[a-z0-9_]{20,}|github_pat_[a-z0-9_]{20,}|-----BEGIN [A-Z ]*PRIVATE KEY|Bearer [a-z0-9_.-]{23,}"
        # Scan ASCII and both alignments of UTF-16LE/BE without joining
        # unrelated NUL-terminated binary symbols into artificial strings.
        if re.search(token,b):raise ValueError(n)
        for part in re.finditer(rb"(?:[\x20-\x7e]\0){19,}[\x20-\x7e]",b):
            if re.search(token,part.group()[::2]):raise ValueError(n)
    digest=lambda b:hashlib.sha256(b).hexdigest()
    content=dst/"content"
    content.mkdir(parents=True)
    with zipfile.ZipFile(archive,"x",zipfile.ZIP_DEFLATED,compresslevel=3) as z:
        for n,b in files.items():
            z.writestr(name+"/"+n,b)
            (content/n).write_bytes(b)
    with zipfile.ZipFile(archive) as z:
        for n,b in files.items():
            if z.read(name+"/"+n)!=b:raise ValueError(n)
    # Valve's runtime stays outside the standalone ZIP and version control.
    (content/"steam_api64.dll").write_bytes(runtime)
    if app:(content/"soulwild.steam.json").write_text(json.dumps({"appId":app}))
    (dst/"scripts").mkdir()
    (dst/"output").mkdir()
    (dst/"scripts"/("app_build.vdf" if app else "app_build.vdf.in")).write_text(pipe)
    versioned=["desktop/SaveVault.cs","desktop/BackupWindow.cs","desktop/Program.cs","desktop/SteamBridge.cs","desktop/Soulwild.csproj","desktop/packages.lock.json",
               "desktop/steam_package.py","desktop/Facepunch-LICENSE.txt","desktop/achievements/catalog.csv","Cargo.toml","Cargo.lock","LICENSE"]
    versioned.extend(str(f.relative_to(root).as_posix()) for d in ("src","ui") for f in (root/d).glob("*") if f.is_file())
    versioned.append("desktop/award_art.cjs")
    versioned.extend(p.relative_to(root).as_posix() for p in (root/"desktop/achievements").glob("*.png"))
    config={"version":version,"saveFormat":save_format,"previewOnly":True,
            "sources":{n:digest((root/n).read_bytes()) for n in sorted(versioned)},
            "root":"WinAppDataLocal","subdirectory":"Soulwild/steam/{Steam3AccountID}/saves",
            "patterns":["world.json"]+["world.slot%d.json"%n for n in range(1,4)],"recursive":False,
            "achievements":ids,"launch":"Soulwild.exe","sha256":{p.name:digest(p.read_bytes()) for p in content.iterdir()},
            "zipSha256":digest(archive.read_bytes())}
    (dst/"review.json").write_text(json.dumps(config,indent=2)+"\n")
    print(archive,config["zipSha256"])


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("--app",type=int)
    p.add_argument("--depot",type=int)
    p.add_argument("--tag",default="playtest")
    args=p.parse_args()
    assemble(args.app,args.depot,args.tag)
