"""Real previous engine, actual episode unlocks and UI steering across two restarts."""
import json,hashlib,os,subprocess,sys,tempfile,zipfile
from pathlib import Path
from forge_live import engine,root,key,reject,wait
from upgrade_desktop import BASELINES
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def ui(lang,phase):
    subprocess.run(["node","--v8-pool-size=1","tests/pilot_browser.cjs",lang,phase],cwd=root,timeout=80,check=True)
def play(call,event):
    while True:
        state=call()
        if state["voyage"]["event"]>=event:break
        if not state["speed"]:call("Speed",value=8)
        assert state["tick"]<5400
        wait(call,lambda s:s["voyage"]["event"]>=event or s["tick"]>=state["tick"]+720 or not s["speed"])
    call("Speed",value=0)
with tempfile.TemporaryDirectory(prefix="sw-pilot-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    save=Path(tmp)/"check.slot1.json"
    tag,digest=BASELINES[48]
    old=root/f"dist/Soulwild-{tag}.zip"
    prev=Path(tmp)/"previous.exe"
    with zipfile.ZipFile(old) as z:
        body=z.read(old.stem+"/Engine.exe")
        assert hashlib.sha256(body).hexdigest()==digest
        prev.write_bytes(body)
    with engine(prev,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,expeditions=True,
              delegate_letters=True,livelihoods=True,villages=True,society=True)
        play(call,2)
        before=call()
    assert json.loads(save.read_bytes())["schema"]==48
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert before["voyage"]==call()["voyage"]
        tick=before["tick"]
        def mode(n):call("Enterprise",**key(call()),order=dict(kind="govern",tick=tick,mode=n))
        def deny(i,a,r):reject(call,"Enterprise",**key(call()),order=dict(kind="pilot",tick=tick,chart=i,action=a,revision=r))
        mode(1)
        deny(0,1,0)
        ui("en","locked")
        mode(2)
        deny(17,1,0)
        deny(0,0,0)
        deny(0,6,0)
        ui("zh","sail")
        deny(0,0,0)
        progress=call()
        assert progress["tick"]==tick and progress["villageInfo"]["pilotage"]["charts"][0]["boat"]["rescued"]
    assert json.loads(save.read_bytes())["schema"]==50
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert call()["voyage"]==progress["voyage"]
        ui("en","finish")
        end=call()
        assert end["tick"]==tick
        assert end["voyage"]["ledger"]["food"]==before["voyage"]["ledger"]["food"]+3
        assert end["voyage"]["living"]["pilotage"]["medals"][0]==3
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert call()["voyage"]==end["voyage"]
        play(call,25)
        assert len(call()["villageInfo"]["pilotage"]["charts"])==18
        ui("zh","all")
        ui("en","all")
        assert not call()["cloud"]["stats"]["calls"]
        print("PASS 48 to current, 18 charts, paused world, replay and actual rewards")
