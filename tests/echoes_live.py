"""Resume a completed season and follow the first letter through two outcomes."""
import hashlib,json,os,sys,subprocess,tempfile,zipfile
from pathlib import Path
from forge_live import engine,key,root,reject,wait
from upgrade_desktop import BASELINES
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def visits(s):return s["voyage"]["living"].get("echoes",{}).get("entries",[])
def ui(lang,phase,choice):
    subprocess.run(["node","--v8-pool-size=1","tests/echoes_browser.cjs",lang,phase,str(choice)],cwd=root,check=True,timeout=50)
def play(call,condition,limit):
    while True:
        s=call()
        if condition(s):break
        assert s["tick"]<limit,s["tick"]
        if not s["speed"]:call("Speed",value=8)
        target=s["tick"]+720
        wait(call,lambda a:not a["speed"] or a["tick"]>=target or condition(a))
    call("Speed",value=0)
    assert condition(call())
with tempfile.TemporaryDirectory(prefix="sw-echoes-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    save=Path(tmp)/"check.slot1.json"
    tag,digest=BASELINES[45]
    old=root/f"dist/Soulwild-{tag}.zip"
    prev=Path(tmp)/"previous.exe"
    with zipfile.ZipFile(old) as z:
        blob=z.read(old.stem+"/Engine.exe")
        assert hashlib.sha256(blob).hexdigest()==digest
        prev.write_bytes(blob)
    with engine(prev,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,expeditions=True,
             delegate_letters=True,livelihoods=True,villages=True,society=True)
        play(call,lambda s:s["voyage"]["ending"] is not None,5400)
        before=call()
    assert json.loads(save.read_bytes())["schema"]==45
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert call()["voyage"]==before["voyage"]
        play(call,lambda s:bool(visits(s)),before["tick"]+720)
        s=call()
        assert s["voyage"]["history"]==before["voyage"]["history"]
        x=visits(s)[0]
        event,c,k,who,item,qty,task,count,trust=s["villageInfo"]["echoes"]["rules"][x["topic"]]
        assert event==1 and c==s["voyage"]["history"][0]["choice"] and x["status"]==0
        good=("food","wood","herb","ore")[item]
        print("Old ending",before["tick"],x,good,s["voyage"]["ledger"][good],qty,s["voyage"]["ports"][k]["stock"][item],flush=True)
    original=save.read_bytes()
    assert json.loads(original)["schema"]==47
    for choice,lang in [(1,"zh"),(0,"en")]:
        save.write_bytes(original)
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert visits(call())==[x]
            tick=call()["tick"]
            def mode(n):call("Enterprise",**key(call()),order=dict(kind="govern",tick=tick,mode=n))
            order=dict(kind="revisit",topic=x["topic"],tick=tick,choice=choice,expected=0)
            mode(0)
            reject(call,"Enterprise",**key(call()),order=order)
            ui(lang,"observe",choice)
            mode(2)
            for patch in [dict(topic=x["topic"]+1),dict(tick=tick-1),dict(expected=1),dict(choice=3)]:
                reject(call,"Enterprise",**key(call()),order={**order,**patch})
            ui(lang,"respond",choice)
            reject(call,"Enterprise",**key(call()),order=order)
            y=visits(call())[0]
            assert y["status"]==2-choice
            if choice==0:
                v=call()["voyage"]
                assert v["ledger"][good]==s["voyage"]["ledger"][good]-qty
                assert v["ports"][k]["stock"][item]==s["voyage"]["ports"][k]["stock"][item]+qty
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert visits(call())[0]==y
            if choice:
                play(call,lambda a:visits(a)[0]["status"]!=1,tick+2400)
                y=visits(call())[0]
                assert y["status"]==3 and len(y["actions"])==count and 0<=y["trust"]<=trust,y
            ui(lang,"receipt",choice)
            assert not call()["cloud"]["stats"]["calls"]
            print(lang,y,flush=True)
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert visits(call())[0]==y
            play(call,lambda a:len(visits(a))==2,call()["tick"]+720)
            assert visits(call())[1]["topic"]==2+before["voyage"]["history"][1]["choice"]
    print("PASS real upgrade, journal, two settlement paths, reload and next dawn")
