"""Reconstruct private-letter outcomes without the game's advice or callback functions."""
from pathlib import Path
import json
from collections import Counter
kb=Path(__file__).resolve().parents[1]/"knowledge_base"
def read(name):
    return json.loads((kb/("preview-"+name+".json")).read_text(encoding="utf8"))

def matrix():
    counts=Counter()
    per=[Counter() for _ in range(6)]
    for row in read("expeditions"):
        book=row["pledges"]
        assert book["delegate"] and len(book["entries"])==len(row["letters"])==6
        ticks={r["event"]:r["tick"] for r in row["history"]}
        assert len(ticks)==24 and ticks[24]==row["endingStep"]
        orders=set()
        version=0
        for i,(src,due,end,who) in enumerate([(7,12,21,1),(4,14,20,0),(2,10,19,1),(3,11,18,2),(1,9,15,0),(8,16,22,2)]):
            r,letter=book["entries"][i],row["letters"][i]
            assert r["signed"]==letter["choice"]
            assert r["via_agent"]==(r["signed"] is not None)
            if r["signed"] is None:
                state="skipped"
                assert not letter["fulfilled"] and r["event"]==0
            else:
                version+=1
                assert src<r["event"]<due and ticks[r["event"]-1]<=letter["tick"]<=ticks[r["event"]]
                assert (letter["source"],letter["recipient"])==(src,who)
                if r["signed"]==1:
                    assert letter["fulfilled"]
                    state="hired"
                else:
                    assert r["signed"]==0
                    if r["notice"] is not None:
                        assert letter["tick"]<=r["notice"]<=ticks[due]
                        version+=1
                    limit=ticks[due] if r["notice"] is None else ticks[end]
                    a=r["arrived"]
                    assert (a is not None)==letter["fulfilled"]==(r["order"] is not None)
                    if a is not None:
                        assert letter["tick"]<a<=ticks[24] and r["order"] not in orders
                        orders.add(r["order"])
                        version+=1
                    if a is not None and a<=limit:
                        assert r["benefit"]==ticks[end] and r["missed"] is None
                        state="kept" if r["notice"] is None else "extended"
                    else:
                        assert r["missed"]==limit and r["benefit"] is None
                        state="missed" if a is None else "repaired"
                    version+=1
            if state in ("skipped","hired"):
                assert all(r[k] is None for k in ["benefit","arrived","order","missed","notice"])
            counts[state]+=1
            per[i][state]+=1
        assert version==book["version"]
    assert sum(counts.values())==432 and all(counts[k]>0 for k in ("kept","hired","skipped"))
    return dict(counts=dict(counts),byLetter=list(map(dict,per)))

def all_teams():
    import hashlib,itertools
    data=read("crews")
    assert data["source"]==read("inventory")["source"] and not data["paidCalls"]
    assert set(data["scripts"])=={"study.py","crews.rs"}
    for name,h in data["scripts"].items():
        assert hashlib.sha256((kb.parent/"tests"/"policy"/name).read_bytes()).hexdigest()==h
    rows=data["rows"]
    inputs=set(itertools.product([741,49283],range(3),itertools.product(range(6),repeat=3)))
    assert len(rows)==len(inputs)==1296
    results=[Counter() for _ in range(6)]
    endings=Counter()
    cancellations=0
    for seed,diff,roles,ending,ticks,letters,trips,rev in rows:
        inputs.remove((seed,diff,tuple(roles)))
        assert len(ticks)==24 and all(a<b for a,b in zip(ticks,ticks[1:]))
        assert len(letters)==6 and ending in (0,1,2)
        endings[ending]+=1
        version=0
        orders={x[0]:x[1:] for x in trips}
        assert len(orders)==len(trips)
        for i,(src,deadline,gift,who,port) in enumerate([(7,12,21,1,2),(4,14,20,0,4),(2,10,19,1,1),(3,11,18,2,3),(1,9,15,0,0),(8,16,22,2,0)]):
            signed,event,t,notice,miss,at,benefit,serial,delegate,fulfilled=letters[i]
            assert delegate==(signed is not None)
            version+=int(delegate)+sum(x is not None for x in (notice,miss,at,benefit))
            if delegate:
                assert src<event<deadline and ticks[event-2]<=t<=ticks[event-1]
            if signed!=0:
                assert signed in (1,None) and (signed==1)==fulfilled
                assert all(x is None for x in (notice,miss,at,benefit,serial))
                state="hired" if signed==1 else "skipped"
            else:
                assert (at is not None)==fulfilled==(serial is not None)
                if notice is not None:
                    assert t<=notice<=ticks[deadline-1]
                if fulfilled:
                    agent,island,origin,arrived,deposit,canceled=orders.pop(serial)
                    assert (agent,island)==(who,port) and t<=origin<at==arrived and not canceled
                    assert deposit==(4 if miss is not None and origin>miss else 0)
                limit=ticks[(gift if notice is not None else deadline)-1]
                if fulfilled and at<=limit:
                    assert miss is None and benefit==ticks[gift-1]
                    state="extended" if notice is not None else "kept"
                else:
                    assert miss==limit and benefit is None
                    state="repaired" if fulfilled else "missed"
            results[i][state]+=1
        assert version==rev
        for who,port,origin,arrived,deposit,canceled in orders.values():
            assert canceled and arrived is None and deposit==0
            assert any(d[1:3]==[who,port] and d[3]>origin and d[4] is not None for d in trips)
            cancellations+=1
    assert not inputs and len(endings)==3
    assert all(c["kept"]>0 and c["skipped"]>0 for c in results)
    return dict(cases=len(rows),canceledThenResent=cancellations,byLetter=list(map(dict,results)),totals=dict(sum(results,Counter())),
                durationSteps=[min(x[4][-1] for x in rows),max(x[4][-1] for x in rows)])

