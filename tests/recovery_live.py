"""Branch a single unmodified E09 test save. No access to normal save slots."""
from pathlib import Path
from urllib.error import HTTPError
from council_live import engine, root
from crossing_live import await_state, decide
from pharmacy_live import wait
import os, subprocess, tempfile

def main(route):
    exe=root/"target/release/soulwild.exe"
    with tempfile.TemporaryDirectory(prefix="sw-recovery-") as d:
        env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
        env.update(TEMP=d,TMP=d,SOULWILD_TEST_DIR=d,LOCALAPPDATA=d,TOKIO_WORKER_THREADS="1",
                   RUST_MIN_STACK="33554432",RUST_TEST_THREADS="1",UV_THREADPOOL_SIZE="1")
        def inspect(lang,mode,work):
            subprocess.run(["node","--v8-pool-size=1","tests/pharmacy.cjs",lang,mode,work],
                           env=env,cwd=root,check=True,timeout=20)
        def reject(call,args):
            try:call("Recovery",**args)
            except HTTPError as e:
                assert e.code==400
                e.close()
            else:raise AssertionError("stale or invalid plan accepted")
        with engine(exe,d,env) as call:
            call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,expeditions=True,delegate_letters=True)
            call("Speed",value=0)
            inspect("zh" if route else "en","queues","none")
            call("Speed",value=8)
            s=await_state(call,lambda v:v["event"]==6)
            world=s["voyage"]["id"]
            call("Auto",instance=world,value=False)
            await_state(call,lambda v:v["event"]==6 and v["waiting"])
            decide(call,1)
            await_state(call,lambda v:v["event"]==7 and v["waiting"])
            decide(call,route)
            await_state(call,lambda v:v["event"]==8 and v["waiting"])
            decide(call,1)
            await_state(call,lambda v:v["rescues"] and v["rescues"][0]["stage"]=="Signal")
            call("Assist",instance=world,event=8,stage="Signal",choice=3)
            base=await_state(call,lambda v:v["event"]==9 and v["waiting"])
            print("E09",base["tick"],base["voyage"]["ledger"],base["recoveryOffers"],flush=True)
            assert all(o["enabled"] for o in base["recoveryOffers"])
        path=Path(d)/"check.slot1.json"
        original=path.read_bytes()
        for work,lang in [("none","zh"),("pier","zh"),("rounds","en")]:
            path.write_bytes(original)
            with engine(exe,d,env) as call:
                call("Load",slot=1,backup=0)
                s=call()
                assert s["voyage"]==base["voyage"]
                if work!="none":
                    p=next(o["plan"] for o in s["recoveryOffers"] if o["plan"]["work"]==work)
                    key=dict(instance=world,generation=s["generation"],revision=8,plan=p)
                    reject(call,dict(key,plan=dict(p,ready=p["ready"]+1)))
                    assert call()["voyage"]==s["voyage"]
                    inspect(lang,"recovery",work)
                    reject(call,key)
                    started=call()
                    assert started["recoveryOffers"] is None
                    assert started["voyage"]["ledger"]=={k:v-p["cost"][k] for k,v in s["voyage"]["ledger"].items()}
                    assert started["voyage"]["recovery"]["plan"]==p
                decide(call,0)
                call("Auto",instance=world,value=True)
                call("Speed",value=3 if work=="rounds" else 8)
                if work=="rounds":
                    wait(call,lambda x:x["pharmacy"].get("coordination") or x["tick"]>=base["tick"]+1150)
                    call("Speed",value=0)
                    transit=call()
                    hint=transit["pharmacy"]["coordination"]
                    assert hint and hint["eta"]>transit["tick"]
                    port=transit["voyage"]["ports"][hint["port"]]
                    treated=min(port["patients"],hint["qty"])
                    assert (hint["queue"],hint["stock"])==(port["patients"]-treated,port["stock"][2]+hint["qty"]-treated)
                    en_route=path.read_bytes()
                    for language in ["zh","en"]:inspect(language,"transit",work)
                    call("Speed",value=8)
                wait(call,lambda x:x["tick"]>=base["tick"]+1370 or x["voyage"]["ending"] is not None)
                call("Speed",value=0)
                state=call()
                v=state["voyage"]
                job=v.get("recovery")
                if route==0:
                    assert v["ports"][0]["route"]==(work=="pier")
                if work=="none":assert job is None
                else:
                    assert len(job["days"])==3
                    for day in job["days"]:
                        need=day["queue"] or max(0,6-day["target_stock"])
                        amount=min(6,360-day["cash"]) if work=="pier" else min(2,need,max(0,day["stock"]-8))
                        assert day["amount"]==amount
                        if work=="rounds":
                            assert day["arrival"] is not None and day["eta"]<=state["tick"]
                            assert (day["eta"]==day["tick"])==(day["from"]==day["to"])
                    inspect("en" if lang=="zh" else "zh","review",work)
                print(work,state["tick"],v["ports"][0]["route"],job,flush=True)
            with engine(exe,d,env) as call:
                call("Load",slot=1,backup=0)
                assert call()["voyage"].get("recovery")==job
                if work=="rounds":
                    assert any(d["from"]!=d["to"] and d["amount"]>0 for d in job["days"])
                    inspect(lang,"review",work)
        # Fork the paused clinic save, keeping the six original outcomes independent.
        path.write_bytes(en_route)
        with engine(exe,d,env) as call:
            call("Load",slot=1,backup=0)
            current=call()
            assert current["pharmacy"]["coordination"]==hint
            q=next(o for o in current["pharmacy"]["offers"] if o["to"]==hint["port"])
            assert q["rounds"]["qty"]==hint["qty"]
            assert q["qty"]==min(6,q["source"]-8,12-hint["stock"])
            inspect("zh" if route else "en","reinforce",work)
            both=call()["voyage"]
            assert both["harbors"]["pharmacy"]["manifest"]==q
            assert both["ports"][q["from"]]["stock"][2]==q["source"]-q["qty"]
            assert both["ports"][q["to"]]==port
        with engine(exe,d,env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==both
            call("Speed",value=8)
            settled=wait(call,lambda x:x["voyage"]["harbors"]["pharmacy"]["last"] and x["tick"]>=hint["eta"])
            service=settled["voyage"]["harbors"]["pharmacy"]
            assert service["received"]==service["shipped"]==q["qty"]
            assert service["last"]["offer"]==q
            day=next(d for d in settled["voyage"]["recovery"]["days"] if d["eta"]==hint["eta"])
            assert day["arrival"] is not None
            print("PASS concurrent clinic and manual ferry, save, reload, arrival",flush=True)
        path.write_bytes(en_route)
        with engine(exe,d,env) as call:
            call("Load",slot=1,backup=0)
            prior=call()
            offer=prior["pharmacy"]["charter"]
            assert offer and prior["tick"]<offer["eta"]<offer["original"]==hint["eta"]
            key=dict(instance=world,generation=prior["generation"])
            def deny(quote):
                try:call("Charter",**key,offer=quote)
                except HTTPError as exc:
                    assert exc.code==400
                    exc.close()
                else:raise AssertionError("Invalid launch accepted")
            deny(dict(offer,fee=0))
            deny(dict(offer,tick=offer["tick"]-1))
            inspect("zh" if route else "en","launch","rounds")
            deny(offer)
            paid=call()["voyage"]
            assert paid["ledger"]==dict(prior["voyage"]["ledger"],gold=prior["voyage"]["ledger"]["gold"]-offer["fee"])
            assert paid["ports"]==prior["voyage"]["ports"]
            assert paid["harbors"]==prior["voyage"]["harbors"]
            assert paid["recovery"]["days"][-1]["charter"]==offer
        with engine(exe,d,env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==paid and not call()["pharmacy"]["charter"]
            call("Speed",value=3)
            settled=wait(call,lambda x:x["tick"]>=offer["original"])
            receipt=next(d for d in settled["voyage"]["recovery"]["days"] if d["tick"]==offer["start"])
            assert receipt["eta"]==offer["eta"] and receipt["arrival"] is not None
            print("PASS launch, saved steps",offer["original"]-offer["eta"],flush=True)
        print("PASS recovery branches, replay protection, reload, zero cloud calls")

if __name__=="__main__":
    for route in [1,0]:
        main(route)
