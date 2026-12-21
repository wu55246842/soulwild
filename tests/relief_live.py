"""Replay one unedited test-world save through both localized decision handlers."""
import os, subprocess, tempfile
from pathlib import Path
from council_live import engine, root
from pharmacy_live import wait, reject

def candidate(s):
    p = s["pharmacy"]
    if p["available"]:
        for i, port in enumerate(p["reviewable"]):
            if port is not None and any(q["to"] == port for q in p["offers"]):
                return i

def main():
    exe = root / "target/release/soulwild.exe"
    with tempfile.TemporaryDirectory(prefix="sw-reports-") as d:
        env = {k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
        env.update(TEMP=d,TMP=d,SOULWILD_TEST_DIR=d,LOCALAPPDATA=d,TOKIO_WORKER_THREADS="1",
                   RUST_MIN_STACK="33554432",RUST_TEST_THREADS="1",UV_THREADPOOL_SIZE="1")
        with engine(exe,d,env) as call:
            call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,
                 expeditions=True,delegate_letters=True)
            for _ in range(8):
                call("Speed",value=8)
                wait(call,lambda s:candidate(s) is not None or s["tick"]>5200)
                call("Speed",value=0)
                start=call()
                i=candidate(start)
                if i is not None:break
                assert start["tick"]<=5200, "No eligible firsthand reports"
            assert i is not None
        save=Path(d)/"check.slot1.json"
        original=save.read_bytes()
        def report(s):
            return s["voyage"]["harbors"]["reports"][i]
        r=report(start)
        quote=next(q for q in start["pharmacy"]["offers"] if q["to"]==r["port"])
        print("Observed",i,r,"paused",start["tick"],quote,flush=True)
        for mode,lang in [("decline","zh"),("approve","en"),("decline","en"),("approve","zh")]:
            save.write_bytes(original)
            with engine(exe,d,env) as call:
                call("Load",slot=1,backup=0)
                before=call()
                assert report(before)==r and before["tick"]==start["tick"]
                v,p=before["voyage"],before["pharmacy"]
                key=dict(instance=v["id"],day=p["day"],revision=p["revision"],generation=before["generation"])
                reject(call,**key,order=dict(kind="approve",agent=i,tick=r["tick"]-1,offer=quote))
                subprocess.run(["node","--v8-pool-size=1","tests/pharmacy.cjs",lang,mode,str(i)],
                               env=env,cwd=root,check=True,timeout=20)
                reject(call,**key,order=dict(kind="decline",agent=i,tick=r["tick"]))
                after=call()
                if mode=="decline":
                    assert report(after)["response"]["state"]=="declined"
                    assert after["voyage"]["ports"]==v["ports"]
                    assert after["voyage"]["harbors"]["pharmacy"]["shipped"]==0
                else:
                    assert report(after)["response"]["state"]=="sent"
                    assert after["voyage"]["ports"][quote["from"]]["stock"][2]==quote["source"]-quote["qty"]>=8
                    call("Speed",value=1)
                    landed=wait(call,lambda s:report(s)["response"]["state"]=="delivered")
                    call("Speed",value=0)
                    receipt=landed["voyage"]["harbors"]["pharmacy"]["last"]
                    assert receipt["offer"]==quote and receipt["treated"]==report(landed)["response"]["treated"]
                    print("Landed",receipt,flush=True)
                final=report(call())
            with engine(exe,d,env) as call:
                call("Load",slot=1,backup=0)
                assert report(call())==final
        print("PASS isolated decisions, receipts, reload, zero cloud calls")

if __name__=="__main__":
    main()
