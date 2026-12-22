"""Exercise an actual 0.15.0 working and unfinished shop with no game data outside the fixture."""
from pathlib import Path
import hashlib,json,os,sys,tempfile,zipfile
from forge_live import root,engine,key,reject,wait
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
old=root/"dist/Soulwild-0.15.0-playtest.zip"
def shops(s):return s["voyage"]["living"]["villages"]["society"]["guild"]
with tempfile.TemporaryDirectory(prefix="sw-legacy-shop-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    previous=Path(tmp)/"previous.exe"
    with zipfile.ZipFile(old) as z:
        blob=z.read(old.stem+"/Engine.exe")
        assert hashlib.sha256(blob).hexdigest()=="90dbcfdbc51bf3a829e43ed6e70c77d1604f844bb6f5bb3b96f4fd9bf5117c94"
        previous.write_bytes(blob)
    save=Path(tmp)/"check.slot1.json"
    with engine(previous,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=False,expeditions=True,
             delegate_letters=True,livelihoods=True,villages=True,society=True)
        call("Enterprise",**key(call()),order=dict(kind="raid_plan",tick=0,active=False))
        call("Enterprise",**key(call()),order=dict(kind="guild",port=0,craft=20,revision=0,open=True,tick=0))
        call("Auto",instance=call()["voyage"]["id"],value=True)
        call("Speed",value=8)
        wait(call,lambda s:s["tick"]>=1200)
        wait(call,lambda s:s["tick"]>=2000)
        call("Speed",value=0)
        before=call()
        assert shops(before)[0]["wages"]>0
        k=max(range(5),key=lambda i: min(before["voyage"]["ports"][i]["stock"][1]//2,before["voyage"]["ports"][i]["stock"][3]))
        call("Enterprise",**key(before),order=dict(kind="guild",port=k,craft=0,revision=0,open=True,tick=before["tick"]))
        before=call()
        assert shops(before)[1]["status"]==0
    assert json.loads(save.read_bytes())["schema"]==28
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert before["voyage"]==call()["voyage"]
        call("Speed",value=8)
        wait(call,lambda s:s["tick"]>=before["tick"]+800)
        call("Speed",value=0)
        after=call()
        assert shops(after)[1]["status"]!=0
        assert shops(after)[0]["wages"]>=shops(before)[0]["wages"]
    assert json.loads(save.read_bytes())["schema"]==34
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert after["voyage"]==call()["voyage"]
        print("PASS 0.15.0 existing wages, construction, completion and restart")
