"""Compile a temporary test-only harness from the locked release source and cached Rust dependencies."""
from pathlib import Path
import tempfile,os,sys,zipfile,json,hashlib,subprocess
root=Path(__file__).resolve().parents[1]
sha=lambda b:hashlib.sha256(b).hexdigest()
def run():
    archive=root/"dist/Soulwild-0.8.9-preview-source.zip"
    pin=sha(archive.read_bytes())
    assert pin=="7bfd3bb5a8c48be0511905f806b09280c28a24da0b2aa17fbd921499f252dc02"
    probe=Path(__file__).with_name("ag01_probe.rs").read_bytes()
    with tempfile.TemporaryDirectory(prefix="sw-ag01-") as tmp:
        project=Path(tmp)/"soulwild"
        with zipfile.ZipFile(archive) as z:
            assert all((Path(tmp)/n).resolve().is_relative_to(project) for n in z.namelist())
            z.extractall(tmp)
        source=project/"src/campaign_tests.rs"
        data=source.read_text(encoding="utf8")
        for name in ["choose","storm","until"]:
            assert data.count("fn "+name+"(")==1
            data=data.replace("fn "+name+"(","pub(crate) fn "+name+"(")
        source.write_text(data,encoding="utf8")
        with (project/"tests/internal/tracking.rs").open("ab") as f:f.write(b"\n"+probe)
        safe={k:v for k,v in os.environ.items() if not any(w in k.upper() for w in ("TOKEN","SECRET","PASSWORD","KEY","SOULWILD"))}
        safe.update(CARGO_MANIFEST_DIR=str(project),RUST_TEST_THREADS="1",RUST_MIN_STACK="33554432",CARGO_BUILD_JOBS="1")
        def execute(cmd):
            subprocess.run(cmd,check=True,cwd=project,env=safe,timeout=150)
        if "--cargo" in sys.argv:
            execute(["cargo","test","--offline","--locked","ag01_paired_envelopes"])
        else:
            release=root/"target/package/release"
            dep=release/"deps"
            args=["rustc","--edition=2021","--test","src/main.rs","-C","codegen-units=1","-L","dependency="+str(dep),"-o","agent-fixture.exe"]
            for name in ["hyper","reqwest","serde","serde_json","tokio","windows_sys"]:
                libs=list(dep.glob("lib"+name+"-*.rlib"))
                if name=="windows_sys":
                    libs=[p for p in libs if b"windows-sys-0.48." in (dep/(p.stem[3:]+".d")).read_bytes()]
                assert len(libs)==1,name
                args+=["--extern",name+"="+str(libs[0])]
            for f in (release/"build").glob("*/output"):
                for line in f.read_text(encoding="utf8",errors="replace").splitlines():
                    if line.startswith("cargo:rustc-link-search="):args+=["-L",line.split("=",1)[1]]
            execute(args)
            execute([str(project/"agent-fixture.exe"),"ag01_paired_envelopes"])
        result=json.loads((project/"out.json").read_bytes())
    assert len(result["rows"])==10
    result.update(archive=pin,harness=sha(probe),script=sha(Path(__file__).read_bytes()),synthetic=True)
    target=root/"target/ag01-089.json"
    target.write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
    print("PASS 10 paired histories, 60 personal views, local simulated responses only")
if __name__=="__main__":
    if not __debug__:raise SystemExit("Assertions required")
    run()
