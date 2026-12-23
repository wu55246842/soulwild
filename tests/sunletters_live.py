"""Reply using the previous build's save. The release run records a package-bound receipt, --debug does not."""
import json,hashlib,os,subprocess,sys,tempfile,zipfile
from pathlib import Path
from forge_live import engine,root,key,reject,wait
from upgrade_desktop import BASELINES
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def ui(lang,phase):
    subprocess.run(["node","--v8-pool-size=1","tests/sunletters_browser.cjs",lang,phase],cwd=root,timeout=80,check=True)
def play(call,event):
    while True:
        state=call()
        if state["voyage"]["event"]>=event:break
        if not state["speed"]:call("Speed",value=8)
        assert state["tick"]<5400
        wait(call,lambda s:s["voyage"]["event"]>=event or s["tick"]>=state["tick"]+720 or not s["speed"])
    call("Speed",value=0)
with tempfile.TemporaryDirectory(prefix="sw-sun-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    save=Path(tmp)/"check.slot1.json"
    tag,digest=BASELINES[50]
    old=root/f"dist/Soulwild-{tag}.zip"
    prev=Path(tmp)/"previous.exe"
    with zipfile.ZipFile(old) as z:
        body=z.read(old.stem+"/Engine.exe")
        assert hashlib.sha256(body).hexdigest()==digest
        prev.write_bytes(body)
    with engine(prev,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,expeditions=True,
              survey_priority=1,delegate_letters=True,livelihoods=True,villages=True,society=True)
        play(call,3)
        before=call()
    assert json.loads(save.read_bytes())["schema"]==50
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert before["voyage"]==call()["voyage"]
        tick=before["tick"]
        def mode(n):call("Enterprise",**key(call()),order=dict(kind="govern",tick=tick,mode=n))
        def deny(rev,side,shift=0):
            reject(call,"Enterprise",**key(call()),order=dict(kind="sunletter",tick=call()["tick"]+shift,revision=rev,choice=side))
        assert "sunletters" not in call()["voyage"]["living"]
        mode(0)
        deny(0,1)
        mode(1)
        deny(0,1)
        mode(2)
        deny(0,1,1)
        deny(1,0)
        deny(0,3)
        previous=key(call())
        reject(call,"Enterprise",instance=previous["instance"],generation=previous["generation"]+1,
               order=dict(kind="sunletter",tick=tick,revision=0,choice=0))
        ui("zh","2")
        deny(0,2)
        deny(1,1)
        signed=call()["voyage"]
    assert json.loads(save.read_bytes())["schema"]==52
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert signed==call()["voyage"]
        play(call,25)
        start=call()
        assert start["villageInfo"]["sunletters"]["revision"]==1
    checkpoint=save.read_bytes()
    seals=[]
    results=[]
    for lang,route in [("en","0000"),("zh","1111"),("zh","0101")]:
        save.write_bytes(checkpoint)
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==start["voyage"]
            ui(lang,route)
            result=call()
            book=result["villageInfo"]["sunletters"]
            seal=book["stamp"]
            assert book["revision"]==5 and book["next"] is None and book["collection"]==1<<seal
            deny(4,0)
            deny(5,0)
            seals.append(seal)
            entries=result["voyage"]["living"]["sunletters"]["entries"]
            assert [r["choice"] for r in entries]==[2,*map(int,route)]
            results.append(dict(lang=lang,choices="2"+route,results=[r["result"] for r in entries],
                                votes=[r["votes"] for r in entries],seal=seal))
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==result["voyage"]
            call("Inherit",instance=result["voyage"]["id"])
            call("Speed",value=0)
            a=call()["voyage"]["living"]["sunletters"]
            assert a==dict(entries=[],inherited=1<<seal)
            deny(0,1)
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0,pause=True)
            assert call()["voyage"]["living"]["sunletters"]==a
        results[-1]["inherited"]=a["inherited"]
        print("PASS",lang,route,seal,flush=True)
    assert seals==[0,1,2]
    print("PASS previous engine, bilingual keyboard replies, locked and replay guards, 3 seals, reload and inheritance")

if "--debug" not in sys.argv:
    from package_audit import version,save_format
    from rc_evidence import check_sunletters
    def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
    bundle=root/f"dist/Soulwild-{version}-playtest.zip"
    assert sha(exe)==sha(bundle.with_suffix("")/"content/Engine.exe")
    with zipfile.ZipFile(bundle) as z:
        assert hashlib.sha256(z.read(bundle.stem+"/Engine.exe")).hexdigest()==sha(exe)
    report=dict(version=version,saveFormat=save_format,engine=sha(exe),archive=sha(bundle),
                previous=tag,previousEngine=digest,routes=results,
                scripts={name:sha(root/"tests"/name) for name in ("sunletters_live.py","sunletters_browser.cjs")})
    check_sunletters(report,sha(exe),sha(bundle))
    dst=root/f"knowledge_base/qa/rc{version.replace('.','').lstrip('0')}-sunletters.json"
    dst.write_bytes((json.dumps(report,indent=2)+"\n").encode())
