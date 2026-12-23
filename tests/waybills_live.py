"""Both prices on the same real offer after a 0.25.0 upgrade. No edits."""
import hashlib,json,os,sys,subprocess,tempfile,zipfile
from pathlib import Path
from forge_live import engine,key,root,reject,wait
from upgrade_desktop import BASELINES
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def society(s):return s["voyage"]["living"]["villages"]["society"]
def board(s):return society(s)["bills"]
def order(s,choice):
    b=board(s)
    return dict(**key(s),order=dict(kind="waybill",tick=s["tick"],item=i,choice=choice,revision=b["revision"]))
def advance(call,done):
    call("Speed",value=8)
    wait(call,done)
    call("Speed",value=0)
def ui(lang,phase):
    subprocess.run(["node","tests/waybills_browser.cjs",lang,phase,str(i)],cwd=root,timeout=50,check=True)
with tempfile.TemporaryDirectory(prefix="sw-freight-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    save=Path(tmp)/"check.slot1.json"
    version,digest=BASELINES[39]
    old=root/f"dist/Soulwild-{version}.zip"
    prev=Path(tmp)/"previous.exe"
    with zipfile.ZipFile(old) as z:
        blob=z.read(old.stem+"/Engine.exe")
        assert hashlib.sha256(blob).hexdigest()==digest
        prev.write_bytes(blob)
    with engine(prev,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,expeditions=True,
             delegate_letters=True,livelihoods=True,villages=True,society=True)
        call("Speed",value=0)
    original=save.read_bytes()
    assert json.loads(original)["schema"]==39
    for m,lang in enumerate(("zh","en")):
        save.write_bytes(original)
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert "bills" not in society(call())
            advance(call,lambda s:s["tick"]>=365)
            before=call()
            offer=board(before)["active"][0]
            i=offer["item"]
            _,kind,qty,fee,output,units,bonus=before["villageInfo"]["bills"][i]
            assert offer["posted"]==1
            for mode in (0,1,2):
                s=call()
                call("Enterprise",**key(s),order=dict(kind="govern",mode=mode,tick=s["tick"]))
                if mode!=2:reject(call,"Enterprise",**order(call(),m))
            stale=order(call(),m)
            ui(lang,"book")
            reject(call,"Enterprise",**stale)
            reject(call,"Enterprise",**order(call(),m))
            s=call()
            b=board(s)
            expected=before["voyage"]["ledger"].copy()
            expected["gold" if m else ["food","wood","herb","ore"][kind]]-=fee if m else qty
            assert s["voyage"]["ledger"]==expected and b["booked"][i][m]==2 and b["refunded"][i][m]==1
            assert b["active"][0]["sailed"] is None and society(s)["escrow"]==society(before)["escrow"]
        assert json.loads(save.read_bytes())["schema"]==52
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert board(call())==b
            advance(call,lambda s:board(s)["active"][0]["sailed"] is not None or s["tick"]>1800)
            ship=board(call())
            assert ship["active"][0]["sailed"] and any(f["from"]==0 for f in society(call())["fleet"])
            reject(call,"Enterprise",**order(call(),2))
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert board(call())==ship
            advance(call,lambda s:board(s)["landed"][i][m]==1)
            final=call()
            receipt=board(final)["recent"][0]
            assert receipt["bill"]["item"]==i and receipt["bill"]["payment"]==m
            assert receipt["gain"]+receipt["treated"]+receipt["fittings"]==units
            assert receipt["trust"]==bonus and not final["cloud"]["stats"]["calls"]
            reject(call,"Enterprise",**order(final,2))
            ui(lang,"receipt")
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert board(call())==board(final)
            print("PASS",lang,"refund, rebook, sailing, delivery and restarts",receipt,flush=True)
