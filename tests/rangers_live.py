"""Test both patrol methods from a real format 43 save using the bilingual council."""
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
    subprocess.run(["node","--v8-pool-size=1","tests/rangers_browser.cjs",lang,phase,str(choice)],cwd=root,check=True,timeout=50)
with tempfile.TemporaryDirectory(prefix="sw-rangers-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    save=Path(tmp)/"check.slot1.json"
    tag,digest=BASELINES[43]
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
    assert json.loads(save.read_bytes())["schema"]==43
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert call()["voyage"]==legacy["voyage"]
        advance(call,3)
        sample=call()
        o=people(sample)["rangers"]["open"]
        assert o["day"]==3 and o["id"]==1
        _,kind,_,n,qty,gain,fee,resource,days,mode=sample["villageInfo"]["rangers"][o["topic"]]
        k=o["home"]
    original=save.read_bytes()
    assert json.loads(original)["schema"]==50
    for m,lang in enumerate(("zh","en")):
        save.write_bytes(original)
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            s=call()
            assert people(s)["rangers"]["open"]==o
            order=dict(kind="tend",tick=s["tick"],serial=1,choice=m)
            for auth in (0,1,2):
                call("Enterprise",**key(call()),order=dict(kind="govern",mode=auth,tick=s["tick"]))
                if auth!=2:
                    reject(call,"Enterprise",**key(call()),order=order)
                    if auth==0:ui(lang,"observe",m)
            ui(lang,"reply",m)
            reject(call,"Enterprise",**key(call()),order=order)
            saved=call()
            p,v=s["voyage"],saved["voyage"]
            assert p["ledger"]["gold"]==v["ledger"]["gold"]+m*fee
            assert p["ports"][k]["cash"]+m*fee==v["ports"][k]["cash"]
            assert p["ports"][k]["stock"][n]-(1-m)*qty==v["ports"][k]["stock"][n]
            receipt=people(saved)["rangers"]["recent"][0]
            assert receipt["report"]==o and receipt["choice"]==m
            before=p["living"]["habitats"]
            after=v["living"]["habitats"]
            if m:assert after[k]["care"][resource]==[mode,(3+days)*360]
            elif kind<5:assert after[k]["stock"][kind]==min(100,before[k]["stock"][kind]+gain)
            else:
                name="deer" if kind==5 else "otters"
                assert after[k][name]==before[k][name]-gain
                assert after[o["dest"]][name]==before[o["dest"]][name]+gain
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==saved["voyage"]
            ui(lang,"review",m)
            advance(call,7)
            assert not people(call())["rangers"]["open"]
            assert not call()["voyage"]["living"]["habitats"][k].get("care")
            assert not call()["cloud"]["stats"]["calls"]
            print("PASS",lang,receipt)
