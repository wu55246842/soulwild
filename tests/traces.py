from pathlib import Path
import json
kb=Path(__file__).resolve().parents[1]/"knowledge_base"

def generate(report):
    (kb/"routes.html").write_text(render(report),encoding='utf8')

def render(report):
    assert report["seed"]==741 and report["stop"]==95 and report["calls"]==0
    assert len(report["tiles"])==112*80 and all(type(t)==int and 0<=t<6 for t in report["tiles"])
    runs=report['runs']
    assert [r['kind'] for r in runs]==['fish','wolf','ore','ore','ruin','ruin']
    assert runs[4]['samples'][-1]==runs[5]['samples'][-1] and runs[4]['island']==runs[5]['island']==2
    assert runs[1]['samples'][-1]['hunts']>0 and runs[3]['samples'][-1]['hunts']==0
    for r in runs:
        points=r["samples"]
        assert points[0]["at"]==0 and points[-1]["at"]==95 and r["first"]==points[-1]["visited"][0]
        assert all(a["at"]<b["at"] for a,b in zip(points,points[1:]))
        for p in points:
            assert p["history"][-1]==p["pos"] and p["pos"] in range(8960)
            assert all(abs(a%112-b%112)+abs(a//112-b//112)==1 for a,b in zip(p["history"],p["history"][1:]))
    payload=json.dumps(report,separators=(',',':')).replace("<","\\u003c")
    return (kb.parent/"tests/routes.tpl").read_text(encoding="utf8").replace("__TRACE__",payload)
if __name__=="__main__":
    generate(json.loads((kb/"preview-personas.json").read_text()))

