"""Temporary offline campaign. Test migration, council UI and sustainable simulation."""
from pathlib import Path
import json, os, subprocess, tempfile
from forge_live import engine, root, wait, reject, key


def society(s):
    return s["voyage"]["living"]["villages"]["society"]


def check(s):
    v=s["voyage"]
    c=v["living"]["villages"]
    x=society(s)
    assert len(s["agents"])+len(x["heroes"])==12
    assert all(h["agent"]["decisions"]>10 and h["diary"] for h in x["heroes"])
    assert len(c["residents"])==len(x["citizens"])==sum(a["residents"] for a in v["living"]["towns"])
    assert x["births"]==sum(bool(a["parents"]) for a in x["citizens"])>0
    assert all(a["partner"] is None or x["citizens"][a["partner"]]["partner"]==i for i,a in enumerate(x["citizens"]))
    for i,r in enumerate(c["residents"]):
        if r.get("child") is not None:
            assert not r["experience"] and x["citizens"][i]["partner"] is None
    for k,o in enumerate(x["offices"]):
        assert o["treasury"]+o["spent"]==o["taxes"]+o["grants"]
        assert o["exported"]+o["intermediate"]==o["made"]
        assert o["received"]==o["processed"]+o["imported"]
        assert o["exported"]==x["offices"][(k+1)%5]["received"]+sum(b["from"]==k for b in x["fleet"])
    assert x["escrow"]==sum(f["bid"] for f in x["fleet"])
    assert x["delivered"]==sum(o["received"] for o in x["offices"])
    assert sum(o["taxes"] for o in x["offices"])==sum(b["taxes"] for b in x["companies"])
    for firm in x["companies"]:
        assert firm["funds"]+firm["purchases"]+firm["taxes"]==60+firm["sales"]
        assert firm["wins"]>0 and firm["losses"]>0
    return x


def main():
    exe=root/"target/release/soulwild.exe"
    with tempfile.TemporaryDirectory(prefix="sw-society-") as folder:
        env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
        env.update(TEMP=folder,TMP=folder,SOULWILD_TEST_DIR=folder,LOCALAPPDATA=folder,
                   TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432",UV_THREADPOOL_SIZE="1")

        def ui(lang,mode):
            subprocess.run(["node","--v8-pool-size=1","tests/pharmacy.cjs",lang,"society",mode],
                           env=env,cwd=root,timeout=30,check=True)

        save=Path(folder)/"check.slot1.json"
        with engine(exe,folder,env) as call:
            call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=False,
                 expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
            first=call()
            assert len(society(first)["heroes"])==3
        raw=save.read_bytes()
        old=json.loads(raw)
        assert old["schema"]==21
        old["schema"]=20
        del old["voyage"]["living"]["villages"]["society"]
        save.write_bytes(json.dumps(old).encode())
        with engine(exe,folder,env) as call:
            call("Load",slot=1,backup=0)
            assert not call()["voyage"]["living"]["villages"].get("society")
            ui("en","enable")
            assert call()["voyage"]==first["voyage"]
            reject(call,"Enterprise",**key(call()),order=dict(kind="charter_society",tick=0))
            before=call()
            action=dict(kind="wish",agent=0,tick=0,aim=7,nature=3)
            for bad in [dict(tick=1),dict(agent=3),dict(aim=10),dict(nature=5)]:
                reject(call,"Enterprise",**key(before),order={**action,**bad})
            ui("zh","wish")
            reject(call,"Enterprise",**key(before),order=action)
            assert society(call())["heroes"][0]["purpose"]==7
        save.write_bytes(raw)
        with engine(exe,folder,env) as call:
            call("Load",slot=1,backup=0)
            call("Auto",instance=first["voyage"]["id"],value=True)
            call("Speed",value=8)
            wait(call,lambda x:x["voyage"]["event"]==25)
            call("Speed",value=8)
            for n in (15,30,45,60):
                wait(call,lambda x:x["tick"]>=360*n)
                print("day",n,flush=True)
            call("Speed",value=0)
            final=call()
            x=check(final)
            v=final["voyage"]
            assert x["births"] and x["debates"] and not x["mediations"]
            assert len(v["history"])==24 and not v["living"]["pacts"]
            print("census",len(x["citizens"]),"births",x["births"],"married",sum(a["married"] for a in x["citizens"])//2,
                  "friends",sum(min(e["trust"])>=5 for e in x["ties"]),"feuds",x["debates"],
                  "towns",sum(o["town"] for o in x["offices"]),"victories",x["parties"],flush=True)
            print("tax",sum(o["taxes"] for o in x["offices"]),"deliveries",x["delivered"],
                  "output",[o["processed"] for o in x["offices"]],"won",[f["wins"] for f in x["companies"]],
                  "old trips",[p["trips"] for p in v["living"]["people"]],"gold",v["ledger"]["gold"],flush=True)
            print("hero actions",[h["agent"]["decisions"] for h in x["heroes"]],flush=True)
            assert all(o["processed"]>5 for o in x["offices"])
            ui("zh","news")
            ui("en","news")
        print("save bytes",save.stat().st_size,flush=True)
        with engine(exe,folder,env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==v
            prior=call()
            ui("en","mediate")
            assert society(call())["mediations"]==1
            reject(call,"Enterprise",**key(prior),order=dict(kind="mandate",port=0,policy=1,tick=prior["tick"]))
            ui("zh","mandate")
            after=call()
            assert after["voyage"]["ledger"]["gold"]==v["ledger"]["gold"]-5
            k=next(k for k,o in enumerate(society(after)["offices"]) if o["mandate"])
            reject(call,"Enterprise",**key(after),order=dict(kind="mandate",port=k,policy=0,tick=after["tick"]))
        with engine(exe,folder,env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==after["voyage"]
            call("Speed",value=8)
            wait(call,lambda s:s["tick"]>=after["tick"]+1800)
            call("Speed",value=0)
            old=check(call())
            assert not old["offices"][k]["mandate"]
            call("Inherit",instance=v["id"])
            call("Speed",value=0)
            fresh=call()
            inherited=society(fresh)
            for field in ("births","delivered","citizens","parties","companies","escrow"):
                assert inherited[field]==old[field],field
            assert len(inherited["heroes"])==9 and not inherited["history"]
            ui("en","inherit")
        with engine(exe,folder,env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==fresh["voyage"]
            call("Speed",value=8)
            wait(call,lambda s:s["tick"]>=1200)
            call("Speed",value=0)
            check(call())
        print("PASS society 20 to 21, bilingual interface, 60 days, 12 agents, households, tenders, elections, mediation and season")


if __name__=="__main__":
    main()