def check():
    report=matrix()
    report["teams"]=all_teams()
    report["clinicComparison"]=comparison()
    audit=read("mandate")
    assert audit["engine"]==read("inventory")["engine"] and audit["migration"]==[8,11]
    assert audit["previous"]=="ce5e261ea97ee3de8bef8c3773e3e4c0e81f16c96305a0c520348ebdd61e78fc"
    assert audit["oldWriteBlocked"] and audit["staleBlocked"] and audit["revoked"] and not audit["calls"]
    assert audit["interrupted"]<audit["delivery"]["arrived"]<audit["delivery"]["benefit"]
    assert audit["order"]==audit["delivery"]["order"] and audit["revision"]==3
    report["authorityUpgrade"]=audit["migration"]
    trial=read("pledges")
    assert trial["migration"]==[7,11] and trial["previous"]=="f7c08402bc17beb6a068d09ba8391890ab0837008bd33a42cc58420cc010750b"
    assert trial["engine"]==read("inventory")["engine"] and not trial["calls"]
    assert all(trial[k] for k in ("oldWriteBlocked","recovered","replayBlocked"))
    a,b=trial["extension"],trial["repair"]
    assert trial["checkpoint"]==a["notice"]==95<a["arrived"]<a["benefit"] and a["missed"] is None
    assert b["missed"]<b["arrived"] and b["benefit"] is None
    for r,d in [(a,trial["receipt"]),(b,trial["repairReceipt"])]:
        assert r["order"]==d["serial"] and r["arrived"]==d["delivered"] and not d["canceled"]
        assert d["agent"]==d["island"]==0
    assert all(0<=a<3 and t>trial["repairReceipt"]["origin"] and amount>=0 for a,t,amount in trial["dues"])
    assert trial["refundGold"]-trial["depositGold"]==trial["repairReceipt"]["reward"]+sum(x[2] for x in trial["dues"])
    assert trial["repairReceipt"]["deposit"]==4 and trial["receipt"]["deposit"]==0
    for i,row in enumerate(read("journey")["runs"]):
        assert row["promiseDue"]==[15,9][i] and (row["promise"]["notice"] is None)==bool(i)
        assert row["promise"]["missed"]<row["tick"] and row["promise"]["benefit"] is None
    return dict(**report,migration=trial["migration"],delivered=a["arrived"],repaired=b["arrived"])
def comparison():
    import hashlib
    def prior(name):return json.loads((kb/"versions/0.8.0"/("preview-"+name+".json")).read_text(encoding="utf8"))
    regular=prior("crews")
    extra=prior("restock")
    hold=prior("availability")
    assert regular["scripts"]==extra["scripts"] and extra["source"]==regular["source"]==hold["base"]
    assert not hold["paidCalls"] and not extra["paidCalls"]
    assert hashlib.sha256((kb/"versions/0.8.0/availability.py").read_bytes()).hexdigest()==hold["script"]
    def key(x):return (x[0],x[1],tuple(x[2]))
    base={key(r):r for r in regular["rows"]}
    bought={key(r):r for r in extra["rows"]}
    assert base.keys()==bought.keys() and hold["cases"]==len(base)
    missing={key(r) for r in regular["rows"] if r[5][2][4] is not None}
    assert missing=={key(x) for x in regular["clinic"]} and len(missing)==15
    assert all(x[3][1]==1 and x[3][3]>0 for x in regular["clinic"])
    assert {key(r) for r in hold["changed"]}==missing and not hold["missed"]
    assert all(r[5][2][0] is None and base[key(r)][3:5]==r[3:5] for r in hold["changed"])
    changes={key(x) for x in extra["purchases"]}
    assert len(changes)==2 and changes=={k for k in base if base[k]!=bought[k]}
    assert missing-changes=={key(x) for x in extra["clinic"]}
    for x in extra["purchases"]:
        t,k,price,qty,gold,debt,stock,order=x[3]
        assert k!=1 and 0<qty<=2 and price*qty<=12 and gold>=25+debt+price*qty and stock-qty>=4
        row=bought[key(x)]
        assert row[3]==base[key(x)][3] and row[5][2][6]==row[4][18]
        assert any(d[:4]==[order,1,1,t] and d[4] for d in row[6])
    actual=read("crews")
    expected=base|{key(x):x for x in hold["changed"]}
    assert {key(x):x for x in actual["rows"]}==expected and not actual["clinic"] and not actual["purchases"]
    return dict(baselineMisses=len(missing),purchaseMisses=len(extra["clinic"]),waitMisses=len(hold["missed"]),waitSkipped=len(hold["changed"]),matched=len(expected))

if __name__=="__main__":print(check())
