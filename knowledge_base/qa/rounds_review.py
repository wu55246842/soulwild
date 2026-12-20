"""Verify the Green Sun long-run markers in addition to the normal endurance checks."""
import json,datetime as dt,hashlib
from endurance_review import read_logs,root
def check_samples(rows):
    points=[r for r in rows if r["stage"]=="sample"]
    if not points:return ["no samples"]
    issues=[]
    if points[0]["event"]!=2 or points[0]["tick"]!=95:issues.append("unexpected initial visit checkpoint")
    if any(r.get("visits")!=2 or r.get("clinic") is not True for r in points):
        issues.append("clinic or committed shifts missing")
    if any(x["guildDays"]>y["guildDays"] or x["guildGold"]>y["guildGold"] for x,y in zip(points,points[1:])):
        issues.append("guild counters regressed")
    if any(not all(isinstance(x,int) and x>=0 for x in p["food"]) or len(p["food"])!=5 for p in points):
        issues.append("invalid food observations")
    return issues
def review():
    result=[]
    for entry in read_logs("0.8.6"):
        log=root/"target"/entry["log"]/"samples.jsonl"
        # Avoid a false alarm if a new line arrived between the two reads.
        lines=log.read_bytes().splitlines(keepends=True)
        digest=hashlib.sha256()
        rows=[]
        for line in lines:
            if not line.endswith(b"\n"):break
            rows.append(json.loads(line))
            digest.update(line)
            if digest.hexdigest()==entry["readHash"]:break
        if digest.hexdigest()!=entry["readHash"]:raise ValueError("Evidence changed during review")
        entry["issues"].extend(check_samples(rows))
        if entry["issues"]:entry["status"]="investigate"
        result.append(entry)
    return result
if __name__=="__main__":
    data=review()
    print(json.dumps(dict(readAt=dt.datetime.now(dt.timezone.utc).isoformat(),runs=data),indent=2))
    if not data or any(r["issues"] for r in data):raise SystemExit(1)
