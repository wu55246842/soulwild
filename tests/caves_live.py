"""Replay both sides of a cave save in an isolated offline engine."""
from pathlib import Path
from urllib.error import HTTPError
import os, tempfile, subprocess
from council_live import engine, root
from pharmacy_live import wait

if not __debug__:
    raise RuntimeError("Enable assertions")

def reject(call,action,**args):
    try:
        call(action,**args)
    except HTTPError as exc:
        assert exc.code==400
        exc.close()
    else:
        raise AssertionError("Invalid action was accepted")

def revisit(call,site):
    for _ in range(12):
        s=call()
        candidates=[(i,c["invite"]) for i,c in enumerate(s["grotto"]["crew"]) if c["invite"] is not None]
        if s["grotto"]["sites"][site]["ready"] and candidates:
            break
        call("Speed",value=3)
        wait(call,lambda x:x["tick"]>=s["tick"]+60)
        call("Speed",value=0)
    else:
        raise AssertionError((site,s["grotto"]["crew"],s["voyage"]["ledger"]))
    def order(kind,**args):
        state=call()
        call("Dive",instance=state["voyage"]["id"],generation=state["generation"],order=dict(kind=kind,**args))
        return call()
    s=order("enter",site=site,team=candidates[0])
    for _ in range(16):
        if not s["grotto"]["active"]:break
        b=s["grotto"]["board"]
        move=0 if b["depth"]<3 else 2 if b["exposed"] else 4 if b["charge"]==2 else 3
        s=order("move",turn=b["turn"],choice=move)
    assert s["voyage"]["dives"][-1]["outcome"]=="won"
    data=order("claim",run=len(s["voyage"]["dives"])-1,split="supply")
    prize=data["voyage"]["dives"][-1]["prize"]
    for item,amount in [("herb",prize["herbs"]),("ore",prize["ore"])]:
        assert data["voyage"]["ledger"][item]==s["voyage"]["ledger"][item]+amount
    print("PASS revisit and supply",site,flush=True)

def main():
    exe=root/"target/release/soulwild.exe"
    with tempfile.TemporaryDirectory(prefix="sw-caves-") as folder:
        env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
        env.update(TEMP=folder,TMP=folder,SOULWILD_TEST_DIR=folder,LOCALAPPDATA=folder,
                   TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432",UV_THREADPOOL_SIZE="1")
        def ui(lang,mode):
            subprocess.run(["node","--v8-pool-size=1","tests/pharmacy.cjs",lang,"cave",mode],
                           env=env,cwd=root,timeout=25,check=True)
        def key(s):
            return dict(instance=s["voyage"]["id"],generation=s["generation"])
        save=Path(folder)/"check.slot1.json"
        with engine(exe,folder,env) as call:
            call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=False,expeditions=True,delegate_letters=True)
            base=call()
            assert [s["open"] for s in base["grotto"]["sites"]]==[True,False,False]
            reject(call,"Dive",**key(base),order=dict(kind="enter",site=2,team=[0,1]))
            ui("zh","start")
            fork=call()
            assert fork["grotto"]["active"] and fork["grotto"]["board"]["turn"]==3
            assert base["voyage"]["ledger"]["food"]==fork["voyage"]["ledger"]["food"]+1
            reject(call,"Speed",value=1)
            reject(call,"Dive",**key(fork),order=dict(kind="move",turn=3,choice=4))
            reject(call,"Dive",**key(base),order=dict(kind="leave"))
            assert call()["voyage"]==fork["voyage"]
        raw=save.read_bytes()
        for branch,lang in [("withdraw","zh"),("gift","en"),("sell","zh")]:
            save.write_bytes(raw)
            with engine(exe,folder,env) as call:
                call("Load",slot=1,backup=0)
                assert call()["grotto"]==fork["grotto"]
                ui(lang,branch)
                result=call()
                run=result["voyage"]["dives"][0]
                assert result["tick"]==base["tick"] and not result["grotto"]["active"]
                if branch=="withdraw":
                    assert run["outcome"]=="left" and "prize" not in run
                else:
                    p=run["prize"]
                    assert run["outcome"]=="won" and p["split"]==branch
                    assert not result["grotto"]["claims"] and not result["grotto"]["sites"][0]["ready"]
                    if branch=="gift":
                        k=p["port"]
                        assert result["voyage"]["ports"][k]["stock"][2]==base["voyage"]["ports"][k]["stock"][2]+p["herbs"]
                    else:
                        assert result["voyage"]["ledger"]["gold"]==base["voyage"]["ledger"]["gold"]+p["gold"]
                reject(call,"Dive",**key(result),order=dict(kind="claim",run=0,split="sell"))
            with engine(exe,folder,env) as call:
                call("Load",slot=1,backup=0)
                assert call()["voyage"]==result["voyage"]
                if branch=="sell":
                    call("Auto",instance=result["voyage"]["id"],value=True)
                    call("Speed",value=8)
                    for event in (9,17,25):
                        s=wait(call,lambda s:s["voyage"]["event"]>=event)
                        assert sum(a["open"] for a in s["grotto"]["sites"])>=min(3,1+event//8)
                    call("Speed",value=0)
                    assert len(s["voyage"]["history"])==24 and s["voyage"]["dives"][0]==run
                    print("PASS 24 events after cave, ending",s["voyage"]["ending"])
                    for site in [1,2]:
                        revisit(call,site)
        with engine(exe,folder,env) as call:
            call("Load",slot=1,backup=0)
            assert all(s["won"] for s in call()["grotto"]["sites"])
            assert call()["grotto"]["claims"]==[]
        print("PASS cave reload, blocked commands, withdrawals, branching rewards, no cloud calls")

if __name__=="__main__":
    main()
