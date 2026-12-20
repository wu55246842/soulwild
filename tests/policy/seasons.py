"""Build the offline continuity study against exactly the listed production sources."""
if __package__:
    from .campaign import root,kb,dest,digest
else:
    from campaign import root,kb,dest,digest
from pathlib import Path
import json,sys,subprocess
policy=Path(__file__).resolve().parent

def check(rows):
    assert {(r["seed"],r["first"]) for r in rows}=={(seed,i) for seed in (741,49283,0,4294967295) for i in range(6)}
    assert len(rows)==24
    all_runs=[]
    gifts=[[4,0,0,0,0],[0,2,0,0,0],[0,0,2,0,0],[0,0,0,3,0],[0,0,0,0,1],[0]*5]
    for r in rows:
        assert len(r["runs"])==3 and r["runs"][0]["seed"]==r["seed"]
        control=next(o["runs"][0] for o in rows if o["seed"]==r["seed"] and o["first"]==5)
        for key in ("endingTick","completed","orders","spent","start","promises"):
            assert r["runs"][0][key]==control[key]
        for i,x in enumerate(r["runs"]):
            assert x["delegate"]==bool(r["seed"]%2) and len(x["promises"])==6
            assert x["season"]==i+1 and x["legacy"]["season"]==i+2 and x["legacy"]["memory"]<24
            p=(r["first"]+i)%5 if r["first"]<5 else 5
            assert x["choice"]==p and x["gift"]==gifts[p] and x["legacy"]["patron"]==(None if p==5 else p)
            assert x["projects"]==20 and x["cost"]==105 and x["orders"]>0 and x["spent"]>0
            assert x["elapsed"]-x["completed"]==43200 and 0<x["endingTick"]<x["completed"]
            assert min(x["actions"])>0 and len(x["balances"])==4
            assert x["fees"]==[sum(w) for w in x["outputs"]] and min(x["fees"])>0
            assert (sum(x["income"])>0)==(p!=5)
            all_runs.append(x)
    summary={k:sum(x[k] for x in all_runs) for k in ("projects","orders","spent","elapsed","cost")}
    from collections import Counter
    summary["letters"]=dict(Counter(p for x in all_runs for p in x["promises"]))
    summary.update(seasons=len(all_runs),reloads=6*len(all_runs),maxFoodOutage=max(max(x["maxEmpty"]) for x in all_runs),
                  maxBuildWait=max(x["completed"]-x["endingTick"] for x in all_runs))
    for mode in ("guild","control"):
        group=[x for x in all_runs if (x["choice"]==5)==(mode=="control")]
        summary[mode]=dict(seasons=len(group),peak=[max(s[i] for x in group for s in x["balances"]) for i in range(3)],
                           worstOutage=max(max(x["maxEmpty"]) for x in group),
                           minActions=min(min(x["actions"]) for x in group))
    return summary

def study(verify):
    inv=json.loads((kb/"preview-inventory.json").read_bytes())
    for name,sha in inv["sourceFiles"].items(): assert digest(root/name)==sha,name
    scripts={p.name:digest(p) for p in (Path(__file__),policy/"seasons.rs")}
    out=kb/"preview-seasons.json"
    if verify:
        data=json.loads(out.read_bytes())
        assert data["source"]==inv["source"] and data["scripts"]==scripts
        assert data["summary"]==check(data["rows"])
        return data["summary"]
    deps=root/"target/package/release/deps"
    if not deps.exists():deps=root/"target/release/deps"
    dest.mkdir(exist_ok=True,parents=True)
    source=dest/"seasons-main.rs"
    source.write_text('#![allow(dead_code)]\n'+'\n'.join(
        f'#[path=r"{p}"] mod {p.stem};' for p in sorted((root/"src").glob("*.rs"))
        if "mod "+p.stem+";" in (policy/"replay.rs").read_text()
    )+f'\n#[path=r"{policy/"seasons.rs"}"] mod seasons;\nfn main(){{seasons::main();}}\n')
    exe=dest/"seasons-main.exe"
    args=["rustc","--edition=2021","-O",str(source),"-L","dependency="+str(deps)]
    for lib in ("serde","serde_json"):
        files=list(deps.glob("lib"+lib+"-*.rlib"))
        assert len(files)==1
        args.extend(["--extern",lib+"="+str(files[0])])
    subprocess.run([*args,"-o",exe],check=True)
    rows=json.loads(subprocess.check_output([exe]))
    summary=check(rows)
    result=dict(source=inv["source"],scripts=scripts,summary=summary,rows=rows)
    if "--compare" in sys.argv: assert result==json.loads(out.read_bytes())
    else:out.write_text(json.dumps(result,separators=(",",":"))+"\n",encoding="utf8")
    return summary
if __name__=="__main__":print(study("--check" in sys.argv))
