"""Compile a temporary test-only harness from the locked release source and cached Rust dependencies."""
from pathlib import Path
import tempfile,os,sys,zipfile,json,hashlib,subprocess
root=Path(__file__).resolve().parents[1]
sha=lambda b:hashlib.sha256(b).hexdigest()
def run():
    archive=root/"dist/Soulwild-0.8.7-preview.r2-source.zip"
    pin=sha(archive.read_bytes())
    assert pin=="8aada32781bee85c9387e0391b71d675e11400678674f36629b364c1ee3c5b68"
    probe=Path(__file__).with_suffix(".rs").read_bytes()
    with tempfile.TemporaryDirectory(prefix="sw-harbor-") as tmp:
        project=Path(tmp)/"soulwild"
        with zipfile.ZipFile(archive) as z:
            assert all((Path(tmp)/n).resolve().is_relative_to(project) for n in z.namelist())
            z.extractall(tmp)
        with (project/"src/voyage.rs").open("ab") as f:f.write(b"\n"+probe)
        safe={k:v for k,v in os.environ.items() if not any(w in k.upper() for w in ("TOKEN","SECRET","PASSWORD","KEY","SOULWILD"))}
        safe.update(CARGO_MANIFEST_DIR=str(project),RUST_TEST_THREADS="1",RUST_MIN_STACK="33554432",CARGO_BUILD_JOBS="1")
        def execute(cmd):
            subprocess.run(cmd,check=True,cwd=project,env=safe,timeout=150)
        if "--cargo" in sys.argv:
            execute(["cargo","test","--offline","--locked","baseline_clinic_and_support"])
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
            execute([str(project/"agent-fixture.exe"),"baseline_clinic_and_support"])
        result=json.loads((project/"out.json").read_bytes())
    assert (result["finalTrust"],result["queueAfter"],result["servedDelta"],result["foodSpent"])==(100,2,1,1)
    result.update(archive=pin,harness=sha(probe),script=sha(Path(__file__).read_bytes()),synthetic=True)
    target=root/"target/harbor-before.json"
    target.write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
    print("Reproduced 0.8.7 regression on controlled data")
if __name__=="__main__":
    if not __debug__:raise SystemExit("Assertions required")
    run()
