"""Start every building via normal player orders in unedited worlds, verify completion and reload.
Run with --record after building the release package. Occupancy and effects are tracked separately.
"""
import hashlib,json,os,sys,tempfile
from pathlib import Path
from forge_live import root,wait,key,reject
from isolated_port import engine
if not __debug__:raise RuntimeError("Enable assertions")
debug="--debug" in sys.argv
exe=root/"target"/("debug" if debug else "release")/"soulwild.exe"
def villages(s):return s["voyage"]["living"]["villages"]
def check():
    seen=set()
    runs=[]
    for batch in range(8):
        with tempfile.TemporaryDirectory(prefix="sw-build-") as tmp:
            env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
            env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
            with engine(exe,tmp,env) as call:
                call("Begin",slot=1,seed=741+batch,difficulty=batch%3,roles=[0,1,2],auto=False,expeditions=True,
                     delegate_letters=True,livelihoods=True,villages=True,society=True)
                start=call()
                assert start["tick"]==0
                plans=start["villageInfo"]
                assert [len(plans[k]) for k in ("cost","guild","reserves")]==[4,24,32]
                orders=[]
                for family,top in (("reserves",32),("guild",24),("cost",4)):
                    first=0 if family=="cost" and batch==7 else (top if family=="cost" else batch*5)
                    used=set()
                    for n in range(first,min(first+5,top)):
                        w,m,d=plans[family][n][:3]
                        s=call()
                        ports=s["voyage"]["ports"]
                        k=next(i for i,p in enumerate(ports) if i not in used and p["stock"][1]>=w and p["stock"][3]>=m)
                        used.add(k)
                        order={"reserves":dict(kind="reserve",site=n,revision=0,mode=0),
                               "guild":dict(kind="guild",craft=n,revision=0,open=True),
                               "cost":dict(kind="construct",plan=n)}[family]
                        args=dict(order=dict(**order,tick=0,port=k),**key(s))
                        call("Enterprise",**args)
                        after=call()
                        reject(call,"Enterprise",**args)
                        assert call()["voyage"]==after["voyage"]
                        p,q=ports[k],after["voyage"]["ports"][k]
                        assert [x-y for x,y in zip(p["stock"],q["stock"])]==[0,w,0,m,0]
                        assert [x-y for x,y in zip(q["spent"],p["spent"])]==[0,w,0,m,0]
                        assert after["voyage"]["ledger"]==start["voyage"]["ledger"]
                        orders.append((family,n,k,w,m,d))
                call("Auto",instance=start["voyage"]["id"],value=True)
                call("Speed",value=8)
                wait(call,lambda s:s["tick"]>=1080)
                call("Speed",value=0)
                final=call()
                c=villages(final)
                for family,n,k,*_ in orders:
                    if family=="cost":assert c["districts"][k]["built"][n]>=1
                    else:
                        collection,field=("stores","site") if family=="reserves" else ("guild","craft")
                        b,=[b for b in c["society"][collection] if b["k"]==k and b[field]==n]
                        assert b["status"]!=0 and b["start"]==0
                    assert (family,n) not in seen
                    seen.add((family,n))
                assert not final["cloud"]["stats"]["calls"]
            with engine(exe,tmp,env) as call:
                call("Load",slot=1,backup=0)
                assert call()["voyage"]==final["voyage"]
            runs.append(dict(seed=batch+741,difficulty=batch%3,orders=orders))
            print("PASS",batch+741,len(orders),"builds, duplicate rejected, actual costs, completion, reboot",flush=True)
    assert len(seen)==60
    return runs
if __name__=="__main__":
    def digest(f):return hashlib.sha256(f.read_bytes()).hexdigest()
    runs=check()
    evidence=dict(engine=digest(exe),script=digest(Path(__file__)),runner=digest(root/'tests/isolated_port.py'),cloudCalls=0,
        columns=["family","recipe","port","wood","ore","dawns"],runs=runs)
    if "--record" in sys.argv:
        from package_audit import version,save_format
        assert not debug and save_format==52 and digest(root/f"dist/Soulwild-{version}-playtest/content/Engine.exe")==evidence["engine"]
        dst=root/f"knowledge_base/qa/rc{version.replace('.','').lstrip('0')}-buildings.json"
        dst.write_bytes((json.dumps(evidence,indent=2)+"\n").encode())
    print("PASS 60 distinct orders on eight isolated worlds")
