"""Win on 0.16.1, migrate the unmodified campaign, then craft and transfer on the candidate."""
import hashlib,json,os,sys,tempfile,subprocess,zipfile
from pathlib import Path
from forge_live import root,engine,key,wait,reject
from upgrade_desktop import PATCH_30
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def quest(s):return s["voyage"]["living"]["villages"]["society"]["era"]["quest"]

with tempfile.TemporaryDirectory(prefix="sw-trophy-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    version,digest=PATCH_30
    old=root/f"dist/Soulwild-{version}.zip"
    previous=Path(tmp)/"previous.exe"
    save=Path(tmp)/"check.slot1.json"
    with zipfile.ZipFile(old) as z:
        blob=z.read(old.stem+"/Engine.exe")
        assert hashlib.sha256(blob).hexdigest()==digest
        previous.write_bytes(blob)
    with engine(previous,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,expeditions=True,
             delegate_letters=True,livelihoods=True,villages=True,society=True)
        for _ in range(15):
            call("Speed",value=8)
            s=wait(call,lambda s:quest(s)["cleared"][0]>0 or not s["speed"] or s["tick"]>21000)
            if quest(s)["cleared"][0]>0 or s["tick"]>21000:break
        call("Speed",value=0)
        before=call()
        assert quest(before)["cleared"][0]>0 and not quest(before)["party"]
    raw=save.read_bytes()
    assert json.loads(raw)["schema"]==30
    for lang in ("zh","en"):
        save.write_bytes(raw)
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            first=call()
            assert before["voyage"]==first["voyage"]
            initial=first["villageInfo"]["armory"]["stock"]
            assert initial==[a+3*b for a,b in zip(quest(first)["cleared"],quest(first)["bosses"])]
            subprocess.run(["node","tests/armory_browser.cjs",lang],cwd=root,check=True,timeout=50)
            now=call()
            assert quest(now)["armory"]==dict(revision=3,owned=1,equipped=[None,0]+[None]*7)
            assert now["villageInfo"]["armory"]["stock"]==[initial[0]-1]+initial[1:]
            assert now["voyage"]["ledger"]==first["voyage"]["ledger"]
            for hero,item,rev,craft in [(1,0,3,True),(0,0,3,False),(1,0,2,False),(9,1,3,True),(1,25,3,True)]:
                reject(call,"Enterprise",**key(now),order=dict(kind="equip",tick=now["tick"],hero=hero,item=item,revision=rev,craft=craft))
            assert call()["voyage"]==now["voyage"]
        assert json.loads(save.read_bytes())["schema"]==42
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert now["voyage"]==call()["voyage"] and not call()["cloud"]["stats"]["calls"]
        print("PASS 0.16.1 victory",first["tick"],lang,"migration, unchanged wallet, ownership and reboot")
