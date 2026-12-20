"""Validate accelerated QA independently of the wall-clock soak."""
import json
from pathlib import Path

kb=Path(__file__).resolve().parents[1]/"knowledge_base"

def check(source):
    data=json.loads((kb/"preview-long-run.json").read_text())
    base=json.loads((kb/"versions/0.6.0/preview-long-run.json").read_text())
    assert base["source"]=="acc1731bd7335003862d1a8eccdf099b07bc95e16083efcda370686dfb81ecd8"
    assert data["source"]==source and not data["wallClockSoak"] and not data["diskWritesTested"]
    assert data["cloudCalls"]==0 and data["continuationSteps"]==180
    assert data["worldStepsPerRun"]==1650000
    cases={(741,1),(49283,2),(0,0)}
    for group in ("runs","capacity"):
        assert len(data[group])==3
        assert {(r["seed"],r["difficulty"]) for r in data[group]}==cases
    for r in data["runs"]:
        old=next(x for x in base["runs"] if x["seed"]==r["seed"] and x["difficulty"]==r["difficulty"])
        h=r["guild"]
        assert h["days"]==r["steps"]//360-r["endingStep"]//360
        assert h["first"]==h["focus"]==1 and h["revision"]==1
        assert h["funding"]==[0,h["total"][0]+sum(h["total"][3:]),0,0,0]
        assert len(h["recent"])==7 and all(x["port"]==1 for x in h["recent"])
        assert [x["tick"] for x in h["recent"]]==[(r["steps"]//360-i)*360 for i in reversed(range(7))]
        def assets(c):return [c["cash"],c["food"],c["herbs"],*c["bags"]]
        assert [x+y for x,y in zip(assets(r["checkpoints"][-1]),h["total"])]==assets(old["checkpoints"][-1])
        assert all(a["jobs"]==b["jobs"] and a["decisions"]==b["decisions"] for a,b in zip(old["checkpoints"],r["checkpoints"]))
        assert 0<r["endingStep"]<8000 and r["steps"]==1650000
        assert r["simulatedDaysAfterEnding"]==r["steps"]//360-(r["endingStep"]-1)//360
        assert len(r["checkpoints"])==66
        assert r["delivered"][0]==0 and min(r["delivered"][1:])>0
        assert sum(r["delivered"])+r["afloat"]==r["shipped"] and 0<=r["afloat"]<=20
        assert 6*(r["steps"]//360)<=r["catch"]<=10*(r["steps"]//360)
        assert r["allPortsEmptyAfterDaily"]==[0,0]
        assert r["noFoodAfterDaily"]==r["worstStreak"]==r["emptyTicks"]==[0]*5
        assert max(r["maxGap"])<=900 and min(r["lastAction"])>=r["steps"]-900
        assert r["queueAtCapAfterDaily"]==[0]*5
        last=[0,0,0]
        for i,c in enumerate(r["checkpoints"],1):
            assert 90<=c["cash"]<300 and 24<=c["food"]<50 and 48<=min(c["bags"])<=max(c["bags"])<500
            assert c["tick"]==i*25000 and 0<c["bytes"]<100000
            assert len(c["decisions"])==3 and all(x>y for x,y in zip(c["decisions"],last))
            last=c["decisions"]
    for r in data["capacity"]:
        assert r["guild"]["days"]==250 and r["guild"]["total"][2]>0
        assert 24<=r["stores"]["food"]<=60 and 12<=r["stores"]["herb"]<=36
        assert r["steps"]==90000 and r["daysAfterWarmup"]==240
        assert len(r["firstFood"])==5 and 0<min(r["firstFood"])<=max(r["firstFood"])<=1080
        assert r["noFoodAfterDaily"]==[0]*5 and r["missedProduction"]==[[0]*3]*5
        assert len(r["output"])==5 and all(min(x[0],x[1],x[3])>=240 for x in r["output"])
    return dict(steps=sum(x["steps"] for x in data["runs"]),
        sharedGold=[r["checkpoints"][-1]["cash"] for r in data["runs"]],
        peakSampledGold=max(max(c["bags"]) for r in data["runs"] for c in r["checkpoints"]),
        guildSettlements=sum(r["guild"]["days"] for r in data["runs"]),
        checkpoints=sum(len(x["checkpoints"]) for x in data["runs"]),
        largestSave=max(c["bytes"] for x in data["runs"] for c in x["checkpoints"]),
        shipped=sum(x["shipped"] for x in data["runs"]),
        received=sum(sum(x["delivered"]) for x in data["runs"]),
        afloat=sum(x["afloat"] for x in data["runs"]),
        portDaysWithoutFood=sum(sum(x["noFoodAfterDaily"]) for x in data["runs"]),
        capacitySteps=sum(x["steps"] for x in data["capacity"]),
        slowestPortRestart=max(max(x["firstFood"]) for x in data["capacity"]),
        missedProductionAfterWarmup=sum(sum(z) for x in data["capacity"] for z in x["missedProduction"]))
if __name__=="__main__":
    print(check(json.loads((kb/"preview-inventory.json").read_text())["source"]))
