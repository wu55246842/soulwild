"""Vary a Rust worker's stack in one executable per workload, with identical inputs."""
from pathlib import Path
import tempfile,hashlib,subprocess,json,os
base=Path(__file__).resolve().parent
kb=base.parent
root=kb.parent
def digest(b):return hashlib.sha256(b).hexdigest()
def run():
    inv=json.loads((kb/"preview-inventory.json").read_bytes())
    for name,h in inv["sourceFiles"].items():assert digest((root/name).read_bytes())==h
    deps=root/"target/package/release/deps"
    if not deps.exists():deps=root/"target/release/deps"
    res=dict(engine=inv["engine"],source=inv["source"],script=digest(Path(__file__).read_bytes()),experiments=[])
    for test,report,field,main in [
            ("campaign",kb/"campaign-audit.json","cases","campaign::main()"),
            ("crews",kb/"preview-crews.json","rows",'println!("{}",crews::study())')]:
        ref=json.loads(report.read_bytes())
        assert ref["source"]==inv["source"]
        harness=(root/"tests/policy/replay.rs").read_text()
        probe=root/("tests/policy/"+test+".rs")
        assert digest(probe.read_bytes())==ref["scripts"][probe.name]
        with tempfile.TemporaryDirectory(prefix="sw-stack-") as tmp:
            folder=Path(tmp)
            lines=["#![allow(dead_code)]"]
            for p in sorted((root/"src").glob("*.rs")):
                if "mod "+p.stem+";" in harness:lines.append(f'#[path=r"{p}"] mod {p.stem};')
            lines.append(f'#[path=r"{probe}"] mod {test};')
            lines.append('fn main(){let size:usize=std::env::args().nth(1).unwrap().parse().unwrap();std::thread::Builder::new().stack_size(size*1024*1024).spawn(||'+main+').unwrap().join().unwrap();}')
            entry=folder/"main.rs"
            entry.write_text("\n".join(lines),encoding="utf8")
            exe=folder/"test.exe"
            args=["rustc","-O","--edition=2021",str(entry),"-L","dependency="+str(deps)]
            if test=="crews":args.extend(["-C","codegen-units=1"])
            for name in ("serde","serde_json"):
                libs=list(deps.glob("lib"+name+"-*.rlib"))
                assert len(libs)==1
                args.extend(["--extern",name+"="+str(libs[0])])
            env=dict(os.environ)
            env.pop("OPENROUTER_API_KEY",None)
            subprocess.run(args+["-o",exe],cwd=folder,env=env,check=True)
            study=dict(test=test,probe=digest(probe.read_bytes()),binary=digest(exe.read_bytes()),rows=[])
            for mb in (1,2,4,8):
                x=subprocess.run([exe,str(mb)],cwd=folder,capture_output=True,timeout=100,env=env)
                assert x.returncode in (0,3221225477,3221225725),x.returncode
                row=dict(mib=mb,status=x.returncode,overflowMessage=b"overflowed its stack" in x.stderr)
                if x.returncode==0:
                    result=json.loads(x.stdout)
                    if test=="crews":result=result[field]
                    assert ref[field]==result
                    row.update(matched=len(result),output=digest(x.stdout))
                study["rows"].append(row)
                print(test,row,flush=True)
            assert study["rows"][-1]["status"]==0
            res["experiments"].append(study)
    (base/"stack-085.json").write_text(json.dumps(res,indent=2)+"\n",encoding="utf8")
if __name__=="__main__":
    if not __debug__:raise SystemExit("Use Python without -O")
    run()
