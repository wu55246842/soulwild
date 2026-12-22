"""Follow school decisions from a real format 42 family into adulthood."""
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
    subprocess.run(["node","--v8-pool-size=1","tests/pupils_browser.cjs",lang,phase,str(choice)],cwd=root,check=True,timeout=50)
with tempfile.TemporaryDirectory(prefix="sw-pupils-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    save=Path(tmp)/"check.slot1.json"
    tag,digest=BASELINES[42]
    old=root/f"dist/Soulwild-{tag}.zip"
    prev=Path(tmp)/"previous.exe"
    with zipfile.ZipFile(old) as z:
        blob=z.read(old.stem+"/Engine.exe")
        assert hashlib.sha256(blob).hexdigest()==digest
        prev.write_bytes(blob)
    with engine(prev,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=False,expeditions=True,
             delegate_letters=True,livelihoods=True,villages=True,society=True)
        call("Speed",value=0)
        initial=call()
        call("Enterprise",**key(initial),order=dict(kind="expand",active=True,tick=initial["tick"]))
        call("Auto",instance=initial["voyage"]["id"],value=True)
        advance(call,21)
        legacy=call()
    assert json.loads(save.read_bytes())["schema"]==42
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert call()["voyage"]==legacy["voyage"]
        for d in range(22,41):
            advance(call,d)
            offer=people(call()).get("schoolhouse",{}).get("open")
            if offer:break
        assert offer and offer["serial"]==1
        k=offer["home"]
        i=offer["person"]
        topic=offer["topic"]
        other=call()["villageInfo"]["courses"]["rules"][topic][2]
        print("offer",offer,flush=True)
    original=save.read_bytes()
    assert json.loads(original)["schema"]==50
    for m,lang in enumerate(("zh","en")):
        save.write_bytes(original)
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            s=call()
            assert people(s)["schoolhouse"]["open"]==offer
            order=dict(kind="scholarship",tick=s["tick"],serial=1,choice=m)
            for mode in (0,1,2):
                call("Enterprise",**key(call()),order=dict(kind="govern",mode=mode,tick=s["tick"]))
                if mode!=2:
                    reject(call,"Enterprise",**key(call()),order=order)
                    if mode==0:ui(lang,"observe",m)
            ui(lang,"reply",m)
            reject(call,"Enterprise",**key(call()),order=order)
            reject(call,"Enterprise",**key(call()),order=dict(kind="school",student=i,trade=0,tick=s["tick"]))
            saved=call()
            p,v=s["voyage"],saved["voyage"]
            assert p["ledger"]["gold"]==v["ledger"]["gold"]+2+m
            assert p["ports"][k]["cash"]+2+m==v["ports"][k]["cash"]
            assert people(saved)["citizens"][i]["book"]["study"]["choice"]==m
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==saved["voyage"]
            advance(call,d+18-offer["age"])
            adult=call()
            r=adult["voyage"]["living"]["villages"]["residents"][i]
            book=people(adult)["citizens"][i]["book"]
            assert r.get("child") is None and r["age"]==18
            assert r["job"]==(other if m else topic)//6 and book["honors"]==min(8,18-offer["age"])
            ui(lang,"review",m)
            assert call()["voyage"]==adult["voyage"]
            assert not call()["cloud"]["stats"]["calls"]
            print("PASS",lang,r["job"],book,flush=True)
