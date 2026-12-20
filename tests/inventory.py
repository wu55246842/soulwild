"""Generate a reproducible component inventory from the locked build, offline."""
from pathlib import Path
import json
import subprocess
import hashlib
import os
import re
root=Path(__file__).resolve().parents[1]
dst=root/"dist/Soulwild-0.8.5-preview"
kb=root/"knowledge_base"
def digest(b):return hashlib.sha256(b).hexdigest()
def sections(text):
    # A license may contain its own "--- ... ---" heading. Only package / file
    # separators delimit a notice. Keep internal headings in the digest.
    matches=list(re.finditer(r"(?m)^--- ([^\n]+ / [^/\n]+) ---$",text))
    result={}
    for i,m in enumerate(matches):
        key=m.group(1)
        assert key not in result,key
        end=matches[i+1].start() if i+1<len(matches) else len(text)
        result[key]=text[m.end():end].strip()
    return result
def main():
    os.chdir(root)
    manifest=json.loads((dst/"manifest.json").read_text())
    sources=[Path("Cargo.toml"),Path("Cargo.lock"),Path("desktop/packages.lock.json"),Path("desktop/Soulwild.csproj"),Path("desktop/Program.cs")]+sorted(Path("src").glob("*.rs"))+sorted(Path("ui").glob("*"))+sorted(Path("tests/internal").glob("*.rs"))
    hashes={p.as_posix():digest(p.read_bytes()) for p in sources}
    assert digest(b"".join(x.read_bytes() for x in sources))==manifest["source"]
    assert (root/"LICENSE").read_bytes()==(dst/"LICENSE.txt").read_bytes()
    text=(dst/"ThirdParty.txt").read_text(encoding="utf8")
    entries=sections(text)
    reviewed=set()
    def notices(title,folder):
        found={}
        for k,v in entries.items():
            if not k.startswith(title+" / "):continue
            name=k[len(title)+3:]
            assert Path(name).name==name and len(v)>100,k
            assert v==(folder/name).read_text(encoding="utf8").strip(),k
            found[name]=digest(v.encode())
            reviewed.add(k)
        assert found,title
        return found
    packages=json.loads(subprocess.check_output(["cargo","metadata","--locked","--offline","--format-version=1","--filter-platform","x86_64-pc-windows-msvc"]))["packages"]
    dependencies=[]
    for p in sorted(packages,key=lambda p:(p["name"],p["version"])):
        if not p["source"]:continue
        name=p["name"]+" "+p["version"]
        assert p["repository"].startswith("https://")
        folder=Path(p["manifest_path"]).parent
        checked=notices(name,folder)
        assert set(checked)=={f.name for f in folder.iterdir() if f.is_file() and f.name.lower().startswith(("license","copying","notice"))}
        dependencies.append(dict(name=name,upstream=p["repository"],declared=p["license"],notices=checked))
    nuget=[]
    packages_root=Path(os.environ.get("NUGET_PACKAGES",Path.home()/".nuget/packages"))
    for title in ["microsoft.netcore.app.runtime.win-x64/8.0.21","microsoft.windowsdesktop.app.runtime.win-x64/8.0.21","microsoft.web.webview2/1.0.3650.58"]:
        nuget.append({"name":title,"upstream":"https://www.nuget.org/packages/"+title,"notices":notices(title,packages_root/title)})
    assert set(entries)==reviewed
    assert not any(x.suffix not in [".html",".js",".css"] for x in Path("ui").glob("*"))
    result=dict(source=manifest["source"],engine=manifest["files"]["Engine.exe"],noticeFile=manifest["files"]["ThirdParty.txt"],
        sourceFiles=hashes,rustTargetDependencies=dependencies,desktopPackages=nuget,
        assets=[
            {"source":"ui/index.html","kind":"Canvas terrain, portraits, trees, weather, sprites and routes"},
            {"source":"ui/voyage.js","kind":"Canvas story banners, bilingual island watch boards, Web Audio sound effects, music and wave synthesis"},
            {"source":"ui/story.js","kind":"Bilingual story and survey text"},
            {"source":"ui/locale.js","kind":"UI translations"},
            {"source":"src/rubbing.rs","kind":"Six original monochrome nonogram grids and numeric clues, rendered by ui/voyage.js"},
            {"source":"ui/voyage.css + ui/index.html","kind":"OS font references only","families":["Microsoft Yahei UI","STSong","Georgia","monospace","sans-serif","serif"]}],
        checkedNoticeBodies=len(reviewed),bundledModels=[],manualRightsReview="pending")
    (kb/"preview-inventory.json").write_text(json.dumps(result,indent=2,ensure_ascii=False)+"\n",encoding="utf8")
    print("Verified",len(dependencies),"Cargo dependency notice groups,",len(nuget),"desktop groups,",len(hashes),"source files")
if __name__=="__main__":
    main()

