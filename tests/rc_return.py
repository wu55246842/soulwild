"""Follow a single offline slot across two seasons. No input saves, scripted edits or live model."""
import argparse,hashlib,json,os,tempfile,time,zipfile
from contextlib import contextmanager
from pathlib import Path
from urllib.error import HTTPError
from isolated_port import engine
from package_audit import root,version,save_format
if not __debug__:raise RuntimeError("Assertions required")

def sha(data):return hashlib.sha256(data).hexdigest()
def living(s):return s["voyage"]["living"]
def society(s):return living(s)["villages"]["society"]
def day(s):return society(s)["era"]["day"]
def sites(s):return living(s).get("network",{}).get("sites",[None]*5)

def advance(call,ready,limit):
    until=time.monotonic()+150
    while True:
        s=call()
        assert s["tick"]<=limit and time.monotonic()<until,(s["tick"],s["voyage"]["event"],day(s))
        if ready(s):
            call("Speed",value=0)
            s=call()
            assert not s["speed"] and ready(s)
            return s
        if not s["speed"]:call("Speed",value=8)
        time.sleep(.075)

def order(call,kind,**args):
    s=call()
    assert not s["speed"]
    cmd=dict(instance=s["voyage"]["id"],generation=s["generation"],
             order=dict(kind=kind,tick=s["tick"],**args))
    call("Enterprise",**cmd)
    return cmd

def reject(call,action,**args):
    before=call()
    try:call(action,**args)
    except HTTPError as e:
        assert e.code==400
        e.close()
    else:raise AssertionError("Repeated action accepted")
    after=call()
    assert before["voyage"]==after["voyage"] and before["tick"]==after["tick"]

def controls(call,kind,actions):
    book="pilotage" if kind=="pilot" else "lifeboat"
    target={"chart":0} if kind=="pilot" else {"site":0}
    for a in actions:
        r=call()["villageInfo"][book]["revision"]
        cmd=order(call,kind,action=int(a),revision=r,**target)
    reject(call,"Enterprise",**cmd)

previous="0.37.7"
known="43d6aafec8fe2afbdc2d962402f310ca2209a9a1b8db6993e5c3c4d7f854487a"

def previous_blob():
    archive=root/"dist"/f"Soulwild-{previous}-playtest.zip"
    with zipfile.ZipFile(archive) as z:blob=z.read(archive.stem+"/Engine.exe")
    assert sha(blob)==known
    return blob

def finances(s):
    soc=society(s)
    return [c["funds"] for c in soc["companies"]]

