"""Offline target dependency inventory for the Windows playtest."""
import base64, hashlib, json, re, tarfile, zipfile
from pathlib import Path, PurePosixPath
from xml.etree import ElementTree
from inventory import root
if not __debug__:raise RuntimeError("Enable assertions")

def digest(blob):return hashlib.sha256(blob).hexdigest()

def locked_crates():
    # Cargo metadata in the pinned compiler does not expose archive digests.
    # Read only registry package scalar fields, never dependency array entries.
    text=(root/"Cargo.lock").read_text(encoding="utf8")
    hashes={}
    for section in text.split("[[package]]")[1:]:
        row=dict(re.findall(r'^([a-z]+) = "([^"\n]+)"$',section,re.M))
        if not row.get("source"):continue
        key=(row["name"],row["version"],row["source"])
        assert re.fullmatch("[a-f0-9]{64}",row["checksum"]) and key not in hashes
        hashes[key]=row["checksum"]
    return hashes

def check_crate(p,locks,entries):
    base=Path(p["manifest_path"]).parent
    key=p["name"],p["version"],p["source"]
    name=p["name"]+" "+p["version"]
    assert base.name==p["name"]+"-"+p["version"]
    path=base.parents[2]/"cache"/base.parent.name/(base.name+".crate")
    assert digest(path.read_bytes())==locks[key],name
    assert p["license"] and p["repository"].startswith("https://")
    found={}
    with tarfile.open(path,"r:gz") as tar:
        for item in tar:
            if not item.isfile():continue
            f=PurePosixPath(item.name).relative_to(base.name)
            if not f.name.lower().startswith(("license","copying","notice")):continue
            assert ".." not in f.parts and "\\" not in item.name and not f.is_absolute()
            source=tar.extractfile(item).read()
            local=(base/f).resolve()
            assert local.is_relative_to(base.resolve()) and local.read_bytes()==source
            title=name if len(f.parts)==1 else name+" ("+f.parent.as_posix()+")"
            token=title+" / "+f.name
            assert token not in found
            normalized=source.decode("utf8").replace("\r\n","\n").strip()
            assert len(normalized)>100 and entries.get(token)==normalized,token
            found[token]=digest(normalized.encode("utf8"))
    assert found,name
    return dict(name=p["name"],version=p["version"],repository=p["repository"],declared=p["license"],
                archiveSha256=locks[key],notices=found)

def desktop_packages(version,packages,locks,checked):
    manifest=root/"desktop/bin/Release/net8.0-windows/win-x64/Soulwild.deps.json"
    raw=json.loads(manifest.read_bytes())
    libs=raw["libraries"]
    assert [k for k,v in libs.items() if v["type"]=="project"]==["Soulwild/"+version]
    assert {k for k,v in libs.items() if v["type"]=="package"}=={k+"/"+v["resolved"] for k,v in locks.items()}
    win=locks["Microsoft.NET.ILLink.Tasks"]["resolved"]
    runtimes={f"Microsoft.{k}.App.Runtime.win-x64/{win}" for k in ("NETCore","WindowsDesktop")}
    assert {k.removeprefix("runtimepack.") for k,v in libs.items() if v["type"]=="runtimepack"}==runtimes
    assert {k for k,v in libs.items() if v["type"]=="reference"}=={
        "Microsoft.Web.WebView2."+part+"/"+locks["Microsoft.Web.WebView2"]["resolved"] for part in ("Core","WinForms")}
    assert all(v["type"] in ("package","reference","runtimepack","project") for v in libs.values())
    target=raw["targets"][raw["runtimeTarget"]["name"]]
    rows=[]
    for key in sorted(runtimes|{k+"/"+v["resolved"] for k,v in locks.items()}):
        name,num=key.split("/")
        folder=packages/key.lower()
        archive=folder/(name.lower()+"."+num+".nupkg")
        blob=archive.read_bytes()
        assert base64.b64encode(hashlib.sha512(blob).digest()).decode()==archive.with_suffix(".nupkg.sha512").read_text().strip()
        title=key.lower() if name!="Facepunch.Steamworks" else name+" "+num
        notices=checked.get(title,{})
        tool=name=="Microsoft.NET.ILLink.Tasks"
        if tool:
            assert target[key]=={} and not notices
        else:assert notices
        with zipfile.ZipFile(archive) as z:
            [nuspec]=[x for x in z.namelist() if x.endswith(".nuspec")]
            meta=ElementTree.fromstring(z.read(nuspec)).find("{*}metadata")
            def text(field):return meta.findtext("{*}"+field)
            assert (name,num)==(text("id"),text("version"))
            assert text("license") and text("projectUrl").startswith("https://")
            if name!="Facepunch.Steamworks":
                for n in notices:assert (folder/n).read_bytes()==z.read(n),n
            else:assert text("license")=="MIT" and list(notices)==["Facepunch-LICENSE.txt"]
            rows.append(dict(name=name,version=num,project=text("projectUrl"),declared=text("license"),
                role="build-tool" if tool else "runtime" if key in runtimes else "launcher",
                noticeOrigin="project-copy" if name=="Facepunch.Steamworks" else "not-distributed" if tool else "archive",
                archiveSha256=digest(blob),notices=notices))
    return rows
