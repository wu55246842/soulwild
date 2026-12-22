"""Ask one volunteer for both counterfactual paths after a real format 40 upgrade."""
import hashlib,json,os,sys,subprocess,tempfile,zipfile
from pathlib import Path
from forge_live import engine,key,root,reject,wait
from upgrade_desktop import BASELINES
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def people(s):return s["voyage"]["living"]["villages"]["society"]
def advance(call,d):
    call("Speed",value=8)
    while True:
        s=call()
        current=people(s)["era"]["day"]
        if current>=d:break
        if not s["speed"]:
            assert s["voyage"]["event"]==25
            call("Speed",value=8)
        wait(call,lambda s:people(s)["era"]["day"]>current or s["speed"]==0)
    call("Speed",value=0)
    assert people(call())["era"]["day"]==d
def ui(lang,phase,choice):
    subprocess.run(["node","--v8-pool-size=1","tests/questions_browser.cjs",lang,phase,str(choice)],cwd=root,check=True,timeout=50)
with tempfile.TemporaryDirectory(prefix="sw-questions-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    save=Path(tmp)/"check.slot1.json"
    tag,digest=BASELINES[40]
    old=root/f"dist/Soulwild-{tag}.zip"
    prev=Path(tmp)/"previous.exe"
    with zipfile.ZipFile(old) as z:
        blob=z.read(old.stem+"/Engine.exe")
        assert hashlib.sha256(blob).hexdigest()==digest
        prev.write_bytes(blob)
    with engine(prev,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,expeditions=True,
             delegate_letters=True,livelihoods=True,villages=True,society=True)
        advance(call,4)
        legacy=call()
    assert json.loads(save.read_bytes())["schema"]==40
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert call()["voyage"]==legacy["voyage"]
        advance(call,6)
        q=people(call())["questions"]["open"]
        assert q["day"]==6 and q["serial"]==1
    original=save.read_bytes()
    assert json.loads(original)["schema"]==47
    for m,lang in enumerate(("zh","en")):
        save.write_bytes(original)
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            s=call()
            assert people(s)["questions"]["open"]==q
            order=dict(kind="counsel",tick=s["tick"],serial=1,choice=m)
            for mode in (0,1):
                call("Enterprise",**key(call()),order=dict(kind="govern",mode=mode,tick=s["tick"]))
                if mode==0:
                    reject(call,"Enterprise",**key(call()),order=order)
                    ui(lang,"observe",m)
            ui(lang,"reply",m)
            reject(call,"Enterprise",**key(call()),order=order)
            saved=call()
            assert saved["voyage"]["ledger"]==s["voyage"]["ledger"]
            assert people(saved)["questions"]["open"]["answer"]==[m,6]
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==saved["voyage"]
            advance(call,9)
            after=call()
            volunteer=next(x for x in people(after)["circle"] if x["id"]==q["person"])
            result=people(after)["questions"]["log"][0]
            assert result["follow"]==[[x["job"],x["done"],x["why"]] for x in volunteer["diary"][-3:]]
            assert "counsel" in volunteer["diary"][-3]
            assert not after["cloud"]["stats"]["calls"]
            ui(lang,"review",m)
            assert call()["voyage"]==after["voyage"]
            print("PASS",lang,q["topic"],q["person"],result["follow"])