def travel(blob,path,old_only=False):
    exe=path/"Engine.exe"
    exe.write_bytes(previous_blob())
    env={k:v for k,v in os.environ.items() if k.upper() in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=str(path),TMP=str(path),SOULWILD_TEST_DIR=str(path),LOCALAPPDATA=str(path),
               TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    save=path/"check.slot1.json"
    stages=[]
    @contextmanager
    def run(name):
        with engine(exe,path,env) as call:
            if stages:
                call("Load",slot=1,backup=0,pause=True)
                a=call()
                assert not a["speed"] and a["tick"]==stages[-1]["tick"] and a["voyage"]==prev[0]
            yield call
            s=call()
            assert not s["speed"]
            prev[:]=[s["voyage"]]
            stages.append(dict(stage=name,tick=s["tick"],event=s["voyage"]["event"],day=day(s)))
        assert json.loads(save.read_bytes())["schema"]==(50 if sha(exe.read_bytes())==known else save_format)
        print("PASS",stages[-1],flush=True)
    prev=[]
    with run("mid-rescue") as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,expeditions=True,
             delegate_letters=True,livelihoods=True,villages=True,society=True)
        a=advance(call,lambda s:s["voyage"]["event"]>=3,5400)
        if living(a)["villages"]["mode"]!=2:order(call,"govern",mode=2)
        food=a["voyage"]["ledger"]["food"]
        trust=a["voyage"]["people"][0]["trust"][1]
        controls(call,"pilot","1122222")
        controls(call,"lifeboat",[1,8])
    with run("both-earned") as call:
        controls(call,"pilot","00011001122222")
        controls(call,"lifeboat",[6,16,2])
        s=call()
        assert living(s)["pilotage"]["medals"][0]==s["villageInfo"]["lifeboat"]["sites"][0]["best"]==3
        assert s["voyage"]["ledger"]["food"]==food+3 and s["voyage"]["people"][0]["trust"][1]==trust+3
    with run("dock-inspection") as call:
        controls(call,"pilot","6112222200011001122222")
        controls(call,"lifeboat",[20,1,8,6,16,2])
        assert call()["voyage"]["ledger"]["food"]==food+3 and call()["voyage"]["people"][0]["trust"][1]==trust+3
        a=advance(call,lambda s:day(s)>=30,32*360)
        v=a["voyage"]
        assert day(a)==30 and v["event"]==25 and len(v["history"])==24
        for i,(firm,plan) in enumerate([(0,0),(0,1),(1,2)]):
            receipt=order(call,"drydock",firm=firm,plan=plan,revision=i)
            reject(call,"Enterprise",**receipt)
        b=call()["voyage"]["ledger"]
        assert [v["ledger"][k]-b[k] for k in ("wood","ore","gold")]==[3,2,24]
        a=advance(call,lambda s:day(s)>=32,34*360)
        held=society(a)["mutual"]["dock"]["held"]
        assert held[0]>0
        deposited=finances(a)
        deposit_voyage=a["voyage"]
    mid=save.read_bytes()
    with run("successor-selected") as call:
        a=advance(call,lambda s:day(s)>=54,56*360)
        dock=society(a)["mutual"]["dock"]
        assert dock["held"]==[0]*3 and all(dock["surveyed"]) and dock["plans"]==[1,2,0]
        for r,n in enumerate([1,2,0]):
            def available(s):
                if any(site and site["opened"] is None for site in sites(s)):return []
                w,o,g,_=s["villageInfo"]["stationPlans"]["costs"][n]
                return [i for i,p in enumerate(s["voyage"]["ports"]) if not sites(s)[i] and p["route"]
                    and p["stock"][1]>=w+5 and p["stock"][3]>=o+4 and s["voyage"]["ledger"]["gold"]>=g+2]
            a=advance(call,available,call()["tick"]+50*360)
            receipt=order(call,"station",port=available(a)[0],kind_id=n,revision=r)
            reject(call,"Enterprise",**receipt)
        a=advance(call,lambda s:sum(bool(x and x["opened"]) for x in sites(s))==3
                  and any(x and x["uses"] for x in sites(s)),call()["tick"]+50*360)
        h=next(i for i,x in enumerate(sites(a)) if x and x["uses"])
        old=sites(a)[h]
        receipt=order(call,"station",port=h,kind_id=3,revision=3)
        reject(call,"Enterprise",**receipt)
    with run("prior-rejected") as call:
        a=call()
        assert living(a)["network"]["heir"]==h
        instance=a["voyage"]["id"]
        assert not a["voyage"]["frontier"].get("trip")
        witness=a["voyage"]["heir"]
        assert witness is not None and any(x<24 for x in a["voyage"]["people"][witness]["facts"])
        reject(call,"Inherit",instance=instance)
    assert json.loads(save.read_bytes())["voyage"]==a["voyage"]
    if old_only:return
    assert sha(blob)!=known
    exe.write_bytes(blob)
    with run("inherited") as call:
        original=call()
        call("Inherit",instance=instance)
        call("Speed",value=0)
        a=call()
        assert not society(a)["mutual"].get("dock")
        assert finances(a)==finances(original)
        assert a["voyage"]["id"]!=instance and len(a["voyage"]["history"])==0
        assert sum(x is not None for x in sites(a))==1
        station=sites(a)[h]
        assert station["kind"]==old["kind"] and station["inherited"] and station["paid"]==[0]*3 and not station["uses"]
        assert not living(a).get("pilotage") and not living(a).get("lifeboat")
        reject(call,"Inherit",instance=instance)
        reject(call,"Enterprise",**receipt)
    with run("second-ending") as call:
        a=advance(call,lambda s:s["voyage"]["event"]==25,5400)
        assert len(a["voyage"]["history"])==24 and sites(a)[h]["inherited"]
        end=a["voyage"]["ending"]
    with run("final-reload") as call:
        assert call()["voyage"]["ending"]==end
    midway=path/"midway"
    midway.mkdir()
    (midway/save.name).write_bytes(mid)
    env.update(TEMP=str(midway),TMP=str(midway),SOULWILD_TEST_DIR=str(midway),LOCALAPPDATA=str(midway))
    with engine(exe,midway,env) as call:
        call("Load",slot=1,backup=0,pause=True)
        a=call()
        assert a["voyage"]==deposit_voyage
        call("Inherit",instance=a["voyage"]["id"])
        call("Speed",value=0)
        after=call()
        assert not society(after)["mutual"].get("dock")
        assert finances(after)==[x+y for x,y in zip(deposited,held)]
        before=society(a)["mutual"]
        fresh=society(after)["mutual"]
        assert fresh["reserve"]==before["reserve"]
        assert fresh["accounts"]==[dict(item,last_fee=0) for item in before["accounts"]]
        [archive]=midway.glob("check.slot1.season-*.json")
        assert json.loads(archive.read_bytes())["voyage"]==deposit_voyage
    with engine(exe,midway,env) as call:
        call("Load",slot=1,backup=0,pause=True)
        assert call()["voyage"]==after["voyage"]
        reject(call,"Inherit",instance=a["voyage"]["id"])
    return dict(stages=stages,comparisons=len(stages)-1,seed=741,modelCalls=0,foodAward=3,trustAward=3,
                previousBuild=previous,previousEngine=known,reproducedRejection=True,archivePreserved=True,
                midSurvey=dict(before=deposited,held=held,after=finances(after),reload=True),
                staleOrdersRejected=True,heldAfter=dock["held"],dockPassed=dock["passed"],endings=[v["ending"],end],
                port=h,kind=old["kind"],usesBefore=old["uses"],inherited=1)

