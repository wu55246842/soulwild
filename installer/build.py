"""Embed exactly the frozen ZIP as a managed resource. No installation service."""
import os, subprocess, tempfile, shutil, json, re
from pathlib import Path
import package as p

OUTPUT=p.DIST/("Soulwild-"+p.CURRENT+"-manager.exe")
HERE=Path(__file__).resolve().parent
def build(out,tag):
    p.require(not out.exists() and tag in p.ARCHIVES,"Unexpected target")
    def digests(v):
        files=p.payload(v)
        return [p.SHA(files[f]) for f in p.FILES]
    array=lambda a:json.dumps(a).replace("[","{").replace("]","}")
    info='''internal static class Build {
    internal const string Id="%s", Prior="%s", Archive="%s", Prefix="Soulwild-%s/", FileVersion="%s.0";
    internal static readonly string[] Files=%s, Hashes=%s, Old=%s;
}'''%(tag,p.PRIOR,p.ARCHIVES[tag],tag.split("-r")[0],p.version(tag),array(p.FILES),array(digests(tag)),array(digests(p.PRIOR)))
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
