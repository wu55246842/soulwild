"""Check both the debit-only study and the independent full-benefit sweep."""
import hashlib,json
from pathlib import Path

root=Path(__file__).resolve().parents[1]
kb=root/"knowledge_base"
def read(name):
    return json.loads((kb/name).read_text(encoding="utf8"))

def check():
    source=read("preview-inventory.json")["source"]
    rates=read("experiment-guild.json")
    ports=read("preview-guild-ports.json")
    for report,script in [(rates,"rates.rs"),(ports,"ports.rs")]:
        assert report["source"]==source and not report["paidCalls"]
        assert report["steps"]==3888000
        assert set(report["scripts"])=={"study.py",script}
        for name,signature in report["scripts"].items():
            assert signature==hashlib.sha256((root/"tests/policy"/name).read_bytes()).hexdigest()
    cases={(741,1),(49283,2),(0,0)}
    assert rates["reserves"]==[90,24,12,48,48,48]
    assert len(rates["rows"])==6
    assert {(r["seed"],r["difficulty"],r["emergency"]) for r in rates["rows"]}=={(s,d,m) for s,d in cases for m in (True,False)}
    for r in rates["rows"]:
        opts=r["variants"]
        assert [x["policy"] for x in opts]==[0,1,2]
        assert len(set(x["jobs"] for x in opts))==1
        assert not any(opts[0]["spent"])
        for x in opts:
            assert x["elapsed"]==216000 and len(x["samples"])==6
            assert [a+b for a,b in zip(x["spent"],x["samples"][-1])]==opts[0]["samples"][-1]
            assert max(x["firstFood"])<=1080 and x["firstFood"]==opts[0]["firstFood"]
            assert x["emptyStepsAfterWarmup"]==[0]*5 and x["maxIdle"]<900
        assert max(opts[2]["samples"][-1][3:]) < max(opts[1]["samples"][-1][3:]) < max(opts[0]["samples"][-1][3:])
    assert len(ports["rows"])==3 and {(r["seed"],r["difficulty"]) for r in ports["rows"]}==cases
    all_runs=[]
    for r in ports["rows"]:
        variants=r["options"]
        assert [v["choice"] for v in variants]==list(range(6))
        reference=next(t for t in rates["rows"] if t["seed"]==r["seed"] and not t["emergency"])["variants"][0]
        assert reference["samples"]==variants[-1]["samples"]
        for i,v in enumerate(variants):
            assert v["elapsed"]==216000 and len(v["samples"])==6
            assert v["empty"]==v["queue"]==[0]*5
            assert v["maxGap"]<900 and v["lowEnergyNoFood"]<360
            if i==5:
                assert v["gift"] is None and v["days"]==0 and not any(v["debits"]+v["funding"])
            else:
                assert v["gift"]==i and v["days"]==600
                assert v["funding"][i]==sum(v["funding"])==v["debits"][0]+sum(v["debits"][3:])>=240
                peak=v["peakAfter100Days"]
                assert peak[0]<300 and peak[1]<50 and max(peak[3:])<500
                assert all(90<=s[0]<=peak[0] and 48<=min(s[3:])<=max(s[3:])<500 for s in v["samples"][1:])
            all_runs.append(v)
    return dict(controls=rates["steps"],withEffects=ports["steps"],runs=len(all_runs),
                days=sum(r["days"] for r in all_runs),maxIdle=max(r["maxGap"] for r in all_runs),
                maxLowEnergyNoFood=max(r["lowEnergyNoFood"] for r in all_runs),
                peakIndividual=max(max(r["peakAfter100Days"][3:]) for r in all_runs if r["days"]))
if __name__=="__main__":print(check())
