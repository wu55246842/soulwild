"""Opt-in developer-only counterfactual replay. No account needed, no player data exported."""
from pathlib import Path
from decimal import Decimal
import argparse,hashlib,json,os,re,statistics,subprocess
if not __debug__:raise RuntimeError("Enable assertions")
ROOT=Path(__file__).resolve().parents[1]
def aggregate(rows,side):
    jobs=visits=stock=deferred=changed=late=delivered=worked=0
    delays=[]
    for _,opts in rows:
        base,r=opts[0],opts[side]
        jobs+=r["jobs"]
        visits+=int(r["arrival"] is not None)
        stock+=r["gifts"]
        deferred+=int(r["deferred"])
        first=r["first"]
        previous=base["first"]
        changed+=int((first or [None])[0]!=(previous or [None])[0])
        late+=int(bool(previous and (not first or first[1]>previous[1])))
        worked+=int(r["jobs"]>0)
        if r["delivery"] is not None:
            delivered+=1
            delays.append(r["delivery"])
    return dict(windows=len(rows),workAnywhere=worked,firstSiteChanged=changed,firstActionLater=late,
        reachedHistoricalTarget=visits,workedAtHistoricalTarget=delivered,jobs=jobs,herbsDonated=stock,
        deferred=deferred,medianStepsToTargetJob=statistics.median(delays) if delays else None)

def study(exe):
    files=[ROOT/"saves"/f for f in ("before-flash.json","world.metrics.jsonl")]
    def identities():return [hashlib.sha256(p.read_bytes()).digest() for p in files]
    initial=identities()
    records=[json.loads(s,parse_float=Decimal) for s in files[1].read_bytes().splitlines()]
    assert len(records)==90 and all(e["model"]=="deepseek/deepseek-v4-flash" and e["stats"]["calls"]==i+1 for i,e in enumerate(records))
    payload=[[e["tick"],e["agent"],e["island"]] for e in records if e["current"] and e["aim"] and e["island"] in range(1,6)]
    assert len(payload)==89 and all(type(v) is int for p in payload for v in p)
    assert all(p[1] in range(3) and 0<=p[0]<=10**7 for p in payload)
    assert payload==sorted(payload,key=lambda x:x[0])
    assert exe.is_file() and ROOT/"target" in exe.resolve().parents and re.fullmatch("soulwild-[a-f0-9]+[.]exe",exe.name)
    allow="SYSTEMROOT WINDIR SYSTEMDRIVE TEMP TMP".split()
    env={k:v for k,v in os.environ.items() if k.upper() in allow}
    env.update(SW_TEST_ISLANDS=json.dumps(payload,separators=(",",":")),RUST_MIN_STACK="33554432")
    command=[exe,"--ignored","--exact","tests::replay_trial","--nocapture","--test-threads=1"]
    result=subprocess.run(command,env=env,cwd=ROOT,capture_output=True,timeout=300)
    assert identities()==initial
    assert result.returncode==0 and b"test result: ok. 1 passed;" in result.stdout,"Replay failed, output withheld"
    rows=[json.loads(line.split(b"ISLAND_PAIR ",1)[1]) for line in result.stdout.splitlines() if b"ISLAND_PAIR " in line]
    assert len(rows)==len(payload) and all(i==p[1] and len(s)==3 for (i,s),p in zip(rows,payload))
    def group(items):
        return {name:aggregate(items,i) for i,name in enumerate(("local","historical","random"))}
    stats=records[-1]["stats"]
    latency=sorted(e["stats"]["latency_ms"] for e in records)
    assert stats["success"]+stats["failures"]==len(records)
    return dict(stepsPerWindow=300,windowsOverlap=True,randomSeed=741,liveCallsAdded=0,originalsUnchanged=True,
        oldSandbox=dict(requests=len(records),input=stats["input"],output=stats["output"],
        unknownPrice=stats["unpriced"],missingUsage=stats["missing_usage"],reportedUSD=str(stats["usd"].quantize(Decimal("0.000000001"))),
        medianLatencyMs=statistics.median(latency),p95LatencyMs=latency[85]),allRoles=group(rows),
        byRole={name:group([r for r in rows if r[0]==i]) for i,name in enumerate(("explorer","healer","builder"))})

if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("--local-trial",required=True,action="store_true")
    p.add_argument("--test-binary",type=Path,required=True)
    args=p.parse_args()
    print(json.dumps(study(args.test_binary.resolve()),indent=2))
