"""Win on 0.20.0, migrate the unmodified campaign, then craft, stow and auto-use on the candidate."""
import hashlib,json,os,sys,tempfile,subprocess,zipfile
from pathlib import Path
from forge_live import root,engine,key,wait,reject
from upgrade_desktop import BASELINES
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def quest(s):return s["voyage"]["living"]["villages"]["society"]["era"]["quest"]

with tempfile.TemporaryDirectory(prefix="sw-supply-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    version,digest=BASELINES[34]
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
    assert json.loads(raw)["schema"]==34
    for lang in ("zh","en"):
        save.write_bytes(raw)
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            first=call()
            assert before["voyage"]==first["voyage"]
            initial=first["villageInfo"]["armory"]["stock"]
            assert initial==[a+3*b for a,b in zip(quest(first)["cleared"],quest(first)["bosses"])]
            def browser(stage):subprocess.run(["node","tests/satchel_browser.cjs",lang,stage],cwd=root,check=True,timeout=54)
            browser("pack")
            now=call()
            b=quest(now)["satchel"]
            assert b["revision"]==3 and b["armed"]==0 and b["made"]==[1]+[0]*29
            assert now["villageInfo"]["armory"]["stock"]==[initial[0]-1]+initial[1:]
            assert now["voyage"]["ledger"]==first["voyage"]["ledger"]
            def bad(**order):
                s=call()
                reject(call,"Enterprise",**key(s),order=dict(tick=s["tick"],**order))
            for item,rev,craft in [(0,0,True),(1,3,True),(0,2,False),(30,3,True),(1,3,False)]:
                bad(kind="pack",item=item,revision=rev,craft=craft)
            bad(kind="equip",hero=0,item=0,revision=0,craft=True)
            assert call()["voyage"]==now["voyage"]
        assert json.loads(save.read_bytes())["schema"]==36
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert now["voyage"]==call()["voyage"]
            call("Speed",value=8)
            wait(call,lambda s:quest(s)["satchel"]["log"])
            call("Speed",value=0)
            last=call()
            bag=quest(last)["satchel"]
            assert bag["used"]==[1]+[0]*29 and bag["armed"] is None
            dose,=bag["log"]
            assert dose["round"]==1 and dose["item"]==0 and dose["result"]==[10,0,0,0]
            bad(kind="pack",item=0,revision=3,craft=False)
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert last["voyage"]==call()["voyage"]
            browser("log")
            call("Speed",value=8)
            wait(call,lambda s:s["tick"]>=last["tick"]+180)
            call("Speed",value=0)
            final=call()
            assert quest(final)["satchel"]==bag and not final["cloud"]["stats"]["calls"]
        print("PASS",lang,"real first victory, crafting, shared cost, reboot before and after consumption",dose,flush=True)
