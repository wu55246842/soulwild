"""Measure automated simulation time only. Never infer participant minutes."""
import json,statistics,hashlib
from pathlib import Path
base=Path(__file__).resolve().parent
def read(name):return json.loads((base.parent/("preview-"+name+".json")).read_bytes())
def run():
    cases=read("expeditions")
    matrix=read("dispatch")
    inv=read("inventory")
    assert len(cases)==72 and matrix["base"]==inv["source"]
    assert len(matrix["rows"])==648
    def minutes(t):return round(t*0.420/60,3)
    def bounds(t):
        return dict(min=minutes(min(t)),median=minutes(statistics.median(t)),max=minutes(max(t)))
    def key(row):return row["seed"],row["difficulty"],row["role"]
    baseline={key(r):r["ticks"] for r in matrix["rows"] if r["arm"]==0}
    assert len(baseline)==72
    def times(c):
        assert [e["event"] for e in c["history"]]==list(range(1,25))
        t=[0]+[e["tick"] for e in c["history"]]
        assert t[-1]==c["endingStep"]==baseline[key(c)] and all(i<j for i,j in zip(t,t[1:]))
        return t
    ticks=[times(x) for x in cases]
    default=[r for r in matrix["rows"] if r["arm"]==1]
    assert len(default)==72 and {key(r) for r in default}==set(baseline)
    result=dict(script=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),source=inv["source"],tickSeconds=0.420,
        measuredHumanSessions=0,unit="nominal 1x simulation minutes without pauses, excludes reading and puzzles",
        styleChapters=[bounds([t[i]-t[i-8] for t in ticks]) for i in (8,16,24)],
        styleTotal=bounds([t[24] for t in ticks]),styleE07=bounds([t[7] for t in ticks]),
        onTimeTotal=bounds([x["ticks"] for x in default]),
        onTimeDifficulty=[bounds([x["ticks"] for x in default if x["difficulty"]==d]) for d in range(3)])
    print(result)
    return result
if __name__=="__main__":
    if not __debug__:raise SystemExit("Run without -O")
    import sys
    path=base/"pace-084.json"
    result=run()
    if "--record" in sys.argv:path.write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
    else:assert json.loads(path.read_bytes())==result
