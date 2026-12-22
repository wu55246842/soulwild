"""Travel through the normal command endpoint. Never read a player's saves."""
from forge_live import root,engine,reject,key,wait
from pathlib import Path
import os,subprocess,sys,tempfile,json

if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"

def mail(s):return s["voyage"]["living"]["villages"]["society"]["mail"]
def browser(lang,stage):
    subprocess.run(["node","tests/dispatch_browser.cjs",lang,stage],cwd=root,check=True,timeout=55)

with tempfile.TemporaryDirectory(prefix="sw-letters-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    save=Path(tmp)/"check.slot1.json"
    with engine(exe,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,
            expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
        call("Speed",value=8)
        wait(call,lambda s:s["tick"]>=720)
        call("Speed",value=0)
        initial=call()
        letter=mail(initial)["pending"]
        assert not letter["reply"] and initial["villageInfo"]["dispatch"]["open"]
    baseline=json.loads(save.read_bytes())
    assert baseline["schema"]==34
    baseline["voyage"]["ledger"].update(wood=8,food=8,ore=8,herb=8,gold=21)
    for lang,choice in (("zh",0),("en",1)):
        save.write_bytes(json.dumps(baseline).encode())
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            first=call()
            offer=first["villageInfo"]["dispatch"]
            order=dict(kind="reply",tick=first["tick"],serial=letter["serial"],choice=choice)
            reject(call,"Enterprise",**key(first),order={**order,"tick":first["tick"]-1})
            browser(lang,"answer")
            now=call()
            record=mail(now)["pending"]
            assert record["reply"][0]==choice
            expected=first["voyage"]["ledger"].copy()
            expected[("food","wood","herb","ore")[offer["good"]] if choice else "gold"]-=offer["qty"] if choice else offer["gold"]
            assert now["voyage"]["ledger"]==expected
            reject(call,"Enterprise",**key(now),order=order)
            assert call()["voyage"]==now["voyage"]
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==now["voyage"]
            call("Speed",value=8)
            wait(call,lambda s:mail(s)["recent"])
            call("Speed",value=0)
            result=call()
            assert mail(result)["pending"] is None
            receipt=mail(result)["recent"][0]
            assert receipt["letter"]==record and receipt["day"]==record["reply"][1]+2
            assert receipt["effect"][0]==(4 if receipt["fallback"] else offer["effects"][choice][0])
            assert not result["cloud"]["stats"]["calls"]
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==result["voyage"]
            browser(lang,"receipt")
            assert call()["voyage"]==result["voyage"]
        print("PASS",lang,"delayed letter",letter["n"],"choice",choice,"effect",receipt["effect"],"fallback",receipt["fallback"])