def validate(data,engine,archive):
    assert data["version"]==version and data["saveFormat"]==save_format
    assert data["engine"]==engine and data["archive"]==archive
    assert data["scripts"]=={n:sha((root/"tests"/n).read_bytes()) for n in ("isolated_port.py","rc_return.py")}
    assert data["previousEngine"]==known and data["previousBuild"]==previous and engine!=known
    assert data["archivePreserved"] and data["reproducedRejection"] and data["staleOrdersRejected"]
    assert data["modelCalls"]==0 and data["seed"]==741 and data["comparisons"]==7
    steps=data["stages"]
    assert [s["stage"] for s in steps]==["mid-rescue","both-earned","dock-inspection","successor-selected",
        "prior-rejected","inherited","second-ending","final-reload"]
    assert steps[0]["tick"]==steps[1]["tick"]>0 and steps[2]["day"]==32
    assert steps[4]["tick"]==steps[3]["tick"]>steps[2]["tick"] and steps[3]["day"]>=54
    assert [s["event"] for s in steps[2:]]==[25,25,25,1,25,25]
    assert steps[-1]["tick"]==steps[-2]["tick"]>steps[5]["tick"]
    assert data["inherited"]==1 and data["usesBefore"]>0 and data["port"] in range(5) and data["kind"] in range(3)
    assert data["foodAward"]==data["trustAward"]==3 and data["heldAfter"]==[0,0,0]
    assert len(data["endings"])==2 and all(e in range(3) for e in data["endings"])
    m=data["midSurvey"]
    assert m["reload"] and m["held"][0]>0 and m["held"][1:]==[0,0]
    assert len(m["before"])==3 and m["after"]==[x+y for x,y in zip(m["before"],m["held"])]

def test(old_only=False):
    base=root/"dist"/f"Soulwild-{version}-playtest.zip"
    blob=(root/"target/release/soulwild.exe").read_bytes()
    with zipfile.ZipFile(base) as z:assert z.read(base.stem+"/Engine.exe")==blob
    with tempfile.TemporaryDirectory(prefix="sw-return-") as tmp:
        data=travel(blob,Path(tmp),old_only)
    if not old_only:
        data.update(version=version,saveFormat=save_format,engine=sha(blob),archive=sha(base.read_bytes()),
            scripts={n:sha((root/"tests"/n).read_bytes()) for n in ("isolated_port.py","rc_return.py")})
    return data

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    mode=parser.add_mutually_exclusive_group()
    mode.add_argument("--record",action="store_true")
    mode.add_argument("--reproduce",action="store_true")
    args=parser.parse_args()
    data=test(args.reproduce)
    if args.record:
        validate(data,sha((root/"target/release/soulwild.exe").read_bytes()),
                 sha((root/"dist"/f"Soulwild-{version}-playtest.zip").read_bytes()))
        with (root/"knowledge_base/qa"/("rc"+version.replace(".","").lstrip("0")+"-return.json")).open("xb") as out:
            out.write((json.dumps(data,indent=2)+"\n").encode())
    print("Reproduced SW-0007 on previous build" if args.reproduce else "PASS cross-season expedition, shipyards, legacy and final reload")
