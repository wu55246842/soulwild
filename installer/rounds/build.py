"""Embed exactly the frozen ZIP as a managed resource. No installation service."""
import os, subprocess, tempfile, shutil, json, re
from pathlib import Path
import importlib.util

HERE=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location("payload",HERE.parent/"package.py")
p=importlib.util.module_from_spec(spec)
spec.loader.exec_module(p)
p.LEGACY,p.PRIOR,p.CURRENT=p.PRIOR,p.CURRENT,"0.8.6-preview"
p.ARCHIVES[p.CURRENT]="5a71b5cb1eafe52ee3948a7778ab5f20b5ed2e1a9a21b76ae94775cd05b179e0"

OUTPUT=p.DIST/("Soulwild-"+p.CURRENT+"-manager.exe")
def build(out,tag):
    p.require(not out.exists() and tag==p.CURRENT,"Unexpected target")
    def digests(v):
        files=p.payload(v)
        return [p.SHA(files[f]) for f in p.FILES]
    array=lambda a:json.dumps(a).replace("[","{").replace("]","}")
    info='''internal static class Build {
    internal const string Id="%s", Prior="%s", Archive="%s", Prefix="Soulwild-%s/", FileVersion="%s.0";
    internal const string Legacy="%s";
    internal static readonly string[] Files=%s, Hashes=%s, Old=%s, Original=%s;
}'''%(tag,p.PRIOR,p.ARCHIVES[tag],tag.split("-r")[0],p.version(tag),p.LEGACY,array(p.FILES),
    array(digests(tag)),array(digests(p.PRIOR)),array(digests(p.LEGACY)))
    csc=Path(os.environ["SystemRoot"])/"Microsoft.NET/Framework64/v4.0.30319/csc.exe"
    with tempfile.TemporaryDirectory(prefix="sw-build-") as t:
        base=Path(t)
        (base/"Build.cs").write_text(info,encoding="utf-8-sig")
        (base/"Icon.ico").write_bytes(p.island_icon())
        shutil.copyfile(HERE/"Manager.cs",base/"Manager.cs")
        archive=(p.DIST/("Soulwild-"+tag+".zip")).read_bytes()
        p.require(p.SHA(archive)==p.ARCHIVES[tag],"Source changed")
        (base/"Payload.zip").write_bytes(archive)
        subprocess.run([csc,"/nologo","/target:winexe","/optimize+","/platform:x64","/codepage:65001",
            "/r:System.IO.Compression.dll","/r:System.Windows.Forms.dll","/r:System.Drawing.dll",
            "/win32icon:Icon.ico","/resource:Payload.zip,Payload","/out:Manager.exe","Manager.cs","Build.cs"],
            cwd=base,check=True,creationflags=subprocess.CREATE_NO_WINDOW)
        raw=(base/"Manager.exe").read_bytes()
        p.require(raw.count(archive)==1,"Embedded resource")
        for path in [base,p.ROOT,Path.home()]:
            for enc in ["utf8","utf-16-le"]:
                p.require(str(path).encode(enc) not in raw,"Build path in output")
        p.require(not re.search(rb"sk-(?:or-)?[a-zA-Z0-9_-]{24,}",raw),"Secret pattern")
        with out.open("xb") as f:f.write(raw)
    return p.SHA(raw)
if __name__=="__main__":print(build(OUTPUT,p.CURRENT))
