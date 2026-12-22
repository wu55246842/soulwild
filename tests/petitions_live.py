"""Survey and return on a real 0.22.0 save, then establish a trading post."""
import os,sys,subprocess,zipfile,tempfile,hashlib,json
from pathlib import Path
from forge_live import root,engine,wait,reject,key
from upgrade_desktop import BASELINES
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def chart(s):return s["voyage"]["frontier"]
def args(s,kind,**kw):return dict(**key(s),revision=chart(s)["revision"],order=dict(kind=kind,**kw))
def issue(call,kind,**kw):
    x=args(call(),kind,**kw)
    call("Outer",**x)
    reject(call,"Outer",**x)
def govern(call,mode):
    s=call()
    call("Enterprise",**key(s),order=dict(kind="govern",tick=s["tick"],mode=mode))
with tempfile.TemporaryDirectory(prefix="sw-local-news-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    version,digest=BASELINES[36]
    old=root/f"dist/Soulwild-{version}.zip"
    previous=Path(tmp)/"previous.exe"
    save=Path(tmp)/"check.slot1.json"
    with zipfile.ZipFile(old) as z:
        blob=z.read(old.stem+"/Engine.exe")
        assert hashlib.sha256(blob).hexdigest()==digest
        previous.write_bytes(blob)
    with engine(previous,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,
             expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
        call("Speed",value=0)
        issue(call,"sail",island=0)
        call("Speed",value=1)
        wait(call,lambda s:chart(s)["trip"]["phase"]=="ashore")
        call("Speed",value=0)
        for cell in (28,13,34):
            issue(call,"walk",cell=cell)
            issue(call,"investigate",choice=0)
        issue(call,"return")
        call("Speed",value=1)
        wait(call,lambda s:not chart(s)["trip"])
        call("Speed",value=0)
        issue(call,"found",island=0,tick=call()["tick"])
        issue(call,"manage_post",island=0,tick=call()["tick"],mode=3)
        call("Speed",value=8)
        wait(call,lambda s:chart(s)["posts"][0]["days"]>=7)
        call("Speed",value=0)
        before=call()
    raw=save.read_bytes()
    assert json.loads(raw)["schema"]==36
    def post(s):return chart(s)["posts"][0]
    def pending(s):return post(s).get("petitions",{}).get("current")
    def dawn(call):
        n=post(call())["days"]
        for _ in range(3):
            call("Speed",value=8)
            s=wait(call,lambda s:post(s)["days"]>n or not s["speed"])
            call("Speed",value=0)
            if post(call())["days"]>n:break
            assert s["voyage"]["event"]==25,(n,s["tick"],s["voyage"]["event"])
        assert post(call())["days"]==n+1,(n,post(call())["days"],call()["tick"])
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert call()["voyage"]==before["voyage"]
        for _ in range(14):
            dawn(call)
            if pending(call()):break
        seed=call()
        assert pending(seed) and not seed["speed"]
    opened=save.read_bytes()
    for lang in ("zh","en","expired"):
        save.write_bytes(opened)
        def ui(stage):
            subprocess.run(["node","tests/petitions_browser.cjs",lang,stage],cwd=root,check=True,timeout=42)
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            s=call()
            assert post(s)==post(seed)
            r=pending(s)
            if lang=="expired":
                for _ in range(3):dawn(call)
                b=post(call())
                assert not pending(call()) and b["petitions"]["missed"]==1
                assert b["petitions"]["recent"][0]["choice"] is None
                assert not sum(map(sum,b["petitions"]["paid"]))
                print("PASS expired",r,flush=True)
                continue
            data=dict(island=0,tick=s["tick"],posted=r["posted"],topic=r["topic"],choice=0)
            for mode in (0,1):
                govern(call,mode)
                reject(call,"Outer",**args(call(),"petition",**data))
            govern(call,2)
            reject(call,"Outer",**args(call(),"petition",**{**data,"topic":r["topic"]+1}))
            assert r["topic"]==2,r
            reject(call,"Outer",**args(call(),"petition",**{**data,"choice":1}))
            if lang=="en":issue(call,"manage_post",island=0,tick=s["tick"],mode=0)
            old=args(call(),"petition",**data)
            ui("answer")
            reject(call,"Outer",**old)
            reject(call,"Outer",**args(call(),"petition",**data))
            now=call()
            pick=pending(now)["choice"]
            assert pick==int(lang=="en")
            plan=now["outer"]["islands"][0]["petitions"][r["topic"]]
            unit,cost,effect=plan[1+pick*3:4+pick*3]
            for n,name in enumerate(("food","raw","crates")):
                assert post(now)[name]==post(s)[name]-(cost if unit==n else 0)
            dawn(call)
            active=call()
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert post(call())==post(active)
            for _ in range(3):dawn(call)
            after=call()
            assert not pending(after)
            resolved=post(after)["petitions"]["recent"][-1]
            assert resolved["choice"]==pick and resolved["topic"]==r["topic"]
            assert sum(map(sum,post(after)["petitions"]["paid"]))==1
            assert not after["cloud"]["stats"]["calls"]
            ui("receipt")
        assert json.loads(save.read_bytes())["schema"]==40
        with engine(exe,tmp,env) as call:
            call("Load",slot=1,backup=0)
            assert post(call())==post(after)
        print("PASS",lang,"0.22.0 post, choice, cost and receipt",resolved,flush=True)
