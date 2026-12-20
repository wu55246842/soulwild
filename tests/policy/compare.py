"""Local counterfactual experiment. Only aggregated measurements leave the ignored target folder."""
import argparse, hashlib, json, os, subprocess
from pathlib import Path
from decimal import Decimal

root=Path(__file__).resolve().parents[2]
os.chdir(root)
kb=root/"knowledge_base"
dest=root/"target"/"decision-qa"
dest.mkdir(exist_ok=True)
binfile=dest/"policy.exe"

def build():
    deps=Path("target/package/release/deps")
    args=["rustc","--edition=2021","-O","-C","codegen-units=1","-C","lto=off","tests/policy/replay.rs","-L","dependency="+str(deps)]
    for lib in ["serde","serde_json"]:
        files=list(deps.glob("lib"+lib+"-*.rlib"))
        assert len(files)==1,"Run the package build first, with a dedicated target/package directory"
        args+=["--extern",lib+"="+str(files[0])]
    subprocess.run(args+["-o",binfile],check=True)

def aggregate(rows):
    n=len(rows)
    def total(side,item):
        return sum(r[side][item] for r in rows)
    return dict(pairs=n,changedFirstSite=sum(r["changed"] for r in rows),
        deferred=total("suggested","deferred"),earlierTarget=sum(r["earlier"] for r in rows),
        lateFirstAction=sum(r["suggested"]["first"]["after"]>r["baseline"]["first"]["after"] for r in rows if r["baseline"]["first"] and r["suggested"]["first"]),
        noFirstAction=sum(not r["suggested"]["first"] for r in rows),
        **{side:dict(targetReached=sum(r[side]["arrival"] is not None for r in rows),roleTaskAtTarget=sum(r[side]["roleTask"] is not None for r in rows),jobs=total(side,"jobs"),actions=total(side,"actions"),renown=total(side,"renown")) for side in ["baseline","suggested"]})

def gate(rows, predicate):
    applicable=[r for r in rows if predicate(r)]
    combined=[r if predicate(r) else dict(r,suggested=r["baseline"],changed=False,earlier=False) for r in rows]
    return dict(selected=len(applicable),**aggregate(combined))

def trial():
    entries=[json.loads(x,parse_float=Decimal) for x in Path("saves/world.metrics.jsonl").read_text(encoding="utf8").splitlines()]
    assert entries and all(e["model"]=="deepseek/deepseek-v4-flash" and e["stats"]["calls"]==n for n,e in enumerate(entries,1))
    stats=entries[-1]["stats"]
    assert stats["success"]+stats["failures"]==len(entries)
    valid=[e for e in entries if e["current"] and e["island"] in range(1,6) and e["aim"]]
    assert all(0<=e["agent"]<3 for e in valid)
    payload=[[e["tick"],e["agent"],e["island"]] for e in valid]
    rows=json.loads(subprocess.check_output([binfile],input=json.dumps(payload).encode()))
    assert len(rows)==len(payload)
    assert all([r["agent"],r["target"]]==item[1:] for r,item in zip(rows,payload))
    return dict(recordedCalls=len(entries),valid=len(valid),unknownPrice=stats["unpriced"],
        unknownUsage=stats["missing_usage"],input=stats["input"],output=stats["output"],
        reportedUSD=str(stats["usd"].quantize(Decimal("0.000000001"))),
        paired=aggregate(rows),byTraveler=[aggregate([r for r in rows if r["agent"]==i]) for i in range(3)],
        healerOnly=gate(rows,lambda r:r["agent"]==1),
        healerReady=gate(rows,lambda r:r["agent"]==1 and r["stocked"] and not r["need"] and not r["near"]),
        readyOnly=gate(rows,lambda r:r["stocked"] and not r["need"] and not r["near"]))

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--local-trial",action="store_true")
    parser.add_argument("--economy",action="store_true")
    parser.add_argument("--long-run",action="store_true")
    args=parser.parse_args()
    build()
    data=json.loads(subprocess.check_output([binfile,"--fixtures"]))
    assert len(data)==48 and len({(r["seed"],r["agent"],r["kind"]) for r in data})==48
    (dest/"fixtures.json").write_text(json.dumps(data,indent=2))
    inventory=json.loads((kb/"preview-inventory.json").read_text())
    for file,signature in inventory["sourceFiles"].items():
        assert hashlib.sha256(Path(file).read_bytes()).hexdigest()==signature
    if args.long_run:
        report=json.loads(subprocess.check_output([binfile,"--long-run"]))
        report["source"]=inventory["source"]
        assert len(report["runs"])==3 and all(len(r["checkpoints"])==66 for r in report["runs"])
        (kb/"preview-long-run.json").write_text(json.dumps(report,indent=2)+"\n",encoding="utf8")
        print("Accelerated simulation",sum(r["steps"] for r in report["runs"]),"world steps")
        if not args.economy and not args.local_trial:
            raise SystemExit(0)
    if args.economy:
        rows=json.loads(subprocess.check_output([binfile,"--economy"]))
        assert len(rows)==24
        report=dict(source=inventory["source"],steps=10000,rows=rows)
        (kb/"preview-economy.json").write_text(json.dumps(report,indent=2)+"\n",encoding="utf8")
        print("Audited",len(rows)*10000,"steps")
        # Keep the reproducible hint fixtures in sync with the same compiled source.
    result=dict(source=inventory["source"],mode="independent island-only hints on a common offline trajectory",
                horizon=300,paidCalls=0,fixtures={kind:aggregate([r for r in data if r["kind"]==kind]) for kind in ("ready","finishing","injured","hungry")})
    if args.local_trial:
        result["historical"]=trial()
    output=kb/("preview-policy.json" if args.local_trial else "preview-fixtures.json")
    output.write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
    print(json.dumps(result,indent=2))

