"""Engine-only soak for an isolated offline Windows lab. No account or model needed."""
import argparse,ctypes,hashlib,json,os,statistics,subprocess,time,uuid,zipfile
from contextlib import contextmanager
from pathlib import Path
from urllib import request
if not __debug__:raise RuntimeError("Assertions required")
ROOT=Path(__file__).resolve().parent
BUILD=json.loads((ROOT/"BUILD.json").read_bytes())
ORIGIN="http://127.0.0.1:4391"
def digest(data):return hashlib.sha256(data).hexdigest()

def review(path):
    raw=path.read_bytes()
    events=[json.loads(line) for line in raw.splitlines()]
    assert raw.endswith(b"\n") and len(events)>3
    start,*body,cold,end=events
    assert start["stage"]=="start" and cold["stage"]=="cold" and end["stage"]=="end"
    assert start["engine"]==BUILD["engine"] and start["archive"]==BUILD["archive"]
    assert start["version"]==BUILD["version"] and start["script"]==digest(Path(__file__).read_bytes())
    assert len({r["run"] for r in events})==1 and start["mode"] in ("smoke","lab")
    assert end["stage"]=="end" and all(r["seconds"]>=0 for r in events)
    smoke=start["mode"]=="smoke"
    assert all(a["time"]<=b["time"] and a["seconds"]<=b["seconds"] for a,b in zip(events,events[1:]))
    assert all(abs(r["time"]-start["time"]-r["seconds"])<10 for r in events)
    assert 0<=start["seconds"]<1 and end["time"]<=time.time()+10
    assert all(r["stage"] in ("sample","reload") for r in body)
    rows=[r for r in body if r["stage"]=="sample"]
    assert len(rows)>=3 and len(set(r["pid"] for r in body))==1
    assert [r["n"] for r in rows]==list(range(len(rows)))
    assert all(r["saved"] and r["calls"]==0 and not r["cloud"] and r["expanded"] for r in body+[cold])
    assert all(0<r["memory"] and r["speed"] in (0,1,3,8) for r in rows)
    assert all(r["speed"] or r["history"]==24 for r in rows[:-1])
    assert rows[-1]["speed"]==0
    if smoke:assert len(rows)==5
    for a,b in zip(rows,rows[1:]):
        assert a["tick"]<b["tick"] and all(a[k]<=b[k] for k in ("history","shipped","jobs","delivered"))
    interval=1 if smoke else 12
    expected=[]
    for r in rows:
        expected.append(("sample",r["n"]))
        if (r["n"]+1)%interval==0 and r is not rows[-1]:expected.append(("reload",r["n"]))
    assert [(r["stage"],r["n"]) for r in body]==expected
    reloads=[r for r in body if r["stage"]=="reload"]
    for r in reloads:
        n=r["n"]
        assert rows[n]["tick"]<=r["tick"]<rows[n+1]["tick"] and r["matched"] and r["pause"]>=1
    last=rows[-1]
    assert cold["matched"] and cold["tick"]>=last["tick"] and cold["history"]==last["history"]
    assert cold["snapshot"]==last["snapshot"] and cold["tick"]==last["tick"]
    alarms=[]
    medians=[]
    span=last["seconds"]-rows[0]["seconds"]
    gap=max(b["seconds"]-a["seconds"] for a,b in zip(rows,rows[1:]))
    if not smoke:
        assert span>=86400 and len(reloads)>=23 and gap<=400
        assert rows[0]["seconds"]<=60 and cold["seconds"]-last["seconds"]<=90
        assert all(r["seconds"]-rows[r["n"]]["seconds"]<60 for r in reloads)
        assert {1,3,8}<=set(r["speed"] for r in rows)
        assert last["history"]==24 and last["quests"]==[3]*3 and last["boards"]==5 and last["rescues"]==3
        assert last["surveys"]==6 and last["guildDays"]>0 and last["guildGold"]>=240
        assert 0<last["kept"]<=last["accepted"]<=6 and last["active"]>=500
        assert last["shipped"]>0 and last["delivered"]>0
        for hour in range(24):
            points=[r["memory"] for r in rows if int((r["seconds"]-rows[0]["seconds"])//3600)==hour]
            assert len(points)>=10
            medians.append(int(statistics.median(points)))
        if any(all(a<b for a,b in zip(medians[i:i+5],medians[i+1:i+6])) for i in range(19)):
            alarms.append("six rising hourly medians")
        if medians[-1]-medians[0]>32*1024**2:alarms.append("private bytes increased by over 32 MiB")
    return dict(status="short-smoke-only" if smoke else "investigate" if alarms else "needs-human-review",
        elapsedSeconds=round(span,2),samples=len(rows),reloads=len(reloads),maxGapSeconds=round(gap,2),
        tick=cold["tick"],cloudCalls=0,privateBytesByHour=medians,alerts=alarms,log=digest(raw),
        hardwareVerified=False,physicalDisconnectVerified=False,releaseApproved=False)

def private_bytes(pid):
    from ctypes import wintypes as w
    class Counters(ctypes.Structure):
        _fields_=[("size",w.DWORD),("faults",w.DWORD)]+[("value"+str(i),ctypes.c_size_t) for i in range(9)]
    kernel=ctypes.WinDLL("kernel32",use_last_error=True)
    kernel.OpenProcess.restype=w.HANDLE
    handle=kernel.OpenProcess(0x410,False,pid)
    if not handle:raise ctypes.WinError()
    try:
        info=Counters()
        info.size=ctypes.sizeof(info)
        if not ctypes.windll.psapi.GetProcessMemoryInfo(w.HANDLE(handle),ctypes.byref(info),info.size):
            raise ctypes.WinError()
        assert info.value8>0
        return info.value8
    finally:kernel.CloseHandle(w.HANDLE(handle))

@contextmanager
def engine(exe,folder,smoke):
    env={k:v for k,v in os.environ.items() if k.upper() in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(LOCALAPPDATA=str(folder),TEMP=str(folder),TMP=str(folder),SOULWILD_TEST_DIR=str(folder),
        RUST_MIN_STACK="33554432",TOKIO_WORKER_THREADS="1")
    http=request.build_opener(request.ProxyHandler({}))
    with subprocess.Popen([exe,"--test-world","--soak"]+(["--fast"] if smoke else []),cwd=folder,
            env=env,stdout=subprocess.PIPE,creationflags=subprocess.CREATE_NO_WINDOW) as proc:
        try:
            assert any(x.strip()==("Soulwild "+ORIGIN+"/").encode() for x in proc.stdout)
            def call(action=None,**data):
                assert proc.poll() is None
                raw=json.dumps(dict(action=action,**data)).encode() if action else None
                req=request.Request(ORIGIN+("/command" if action else "/state"),raw,
                    {"Origin":ORIGIN,"Content-Type":"application/json"})
                with http.open(req,timeout=10) as stream:s=json.load(stream)
                assert s["saved"]
                if not action:assert not s["cloud"]["active"] and not s["cloud"]["stats"]["calls"]
                return s
            try:
                yield call,proc.pid
            except InterruptedError:
                call("Quit")
                assert proc.wait(timeout=10)==0
                raise
            call("Quit")
            assert proc.wait(timeout=10)==0
        finally:
            if proc.poll() is None:proc.kill()

def snapshot(s):
    v=s["voyage"]
    c=v["living"]["villages"]
    assert s["slot"]==1 and s["seed"]==741 and c["expansion"]
    payload=json.dumps(v,sort_keys=True,separators=(",",":")).encode()
    return dict(tick=s["tick"],snapshot=digest(payload),history=len(v["history"]),expanded=c["expansion"],
        saved=s["saved"],cloud=s["cloud"]["active"],calls=s["cloud"]["stats"]["calls"])

def record(bundle,folder,smoke):
    assert os.name=="nt" and digest(bundle.read_bytes())==BUILD["archive"]
    folder.mkdir(exist_ok=False)
    exe=folder/"Engine.exe"
    with zipfile.ZipFile(bundle) as z:blob=z.read("Soulwild-"+BUILD["version"]+"-playtest/Engine.exe")
    assert digest(blob)==BUILD["engine"]
    exe.write_bytes(blob)
    run=uuid.uuid4().hex
    began=time.monotonic()
    path=folder/"samples.jsonl"
    def log(stage,**data):
        with path.open("a",encoding="utf8") as f:
            f.write(json.dumps(dict(stage=stage,run=run,time=time.time(),seconds=time.monotonic()-began,**data))+"\n")
            f.flush()
            os.fsync(f.fileno())
    log("start",mode="smoke" if smoke else "lab",engine=BUILD["engine"],archive=BUILD["archive"],
        version=BUILD["version"],script=digest(Path(__file__).read_bytes()))
    try:
        with engine(exe,folder,smoke) as (call,pid):
            call("Begin",slot=1,seed=741,roles=[0,1,2],auto=False,difficulty=1,expeditions=True,
                 delegate_letters=True,survey_priority=1,livelihoods=True,villages=True,society=True)
            s=call()
            instance=s["voyage"]["id"]
            call("Enterprise",instance=instance,generation=s["generation"],order=dict(kind="expand",tick=0,active=True))
            call("Auto",instance=instance,value=True)
            call("Speed",value=8)
            n=0
            first=time.monotonic()
            last=-1
            while True:
                if (folder/"stop-requested").exists():raise InterruptedError()
                elapsed=time.monotonic()-first
                done=n==4 if smoke else elapsed>=86400+2
                if done:call("Speed",value=0)
                s=call()
                v=s["voyage"]
                if v["event"]==25 and v["guild"]["focus"] is None:
                    if s["speed"]:
                        call("Speed",value=0)
                        s=call()
                    call("Subscribe",instance=instance,day=s["tick"]//360,revision=v["guild"]["revision"],choice=1)
                    s=call()
                    v=s["voyage"]
                assert s["tick"]>last
                last=s["tick"]
                c=v["living"]["villages"]
                pledges=v["pledges"]["entries"]
                log("sample",n=n,pid=pid,speed=s["speed"],memory=private_bytes(pid),**snapshot(s),
                    active=sum(not x["dead"] for x in c["residents"]),delivered=c["society"]["delivered"],
                    shipped=v["harbors"]["shipped"],jobs=v["jobs"],guildDays=v["guild"]["days"],
                    guildGold=v["guild"]["funding"][1],quests=[len(k["story"]) for k in v["callings"]],
                    accepted=sum(bool(x["via_agent"]) for x in pledges),kept=sum(x["benefit"] is not None for x in pledges),
                    boards=sum(x["closed"] is not None for x in v["alerts"]),rescues=sum(x["stage"]=="Done" for x in v["rescues"]),
                    surveys=sum(x["closed"] is not None for x in v["journal"]["missions"]))
                if done:break
                if smoke or n%12==11:
                    call("Speed",value=0)
                    before=call()
                    stamp=time.monotonic()
                    time.sleep(1.1)
                    assert call()["tick"]==before["tick"]
                    call("Load",slot=1,backup=0)
                    loaded=call()
                    assert snapshot(loaded)==snapshot(before) and not loaded["speed"]
                    log("reload",n=n,pid=pid,matched=True,pause=time.monotonic()-stamp,**snapshot(loaded))
                call("Speed",value=8 if n<3 else [1,3,8,1][n%4])
                delay=.6 if smoke else min(60 if n<3 else 300,max(5,86405-(time.monotonic()-first)))
                deadline=time.monotonic()+delay
                while time.monotonic()<deadline:
                    time.sleep(max(0,min(2,deadline-time.monotonic())))
                    if (folder/"stop-requested").exists():
                        call("Speed",value=0)
                        raise InterruptedError()
                n+=1
        assert digest(exe.read_bytes())==BUILD["engine"]
        with engine(exe,folder,smoke) as (call,pid):
            call("Load",slot=1,backup=0)
            final=call()
            assert snapshot(final)==snapshot(s) and not final["speed"]
            log("cold",pid=pid,matched=True,**snapshot(final))
        log("end")
    except BaseException as error:
        log("failure",kind=type(error).__name__)
        raise
    return review(path)

if __name__=="__main__":
    p=argparse.ArgumentParser()
    group=p.add_mutually_exclusive_group(required=True)
    group.add_argument("--smoke",type=Path,metavar="ZIP")
    group.add_argument("--isolated-lab-24h",type=Path,metavar="ZIP")
    group.add_argument("--review",type=Path,metavar="JSONL")
    args=p.parse_args()
    if args.review:result=review(args.review)
    else:
        run=Path.cwd()/("soak-"+uuid.uuid4().hex)
        print(run,flush=True)
        result=record(args.smoke or args.isolated_lab_24h,run,bool(args.smoke))
    print(json.dumps(result,indent=2))
