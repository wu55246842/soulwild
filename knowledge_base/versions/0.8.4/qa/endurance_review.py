"""Offline read-only 24-hour evidence review. No user saves, network, API or process control."""
import collections,datetime as dt,hashlib,json,statistics,sys
from pathlib import Path
root=Path(__file__).resolve().parents[2]
def timestamp(row):
    time=dt.datetime.fromisoformat(row["time"].replace("Z","+00:00"))
    if time.tzinfo is None:raise ValueError("Missing time zone")
    return time.timestamp()

def audit(events,engine,now):
    if not events or events[0]["stage"]!="start" or events[0]["engine"]!=engine:
        raise ValueError("Wrong engine or missing start")
    origin=timestamp(events[0])
    samples=[e for e in events if e["stage"]=="sample"]
    times=[timestamp(e) for e in samples]
    last=times[-1] if times else origin
    duration=last-origin
    alarms=[]
    def check(ok,label):
        if not ok:alarms.append(label)
    check(all(timestamp(x)<=timestamp(y) for x,y in zip(events,events[1:])),"clock discontinuity")
    check(all(e["stage"] in {"sample","reloaded","cold-reload","pass"} for e in events[1:]),"unexpected stage or termination")
    check(all(i==e["step"] for i,e in enumerate(samples)),"missing or repeated observation")
    check(len({x["pid"] for x in samples})<=1,"process replaced")
    check(all(x["saved"] and x["cloudCalls"]==0 for x in samples),"save failure or model call")
    check(all(x["tick"]<y["tick"] and x["history"]<=y["history"] and x["shipped"]<=y["shipped"]
        and x["jobs"]<=y["jobs"] for x,y in zip(samples,samples[1:])),"world stalled or counters regressed")
    gap=max((b-a for a,b in zip([origin]+times,times)),default=0)
    check(gap<=400,"sampling gap")
    check(last<=now+5,"future timestamp")
    complete=events[-1]["stage"]=="pass"
    if not complete:check(now-last<=420,"stale observations")
    hourly=collections.defaultdict(list)
    for point,t in zip(samples,times):
        hourly[int((t-origin)//3600)].append(point["bytes"])
    medians=[dict(hour=k+1,count=len(values),medianPrivateBytes=statistics.median(values),
        peakPrivateBytes=max(values)) for k,values in sorted(hourly.items())]
    full=[v["medianPrivateBytes"] for v in medians if v["count"]>=10]
    delta=full[-1]-full[0] if len(full)>1 else None
    rising=any(all(a<b for a,b in zip(full[i:i+5],full[i+1:i+6])) for i in range(len(full)-5))
    reloads=[x for x in events if x["stage"]=="reloaded"]
    expected=[i for i in range(11,len(samples)-1,12)]
    if not complete and len(samples)%12==0 and len(reloads)>len(expected):expected.append(len(samples)-1)
    check([x["step"] for x in reloads]==expected,"reload evidence incomplete")
    for x in reloads:
        i=x["step"]
        check(0<=i<len(samples) and x["calls"]==0 and samples[i]["pid"]==x["pid"]
            and x["tick"]>=samples[i]["tick"] and (i+1==len(samples) or x["tick"]<samples[i+1]["tick"]),"reload mismatch")
    cold=[x for x in events if x["stage"]=="cold-reload"]
    speeds=sorted({x["speed"] for x in samples})
    if complete:
        check(duration>=86400,"short run")
        check({1,3,8}.issubset(speeds),"missing speed")
        check(len(reloads)>=23,"not enough reloads")
        check(len(cold)==1 and events[-2]["stage"]=="cold-reload" and cold[0]["matched"] and not cold[0]["calls"]
            and cold[0]["events"]==24 and bool(samples) and cold[0]["tick"]>=samples[-1]["tick"],"cold restart unverified")
        check(bool(samples) and samples[-1]["history"]==24 and samples[-1]["surveys"]==6 and samples[-1]["rescues"]==3
            and samples[-1]["quests"]==[3]*3 and samples[-1]["boards"]==5 and samples[-1]["guildDays"]>0
            and samples[-1]["guildGold"]>=240 and samples[-1]["shipped"]>0
            and 0<samples[-1]["kept"]<=samples[-1]["accepted"]<=6,"content or logistics incomplete")
    return dict(engine=engine,samples=len(samples),elapsedSeconds=int(duration),maxGapSeconds=round(gap,1),
        lastTick=samples[-1]["tick"] if samples else None,speeds=speeds,reloads=len(reloads),coldRestart=len(cold),
        hourly=medians,medianChangeBytes=delta,sixRisingHours=rising,issues=alarms,
        status="investigate" if alarms else "needs-review" if complete else "in-progress",releaseApproved=False)

def read_logs(version):
    package=root/"dist"/("Soulwild-"+version+"-preview")
    info=json.loads((package/"manifest.json").read_bytes())
    digest=hashlib.sha256((package/"Engine.exe").read_bytes()).hexdigest()
    if info["files"]["Engine.exe"]!=digest:raise ValueError("Engine changed")
    for log in sorted((root/"target").glob("endurance-*/samples.jsonl")):
        raw=log.read_bytes()
        lines=raw.splitlines(keepends=True)
        if not lines or not lines[0].endswith(b"\n"):continue
        if json.loads(lines[0]).get("engine")!=digest:continue
        if not lines[-1].endswith(b"\n"):lines.pop()
        records=[json.loads(s) for s in lines]
        result=audit(records,digest,dt.datetime.now(dt.timezone.utc).timestamp())
        result.update(log=log.parent.name,readHash=hashlib.sha256(b"".join(lines)).hexdigest())
        yield result
if __name__=="__main__":
    import re
    versions=sys.argv[1:] or ["0.8.4"]
    if not all(re.fullmatch(r"\d+\.\d+\.\d+",v) for v in versions):raise SystemExit("Invalid version")
    data={version:list(read_logs(version)) for version in versions}
    print(json.dumps(data,indent=2))
    if any(not rows or any(row["issues"] for row in rows) for rows in data.values()):raise SystemExit(1)
