"""Negotiate both paths from a real format 41 save using the bilingual council."""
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
    subprocess.run(["node","--v8-pool-size=1","tests/envoys_browser.cjs",lang,phase,str(choice)],cwd=root,check=True,timeout=50)
with tempfile.TemporaryDirectory(prefix="sw-envoys-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    save=Path(tmp)/"check.slot1.json"
    tag,digest=BASELINES[41]
    old=root/f"dist/Soulwild-{tag}.zip"
    prev=Path(tmp)/"previous.exe"
    with zipfile.ZipFile(old) as z:
        blob=z.read(old.stem+"/Engine.exe")
        assert hashlib.sha256(blob).hexdigest()==digest
        prev.write_bytes(blob)
    with engine(prev,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,expeditions=True,
             delegate_letters=True,livelihoods=True,villages=True,society=True)
        advance(call,2)
        legacy=call()
    assert json.loads(save.read_bytes())["schema"]==41
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert call()["voyage"]==legacy["voyage"]
        advance(call,3)
        sample=call()
        o=people(sample)["missions"]["active"][2]
        info=sample["villageInfo"]["envoys"]
        h=info["sources"][2]
        assert h is not None and o["day"]==3 and o["id"]==1
        _,_,n,qty,fee,*_=info["terms"][o["topic"]]
        k=o["zone"]
    original=save.read_bytes()
    assert json.loads(original)["schema"]==47
    for m,lang in enumerate(("zh","en")):
        save.write_bytes(original)
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            s=call()
            assert people(s)["missions"]["active"][2]==o
            order=dict(kind="negotiate",tick=s["tick"],serial=1,source=5 if m else h)
            for mode in (0,1,2):
                call("Enterprise",**key(call()),order=dict(kind="govern",mode=mode,tick=s["tick"]))
                if mode!=2:
                    reject(call,"Enterprise",**key(call()),order=order)
                    if mode==0:ui(lang,"observe",m)
            ui(lang,"reply",m)
            reject(call,"Enterprise",**key(call()),order=order)
            saved=call()
            p,v=s["voyage"],saved["voyage"]
            assert p["ledger"]["gold"]==v["ledger"]["gold"]+m*fee
            assert p["ports"][k]["cash"]+m*fee==v["ports"][k]["cash"]
            assert p["ports"][k]["stock"][n]+(1-m)*qty==v["ports"][k]["stock"][n]
            assert p["ports"][h]["stock"][n]-(1-m)*qty==v["ports"][h]["stock"][n]
            receipt=people(saved)["missions"]["recent"][0]
            assert receipt["offer"]==o and receipt["source"]==(None if m else h)
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==saved["voyage"]
            ui(lang,"review",m)
            advance(call,6)
            assert people(call())["missions"]["lapsed"]>=1
            assert not call()["cloud"]["stats"]["calls"]
            print("PASS",lang,receipt)
