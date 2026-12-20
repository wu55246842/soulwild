"""Run the JS route planner separately from the game that checks each move."""
from pathlib import Path
import hashlib,json,sys,tempfile,subprocess
base=Path(__file__).resolve().parent
root=base.parents[1]
kb=root/"knowledge_base"
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def summary(rows):
    assert [(r["event"],r["difficulty"],r["phase"]) for r in rows]==[(e,d,p) for e in (17,23) for d in range(3) for p in range(12)]
    out={}
    for e in (17,23):
        group=[r for r in rows if r["event"]==e]
        assert all(r["reward"]==7 and r["xp"]==2 and r["damage"]==4*(4-r["difficulty"]) for r in group)
        assert all(len(r["path"])<=[32,28,25][r["difficulty"]] and sum(k>=5 for k in r["path"])<=1 for r in group)
        lengths=[len(r["path"]) for r in group]
        out[str(e)]=dict(flawless=len(group),moves=sum(lengths),fewest=min(lengths),most=max(lengths),
                         losses=len(group),drifts=sum(x["drift"] for x in group),blocked=sum(x["blocked"] for x in group))
    assert not out["17"]["drifts"] and out["23"]["drifts"]>0
    return out
def main():
    inv=json.loads((root/"knowledge_base"/"preview-inventory.json").read_bytes())
    for name,h in inv["sourceFiles"].items():assert digest(root/name)==h
    deps=root/"target/package/release/deps"
    if not deps.exists():deps=root/"target/release/deps"
    with tempfile.TemporaryDirectory(prefix="sw-decisions-") as tmp:
        folder=Path(tmp)
        entry=folder/"main.rs"
        source=["#![allow(dead_code)]"]
        modules="bonds calling challenge contracts field guild harbors pledges rescue sim storage voyage watch works world"
        for mod in modules.split():source.append(f'#[path=r"{root}/src/{mod}.rs"] mod {mod};')
        source.append(f'#[path=r"{base}/maneuvers.rs"] mod cases;fn main(){{cases::main();}}')
        entry.write_text("\n".join(source),encoding="utf8")
        exe=folder/"cases.exe"
        args=["rustc","--edition=2021","-O","-C","codegen-units=1",str(entry),"-L","dependency="+str(deps)]
        for lib in ("serde","serde_json"):
            files=list(deps.glob("lib"+lib+"-*.rlib"))
            assert len(files)==1
            args.extend(["--extern",lib+"="+str(files[0])])
        subprocess.run([*args,"-o",exe],check=True,cwd=folder)
        boards=subprocess.check_output([exe],input=b"[]")
        planner='const fn=require("./tests/route_tactics.cjs");console.log(JSON.stringify(JSON.parse(require("fs").readFileSync(0,"utf8")).map(x=>fn(x.initial,x.event===17))))'
        plans=subprocess.check_output(["node","-e",planner],cwd=root,input=boards)
        rows=json.loads(subprocess.check_output([exe],input=plans))
        assert [x["path"] for x in rows]==json.loads(plans)
    data=dict(source=inv["source"],scripts={x.name:digest(x) for x in [Path(__file__),base/"maneuvers.rs",base.parent/"route_tactics.cjs"]},
              rows=rows,summary=summary(rows))
    out=kb/"preview-tactics.json"
    if "--compare" in sys.argv:assert data==json.loads(out.read_bytes())
    else:out.write_text(json.dumps(data,indent=2)+"\n",encoding="utf8")
    print(data["summary"])
if __name__=="__main__":main()
