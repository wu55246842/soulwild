"""Collect actual accepted choices, using only the shipped service and disposable slots."""
from pathlib import Path
import tempfile, json, time
from upgrade import root, current, unpack, run, send, get, sha

def paused():
    for _ in range(1400):
        g=get()
        assert g["saved"] and not g["cloud"]["stats"]["calls"]
        if g["speed"]==0:
            return g
        time.sleep(.025)
    raise TimeoutError("No pause after command")

def path(n,begin=None):
    seed=[741,0,49283,4294967295][n]
    difficulty=[1,2,0,2][n]
    send("Begin",seed=seed,slot=1,difficulty=difficulty,auto=False,expeditions=True,**(begin or {}))
    key=get()["voyage"]["id"]
    decisions=[]
    for _ in range(80):
        g=paused()
        v=g["voyage"]
        e=v["event"]
        if e==25:
            break
        if g["watch"]:
            w=g["watch"]
            params=dict(instance=key,id=w["id"],turn=len(v["alerts"][-1]["moves"]))
            order=25 if n==3 else 27+n
            send("Direct",**params,order=order)
            send("Direct",expected=400,**params,order=order)
        elif g["rescue"]:
            r=v["rescues"][-1]
            params=dict(instance=key,event=r["event"],stage=r["stage"])
            if r["stage"]=="Signal":
                o=next((x for x in g["rescue"]["offered"] if x["enabled"]),None)
                if o is not None and n!=1:
                    send("Assist",**params,choice=o["agent"],term=o["term"])
                else:
                    send("Assist",**params,choice=3)
            else:
                assert r["stage"]=="Triage"
                send("Assist",**params,choice=int(not g["rescue"]["medicine"] or n==2))
        elif g["field"]:
            m=g["field"]["mission"]
            if m["agent"] is None:
                send("Scout",instance=key,id=m["id"],agent=(m["id"]+n)%3,detour=bool(n%2))
            else:
                send("Report",instance=key,id=m["id"],answer=n%2)
        else:
            assert v["waiting"]
            rev=v["revision"]
            if e in (17,23):
                while True:
                    c=g["voyage"]["encounters"][-1]
                    if c["retreat"] or c["cleared"]: break
                    turn=len(c["plays"])
                    play=[c["pattern"][turn],c["pattern"][turn],3,(c["pattern"][turn]+1)%3][n]
                    send("Respond",instance=key,revision=rev,round=turn,play=play)
                    g=get()
            choice=n%2
            if e==3 and n==3: choice=0
            if e==7: choice=n
            if e==17 and n>1: choice=0
            if e==24: choice=[0,2,1,2][n]
            if not g["options"][choice]["enabled"]:
                assert e in (3,5,6,7,10,11,15,17,18,21), (e,choice)
                send("Borrow",instance=key,revision=rev,choice=choice)
            send("Decide",instance=key,revision=rev,choice=choice,command=f"e-{e}")
            decisions.append(choice)
            if e==1: send("Speed",value=8)
    assert e==25 and len(decisions)==24 and v["ending"]==decisions[-1]
    assert [r["choice"] for r in v["history"]]==decisions
    assert all(x["closed"] for x in v["journal"]["missions"])
    assert all(r["stage"]=="Done" for r in v["rescues"])
    assert len(v["encounters"])==2
    if n==0:
        for idx in range(6):
            send("Letter",instance=key,id=idx,choice=1)
            send("Letter",expected=400,instance=key,id=idx,choice=1)
        assert all(t["fulfilled"] and t["answer"]==1 for t in get()["threads"])
    return dict(seed=seed,difficulty=difficulty,decisions=decisions,tick=g["tick"],calls=g["cloud"]["stats"]["calls"],
        surveys=[m["answer"] for m in v["journal"]["missions"]],rescues=[r["treatment"] for r in v["rescues"]],
        challenges=v["encounters"],boards=v["alerts"],hired=6 if n==0 else 0)

def audit(rows):
    assert len(rows)==4
    for r in rows:
        assert [m["id"] for m in r["boards"]]==list(range(5))
    for j in range(5):
        assert [r["boards"][j]["advisor"] for r in rows]==[0,1,2,None]
        assert rows[3]["boards"][j]["moves"]==[25] and not rows[3]["boards"][j]["secured"]
    for e in range(1,25):
        assert {r["decisions"][e-1] for r in rows}==set(range({7:4,24:3}.get(e,2))),e
    for i in range(6):
        assert {r["surveys"][i] for r in rows}=={0,1}
    assert {a for r in rows for a in r["rescues"]}=={0,1,2}
    assert sum(r["hired"] for r in rows)==6
    assert all(r["calls"]==0 for r in rows)
    for i in range(2):
        assert {c["retreat"] for c in [r["challenges"][i] for r in rows]}=={True,False}
        assert rows[3]["challenges"][i]["damage"]>0
        assert rows[2]["challenges"][i]["plays"]==[3]
        assert rows[0]["challenges"][i]["cleared"]
    return sum(len({row["decisions"][e] for row in rows}) for e in range(24))

def main():
    with tempfile.TemporaryDirectory(prefix="sw-choices-") as tmp:
        home=Path(tmp)
        exe=unpack(current,home/"bin")
        rows=[]
        for n in range(4):
            profile=home/f"route-{n}"
            profile.mkdir()
            def play():
                rows.append(path(n))
            run(exe,profile,play)
            print("PASS route",n,rows[-1]["tick"],rows[-1]["rescues"],flush=True)
        report=dict(engine=sha(exe.read_bytes()),routes=rows,mainOptions=audit(rows))
        (root/"knowledge_base/preview-options.json").write_text(json.dumps(report,indent=2)+"\n",encoding="utf8")
        print("Options reached",report["mainOptions"])
if __name__=="__main__":
    main()

