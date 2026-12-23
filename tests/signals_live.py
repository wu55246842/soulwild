"""Transfer a real pre-signal save, preplan a response and fork one live boss warning."""
import hashlib,json,os,sys,subprocess,tempfile,zipfile
from pathlib import Path
from forge_live import engine,key,root,reject,wait
from upgrade_desktop import BASELINES
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def raids(s):return s["voyage"]["living"]["villages"]["society"]["era"]["quest"]
def ui(lang,phase,choice):
    subprocess.run(["node","--v8-pool-size=1","tests/signals_browser.cjs",lang,phase,str(choice)],cwd=root,check=True,timeout=50)
def play(call,condition,limit):
    while True:
        s=call()
        if condition(s):break
        assert s["tick"]<limit,s["tick"]
        if not s["speed"]:call("Speed",value=3)
        target=s["tick"]+720
        wait(call,lambda a:not a["speed"] or a["tick"]>=target or condition(a))
    call("Speed",value=0)
    assert condition(call())
with tempfile.TemporaryDirectory(prefix="sw-signals-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    save=Path(tmp)/"check.slot1.json"
    tag,digest=BASELINES[44]
    old=root/f"dist/Soulwild-{tag}.zip"
    prev=Path(tmp)/"previous.exe"
    with zipfile.ZipFile(old) as z:
        blob=z.read(old.stem+"/Engine.exe")
        assert hashlib.sha256(blob).hexdigest()==digest
        prev.write_bytes(blob)
    with engine(prev,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,expeditions=True,
             delegate_letters=True,livelihoods=True,villages=True,society=True)
        play(call,lambda s:s["tick"]>=720,1200)
        before=call()
    assert json.loads(save.read_bytes())["schema"]==44
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert call()["voyage"]==before["voyage"]
        ui("zh","policy",2)
        play(call,lambda s:bool(raids(s).get("signals",{}).get("active")),20*360)
        s=call()
        o=raids(s)["signals"]["active"]
        assert o["choice"]==2 and o["id"]==1
    original=save.read_bytes()
    assert json.loads(original)["schema"]==51
    results=[]
    for choice,lang in [(1,"zh"),(2,"en")]:
        save.write_bytes(original)
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert raids(call())["signals"]["active"]==o
            def issue(kind,**args):
                return dict(kind=kind,tick=call()["tick"],**args)
            def mode(n):call("Enterprise",**key(call()),order=issue("govern",mode=n))
            mode(0)
            reject(call,"Enterprise",**key(call()),order=issue("counter",serial=1,choice=1,expected=2))
            ui(lang,"observe",choice)
            mode(1)
            if choice==2:call("Enterprise",**key(call()),order=issue("counter",serial=1,choice=0,expected=2))
            ui(lang,"respond",choice)
            assert raids(call())["signals"]["active"]["choice"]==choice
            reject(call,"Enterprise",**key(call()),order=issue("counter",serial=1,choice=choice,expected=0 if choice==2 else 2))
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert raids(call())["signals"]["active"]["choice"]==choice
            play(call,lambda s:not raids(s)["signals"]["active"],s["tick"]+1080)
            x=raids(call())["signals"]["recent"][-1]
            assert x["id"]==1 and x["topic"]==o["topic"] and x["choice"]==choice
            assert raids(call())["signals"]["policy"]==2
            ui(lang,"receipt",choice)
            results.append(x)
            assert not call()["cloud"]["stats"]["calls"]
    print(results)
    assert results[0]["damage"]>results[1]["damage"] and results[0]["harm"]>results[1]["harm"]
    print("PASS signal policy, live override, actual costs and recovery")
