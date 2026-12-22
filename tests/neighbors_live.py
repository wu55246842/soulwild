"""New world or migration of the offline census fixture. No personal saves."""
import os,sys,subprocess,tempfile,shutil,json
from pathlib import Path
from forge_live import root,engine,key,reject,wait
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def people(s):
    return s["voyage"]["living"]["villages"]["society"]
def run(call,n):
    start=call()["tick"]
    call("Speed",value=8)
    for day in range(n):
        wait(call,lambda s:s["tick"]>=start+360*(day+1))
    call("Speed",value=0)
    return call()
with tempfile.TemporaryDirectory(prefix="sw-neighbors-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    save=Path(tmp)/"check.slot1.json"
    legacy="--archive" in sys.argv
    if legacy:
        shutil.copyfile(root/("target/memorial-v25.json" if "--v25" in sys.argv else "target/memorial-sample.json"),save)
        fixture=json.loads(save.read_bytes())
        if fixture["schema"]<=26:
            old_chart=fixture["voyage"]["frontier"]
            for column in ("visits","ready","known","rare","made","gathered"):
                assert len(old_chart[column])==3
                old_chart[column].extend([0]*4)
            old_chart["projects"]=[0]*4
    with engine(exe,tmp,env) as call:
        if legacy:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==fixture["voyage"]
        else:
            call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,
                 expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
        first=run(call,7)
        current=people(first)
        assert len(current["circle"])<=60
        subprocess.run(["node","tests/neighbors_browser.cjs"],cwd=root,timeout=90,check=True)
        now=call()
        after=people(now)
        selected=[m for m in after["circle"] if m["appeal"]]
        assert len(selected)==2
        assert first["voyage"]["ledger"]==now["voyage"]["ledger"]
        for m in selected:
            assert m["appeal"]==[2,after["era"]["day"]+3]
            reject(call,"Enterprise",**key(now),order=dict(kind="suggest",number=m["id"],task=1,tick=now["tick"]))
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert call()["voyage"]==now["voyage"]
        later=run(call,3)
        assert not any(m["appeal"] for m in people(later)["circle"])
        assert not later["cloud"]["stats"]["calls"]
        print("PASS",len(current["circle"]),"neighbors, duplicate rejected, restart, expiry, offline")
