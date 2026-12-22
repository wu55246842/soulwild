"""Bind a particular offline playtest ZIP to its source, license texts and measured runs."""
import argparse, hashlib, json, os, re, subprocess, sys, zipfile
from pathlib import Path
from inventory import sections,root
from component_inventory import locked_crates,check_crate,desktop_packages

if not __debug__:raise RuntimeError("Enable assertions")
sys.path.insert(0,str(root/"desktop"))
from steam_package import version,save_format

def sha(data):return hashlib.sha256(data).hexdigest()

def audit_notices(content):
    entries=sections((content/"ThirdParty.txt").read_text(encoding="utf8"))
    checked={}
    def verify(title,folder,names):
        assert names and title not in checked
        row={}
        for name in sorted(names):
            raw=(folder/name).read_text(encoding="utf8").strip()
            assert entries[title+" / "+name]==raw and len(raw)>100
            row[name]=sha(raw.encode())
        checked[title]=row
    metadata=json.loads(subprocess.check_output(["cargo","metadata","--offline","--locked","--format-version=1",
        "--filter-platform","x86_64-pc-windows-msvc"],cwd=root))
    checksums=locked_crates()
    dependencies=[]
    for p in sorted(metadata["packages"],key=lambda x:(x["name"],x["version"])):
        if not p["source"]:continue
        row=check_crate(p,checksums,entries)
        for token,value in row["notices"].items():
            key,filename=token.rsplit(" / ",1)
            group=checked.setdefault(key,{})
            assert filename not in group
            group[filename]=value
        dependencies.append(row)
    rust=len(dependencies)
    locks=json.loads((root/"desktop/packages.lock.json").read_bytes())["dependencies"]["net8.0-windows7.0"]
    packages=Path(os.environ.get("NUGET_PACKAGES",Path.home()/".nuget/packages"))
    for key in ("Microsoft.Web.WebView2","Microsoft.NET.ILLink.Tasks","Facepunch.Steamworks"):
        archive=key.lower()+"."+locks[key]["resolved"]+".nupkg"
        path=packages/key.lower()/locks[key]["resolved"]/archive
        import base64
        # Lock files describe NuGet content. Check the signed archive bytes separately.
        assert json.loads((path.parent/".nupkg.metadata").read_bytes())["contentHash"]==locks[key]["contentHash"]
        assert base64.b64encode(hashlib.sha512(path.read_bytes()).digest()).decode()==path.with_suffix(".nupkg.sha512").read_text().strip(),key
        with zipfile.ZipFile(path) as z:
            assert z.testzip() is None
            for name in z.namelist():
                if name.endswith(".dll") or name.lower() in ("license.txt","notice.txt"):
                    local=(path.parent/name).resolve()
                    assert local.is_relative_to(path.parent.resolve()) and local.read_bytes()==z.read(name),name
    web=locks["Microsoft.Web.WebView2"]["resolved"]
    steam=locks["Facepunch.Steamworks"]["resolved"]
    win=locks["Microsoft.NET.ILLink.Tasks"]["resolved"]
    for title,names in [(f"microsoft.web.webview2/{web}",["LICENSE.txt","NOTICE.txt"]),
                        (f"microsoft.netcore.app.runtime.win-x64/{win}",["LICENSE.TXT","THIRD-PARTY-NOTICES.TXT"]),
                        (f"microsoft.windowsdesktop.app.runtime.win-x64/{win}",["LICENSE"])]:
        verify(title,packages/title,names)
    verify("Facepunch.Steamworks "+steam,root/"desktop",["Facepunch-LICENSE.txt"])
    assert (packages/f"facepunch.steamworks/{steam}/content/steam_api64.dll").read_bytes()==(content/"steam_api64.dll").read_bytes()
    assert len(entries)==sum(map(len,checked.values()))
    packages_used=desktop_packages(version,packages,locks,checked)
    return {"componentInventory":{"cargo":dependencies,"desktop":packages_used,
            "valveRuntime":"preview-tree-only; rights review pending",
            "scripts":{f:sha((root/"tests"/f).read_bytes()) for f in ["component_inventory.py","package_audit.py","inventory.py"]}},
            "rust":rust,"noticeCount":len(entries),"noticeDigest":sha(json.dumps(checked,sort_keys=True).encode()),
            "noticeGroups":sorted(checked),"lockedNugetArchives":3}

def audit(stage):
    info=json.loads((stage/"review.json").read_bytes())
    assert info["version"]==version and info["saveFormat"]==save_format and info["previewOnly"] is True
    content=stage/"content"
    archive=stage.with_name(stage.name+".zip")
    digest=sha(archive.read_bytes())
    assert info["zipSha256"]==digest
    files=info["sha256"]
    assert sorted(files)==sorted(f.name for f in content.iterdir())
    members={"Engine.exe","Soulwild.exe","PLAY.txt","ThirdParty.txt","LICENSE.txt"}
    assert set(files)==members|{"steam_api64.dll"}
    with zipfile.ZipFile(archive) as z:
        assert sorted(z.namelist())==sorted(stage.name+"/"+path for path in members)
        for file,expected in files.items():
            data=(content/file).read_bytes()
            assert sha(data)==expected
            if file in members:assert data==z.read(stage.name+"/"+file)
    assert files["Engine.exe"]==sha((root/"target/release/soulwild.exe").read_bytes())
    assert files["Soulwild.exe"]==sha((root/"target/steam-win/Soulwild.exe").read_bytes())
    assert files["LICENSE.txt"]==sha((root/"LICENSE").read_bytes())
    for folder in ["src","ui"]:
        assert all(p.relative_to(root).as_posix() in info["sources"] for p in (root/folder).iterdir() if p.is_file())
    for path,expected in info["sources"].items():
        file=(root/path).resolve()
        assert file.is_relative_to(root) and sha(file.read_bytes())==expected
    guide=(content/"PLAY.txt").read_text(encoding="utf8")
    assert f"格式 {save_format}。" in guide and f"Save format {save_format}." in guide
    assert all(label in guide for label in ("引航图","三人救援","Pilot charts","Crew rescue"))
    assert len(set(info["achievements"]))==len(info["achievements"])==40
    return dict(version=version,saveFormat=save_format,archive=archive.name,bytes=archive.stat().st_size,
        zipSha256=digest,files=files,standaloneMembers=sorted(members),sources=sha(json.dumps(info["sources"],sort_keys=True).encode()),
        manualRightsReview="pending",realSteamReview="pending",signed=False,**audit_notices(content))

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--record",action="store_true")
    parser.add_argument("--check",action="store_true")
    args=parser.parse_args()
    assert not(args.record and args.check)
    data=audit(root/f"dist/Soulwild-{version}-playtest")
    output=root/f"knowledge_base/qa/rc{version.replace('.','').lstrip('0')}-package.json"
    if args.record:output.write_bytes((json.dumps(data,indent=2)+"\n").encode())
    if args.check:assert json.loads(output.read_bytes())==data
    print("PASS",data["zipSha256"],data["bytes"],data["rust"],"Rust packages,",data["noticeCount"],"notice files")
