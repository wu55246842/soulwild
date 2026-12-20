"""Produce a local playtest package from an explicit allowlist."""
from pathlib import Path
import os, json, hashlib, subprocess, shutil, zipfile, re
root = Path(__file__).resolve().parents[1]
os.chdir(root)
version="0.8.5-preview"
dst=root/"dist"/("Soulwild-"+version)
if dst.with_name(dst.name+".zip").exists() or dst.with_name(dst.name+"-source.zip").exists():
    raise SystemExit("Frozen playtest exists. Use a new build number or a fresh workspace.")
def run(*args):
    subprocess.run(args,check=True)
def read(*args):
    return subprocess.check_output(args).decode("utf8")
run("cargo","fmt","--check")
run("cargo","clippy","--locked","--offline","--release","--all-targets","--","-D","warnings")
os.environ["SOULWILD_BALANCE_REPORT"]="1"
run("cargo","test","--offline","--release","--locked","--quiet")
os.environ["SOULWILD_FIELD_MATRIX"]="1"
run("cargo","test","--offline","--release","--locked","--quiet","campaign_balance_matrix")
run("node","tests/ui.cjs")
env=os.environ.copy()
env["RUSTFLAGS"]=f'--remap-path-prefix={root}=game --remap-path-prefix={Path.home()}=user -C strip=symbols'
subprocess.run(["cargo","build","--release","--locked","--offline","--target-dir","target/package"],check=True,env=env)
run("dotnet","restore","desktop/Soulwild.csproj","--locked-mode","--nologo")
from versioned_launcher import publish
publish(root,version,root/"target/desktop")
dist=root/"dist"
dist.mkdir(exist_ok=True)
dst.mkdir(exist_ok=True)
for src,name in [("target/package/release/soulwild.exe","Engine.exe"),("target/desktop/Soulwild.exe","Soulwild.exe"),("LICENSE","LICENSE.txt"),("knowledge_base/PLAY.txt","PLAY.txt")]:
    shutil.copyfile(src,dst/name)
data=json.loads(read("cargo","metadata","--offline","--locked","--format-version=1","--filter-platform","x86_64-pc-windows-msvc"))
notices=[]
def include(name,file):
    notices.append(f"\n\n--- {name} / {file.name} ---\n"+file.read_text(encoding="utf8",errors="replace"))
for p in sorted(data["packages"],key=lambda p:p["name"]):
    if p["source"] is None: continue
    files=[x for x in Path(p["manifest_path"]).parent.iterdir() if x.is_file() and x.name.lower().startswith(("license","copying","notice"))]
    assert files,p["name"]
    for file in sorted(files): include(p["name"]+" "+p["version"],file)
nuget=Path(os.environ.get("NUGET_PACKAGES",Path.home()/".nuget"/"packages"))
for lib,files in {"microsoft.web.webview2/1.0.3650.58":["LICENSE.txt","NOTICE.txt"],"microsoft.netcore.app.runtime.win-x64/8.0.21":["LICENSE.TXT","THIRD-PARTY-NOTICES.TXT"],"microsoft.windowsdesktop.app.runtime.win-x64/8.0.21":["LICENSE"]}.items():
    for f in files:include(lib,nuget/lib/f)
(dst/"ThirdParty.txt").write_text("".join(notices),encoding="utf8")
names=["Soulwild.exe","Engine.exe","LICENSE.txt","PLAY.txt","ThirdParty.txt"]
def digest(data):return hashlib.sha256(data).hexdigest()
files={}
for n in names:
    data=(dst/n).read_bytes()
    assert not re.search(rb"sk-(?:or-)?[a-zA-Z0-9_-]{24,}",data),n
    assert not any(str(p).encode(enc) in data for p in (root,Path.home()) for enc in ("utf8","utf-16-le")),n
    files[n]=digest(data)
sources=[Path("Cargo.toml"),Path("Cargo.lock"),Path("desktop/packages.lock.json"),Path("desktop/Soulwild.csproj"),Path("desktop/Program.cs")]+sorted(Path("src").glob("*.rs"))+sorted(Path("ui").glob("*"))+sorted(Path("tests/internal").glob("*.rs"))
manifest={"version":version,"target":"windows-x64","source":digest(b"".join(x.read_bytes() for x in sources)),"files":files}
(dst/"manifest.json").write_text(json.dumps(manifest,indent=2),encoding="utf8")
names.append("manifest.json")
assert set(n.name for n in dst.iterdir())==set(names)
os.environ["SOULWILD_QA_REPORT"]=str(root/"knowledge_base"/"preview-http.json")
run("node","tests/service.cjs",str(dst/"Engine.exe"))
run("node","tests/desktop-engine.cjs",str(dst/"Engine.exe"))
run("node","tests/branches.cjs",str(dst/"Engine.exe"))
run("node","tests/journey.cjs",str(dst/"Engine.exe"))
run("python","-B","tests/inventory.py")
run("python","-B","tests/policy/compare.py","--economy","--long-run")
archive=dist/(dst.name+".zip")
with zipfile.ZipFile(archive,"w",compression=zipfile.ZIP_DEFLATED) as z:
    for n in names:z.write(dst/n,dst.name+"/"+n)
with zipfile.ZipFile(archive) as z:
    assert z.testzip() is None
print(archive,digest(archive.read_bytes()))

