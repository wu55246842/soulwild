"""Run an accelerated production planner with fixed, in-memory error responses."""
from pathlib import Path
import json,hashlib,tempfile,subprocess,os
base=Path(__file__).resolve().parent
root=base.parents[1]
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def main():
    inv=json.loads((base.parent/"preview-inventory.json").read_bytes())
    for name,h in inv["sourceFiles"].items():assert digest(root/name)==h
    deps=root/"target/package/release/deps"
    if not deps.exists():deps=root/"target/release/deps"
    with tempfile.TemporaryDirectory(prefix="sw-fixtures-") as tmp:
        folder=Path(tmp)
        entry=folder/"main.rs"
        source=["#![allow(dead_code)]"]
        modules="agents brain cloud bonds calling challenge contracts field guild harbors pledges rescue sim storage voyage watch works world"
        for mod in modules.split():
            source.append(f'#[path=r"{root}/src/{mod}.rs"] mod {mod};')
        source.append(f'#[path=r"{base}/agent_faults.rs"] mod cases;fn main(){{cases::main();}}')
        entry.write_text("\n".join(source),encoding="utf8")
        exe=folder/"cases.exe"
        args=["rustc","--edition=2021","-O",str(entry),"-L","dependency="+str(deps)]
        for record in (deps.parent/"build").glob("*/output"):
            for line in record.read_text(encoding="utf8").splitlines():
                if line.startswith("cargo:rustc-link-search=native="):
                    args.extend(["-L",line.split("=",1)[1]])
        for lib in ("serde","serde_json","hyper","reqwest","tokio"):
            files=list(deps.glob("lib"+lib+"-*.rlib"))
            assert len(files)==1
            args.extend(["--extern",lib+"="+str(files[0])])
        env=dict(os.environ)
        env.pop("OPENROUTER_API_KEY",None)
        subprocess.run([*args,"-o",exe],check=True,env=env,cwd=folder)
        rows=json.loads(subprocess.check_output([exe],env=env,cwd=folder))
    assert len(rows)==32 and all(x["events"]==24 for x in rows)
    data=dict(base=inv["source"],scripts={p.name:digest(p) for p in [Path(__file__),base/"agent_faults.rs"]},
        mode="synthetic offline, build and discard requests, inject responses through Cloud.finish",
        sent=0,rows=rows)
    (base/"agent-faults-084.json").write_text(json.dumps(data,indent=2)+"\n",encoding="utf8")
    print("PASS",len(rows),"campaigns",sum(x["built"] for x in rows),"discarded request objects, 0 sent")
if __name__=="__main__":main()
