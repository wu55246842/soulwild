"""Resume a completed season and build stations, restart and pass one site to another season."""
import hashlib,json,os,sys,subprocess,tempfile,zipfile
from pathlib import Path
from forge_live import engine,key,root,reject,wait
from upgrade_desktop import BASELINES
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def sites(s):return s["voyage"]["living"].get("network",{}).get("sites",[None]*5)
def ui(lang,phase,choice):
    subprocess.run(["node","--v8-pool-size=1","tests/stations_browser.cjs",lang,phase,str(choice)],cwd=root,check=True,timeout=50)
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
with tempfile.TemporaryDirectory(prefix="sw-stations-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    save=Path(tmp)/"check.slot1.json"
    tag,digest=BASELINES[46]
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
    assert json.loads(save.read_bytes())["schema"]==46
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert call()["voyage"]==before["voyage"]
        def issue(a,k,n,r):
            return dict(kind="station",tick=a["tick"],port=k,kind_id=n,revision=r)
        def mode(n):
            call("Enterprise",**key(call()),order=dict(kind="govern",tick=call()["tick"],mode=n))
        def eligible(a,n):
            w,o,g,d=a["villageInfo"]["stationPlans"]["costs"][n]
            return next((k for k,p in enumerate(a["voyage"]["ports"]) if p["route"] and not sites(a)[k]
                         and p["stock"][1]>=w+5 and p["stock"][3]>=o+4),None)
        play(call,lambda a:eligible(a,1)!=None,before["tick"]+3600)
        a=call()
        k=eligible(a,1)
        mode(1)
        reject(call,"Enterprise",**key(call()),order=issue(a,k,1,0))
        ui("en","observe",k)
        mode(2)
        ui("zh","build",k)
        print("First site",k,sites(call())[k],flush=True)
        assert sites(call())[k]["kind"]==1
        reject(call,"Enterprise",**key(call()),order=issue(a,k,1,0))
        reject(call,"Enterprise",**key(call()),order=issue(a,(k+1)%5,1,1))
    assert json.loads(save.read_bytes())["schema"]==50
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        for revision,n in enumerate([2,0],1):
            play(call,lambda a:sites(a)[k]["opened"]!=None and eligible(a,n)!=None,call()["tick"]+50*360)
            a=call()
            k=eligible(a,n)
            call("Enterprise",**key(a),order=issue(a,k,n,revision))
            assert sites(call())[k]["kind"]==n
        play(call,lambda a:sites(a)[k]["opened"]!=None and any(x and x["uses"] for x in sites(a)),call()["tick"]+30*360)
        h=next(i for i,x in enumerate(sites(call())) if x and x["uses"])
        ui("en","choose",h)
        v=call()["voyage"]
        assert v["living"]["network"]["heir"]==h
        ui("zh","summary",h)
        print("Successor",h,v["living"]["network"],flush=True)
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert call()["voyage"]["living"]["network"]["heir"]==h
        call("Inherit",instance=v["id"])
        # An inherited auto voyage starts at 1x. Freeze it before taking the
        # snapshot so the browser cannot advance a service day during inspection.
        call("Speed",value=0)
        a=call()
        assert not a["speed"]
        assert sum(bool(x) for x in sites(a))==1
        site=sites(a)[h]
        assert site["kind"]==v["living"]["network"]["sites"][h]["kind"] and site["inherited"] and not site["uses"]
        reject(call,"Enterprise",**key(a),order=issue(a,h,3,0))
        ui("en","inherit",h)
        assert call()["tick"]==a["tick"] and sites(call())[h]==site
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert sites(call())[h]==site
        assert not call()["cloud"]["stats"]["calls"]
    print("PASS built three sites in a migrated world, carried one through two restarts")
