"""Measure player options one step before automatic dispatch."""
from pathlib import Path
import json,hashlib,tempfile,subprocess
base=Path(__file__).resolve().parent
root=base.parents[1]
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def summarize(rows):
    matrix=json.loads((base.parent/"preview-expeditions.json").read_bytes())
    groups={}
    for case in rows:
        d=case["difficulty"]
        counters=groups.setdefault(d,dict(missions=0,late=0,canSave=0,sameAgentSaves=0,notReachableAt19=0,
            alternatives=0,exact=0,badDeadlineEstimate=0,worstDifference=0))
        reference=next(x for x in matrix if all(x[k]==case[k] for k in ("seed","difficulty","role")))
        for r in case["missions"]:
            m=reference["surveys"][r["id"]]
            late=r["arrival"]>r["deadline"]
            assert m[0:2]==[r["actor"],r["detour"]] and m[3]==(not late) and m[4]==r["arrival"]-r["tick"]+19
            alts=r["alternatives"]
            counters["missions"]+=1
            counters["late"]+=late
            counters["canSave"]+=late and any(t<=r["deadline"] for _,_,_,t in alts)
            counters["sameAgentSaves"]+=late and any(i==r["actor"] and t<=r["deadline"] for i,_,_,t in alts)
            counters["notReachableAt19"]+=late and not any(t<=r["deadline"] for _,_,_,t in alts)
            for i,via,eta,t in alts:
                counters["alternatives"]+=1
                counters["exact"]+=eta==t
                counters["badDeadlineEstimate"]+=(eta<=r["deadline"])!=(t<=r["deadline"])
                counters["worstDifference"]=max(counters["worstDifference"],abs(eta-t))
    return groups
def main():
    inv=json.loads((base.parent/"preview-inventory.json").read_bytes())
    for name,h in inv["sourceFiles"].items():assert digest(root/name)==h
    deps=root/"target/package/release/deps"
    if not deps.exists():deps=root/"target/release/deps"
    with tempfile.TemporaryDirectory(prefix="sw-decisions-") as tmp:
        folder=Path(tmp)
        entry=folder/"main.rs"
        source=["#![allow(dead_code)]"]
        modules="bonds calling challenge contracts field guild harbors pledges rescue sim storage voyage watch works world"
        for mod in modules.split():source.append(f'#[path=r"{root}/src/{mod}.rs"] mod {mod};')
        source.append(f'#[path=r"{base}/field_choice.rs"] mod cases;fn main(){{cases::main();}}')
        entry.write_text("\n".join(source),encoding="utf8")
        exe=folder/"cases.exe"
        args=["rustc","--edition=2021","-O",str(entry),"-L","dependency="+str(deps)]
        for lib in ("serde","serde_json"):
            files=list(deps.glob("lib"+lib+"-*.rlib"))
            assert len(files)==1
            args.extend(["--extern",lib+"="+str(files[0])])
        subprocess.run([*args,"-o",exe],check=True,cwd=folder)
        rows=json.loads(subprocess.check_output([exe],cwd=folder))
    info=summarize(rows)
    data=dict(base=inv["source"],scripts={p.name:digest(p) for p in [Path(__file__),base/"field_choice.rs"]},
        summary=info,rows=rows)
    (base/"field-choice-083.json").write_text(json.dumps(data,separators=(",",":"))+"\n",encoding="utf8")
    print(info)
if __name__=="__main__":main()
