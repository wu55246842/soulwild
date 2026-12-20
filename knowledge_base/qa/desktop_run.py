"""Profile our own desktop engine for a full normal-clock offline story. No WebView is started."""
import json,os,subprocess,tempfile,time,zipfile,hashlib,ipaddress,statistics
from pathlib import Path
from urllib import request
import psutil
root=Path(__file__).resolve().parents[2]
origin="http://127.0.0.1:4390"
http=request.build_opener(request.ProxyHandler({}))
version="Soulwild-0.8.5-preview"
sha=lambda b:hashlib.sha256(b).hexdigest()
def run():
    bundle=root/"dist"/(version+".zip")
    digest=sha(bundle.read_bytes())
    assert digest=="2887dde1d5b5c57497765b99d6da4a14e9bc1fde29dfe26cd75734a049d86a39"
    rows=[]
    with tempfile.TemporaryDirectory(prefix="sw-offline-story-") as tmp:
        directory=Path(tmp)
        exe=directory/"Engine.exe"
        with zipfile.ZipFile(bundle) as z:
            info=json.loads(z.read(version+"/manifest.json"))
            engine=z.read(version+"/Engine.exe")
            assert sha(engine)==info["files"]["Engine.exe"]
            exe.write_bytes(engine)
        env=dict(os.environ,LOCALAPPDATA=str(directory/"private"))
        env.pop("OPENROUTER_API_KEY",None)
        saved=None
        for phase in ("story","restore"):
            with subprocess.Popen([exe,"--desktop"],env=env,cwd=tmp,stdin=subprocess.PIPE,stdout=subprocess.PIPE,
                    creationflags=subprocess.CREATE_NO_WINDOW) as p:
                try:
                    assert any(line.strip()==("Soulwild "+origin+"/").encode() for line in p.stdout)
                    process=psutil.Process(p.pid)
                    def call(action=None,**kwargs):
                        assert p.poll() is None
                        req=request.Request(origin+("/command" if action else "/state"),
                            json.dumps(dict(action=action,**kwargs)).encode() if action else None,
                            {"Origin":origin,"Content-Type":"application/json"})
                        with http.open(req,timeout=6) as response:
                            v=json.load(response)
                        assert v["saved"]
                        if not action:
                            assert v["desktop"] and not v["cloud"]["active"] and v["cloud"]["stats"]["calls"]==0
                        return v
                    if phase=="restore":
                        call("Load",slot=1,backup=0)
                        s=call()
                        assert s["tick"]==saved["tick"] and s["speed"]==0 and s["voyage"]==saved["voyage"]
                    else:
                        assert call()["speed"]==0
                        call("Begin",slot=1,seed=741,difficulty=1,auto=True,expeditions=True,delegate_letters=True,survey_priority=1)
                        call("Speed",value=8)
                        t=time.monotonic()
                        while time.monotonic()-t<440:
                            s=call()
                            v=s["voyage"]
                            connections=process.net_connections(kind="inet")
                            local=0
                            other=0
                            listeners=0
                            for c in connections:
                                if c.status==psutil.CONN_LISTEN: listeners+=1
                                if all(ipaddress.ip_address(a.ip).is_loopback for a in (c.laddr,c.raddr) if a):
                                    local+=1
                                else:other+=1
                            assert listeners==1 and local>0 and other==0
                            rows.append(dict(elapsed=round(time.monotonic()-t,3),tick=s["tick"],event=v["event"],
                                history=len(v["history"]),local=local,other=other,private=process.memory_info().private))
                            if v["event"]==25:
                                assert len(v["history"])==24 and len(v["journal"]["missions"])==6 and len(v["rescues"])==3
                                assert len(v["encounters"])==2 and len(v["alerts"])==5 and v["ending"] in [0,1,2]
                                saved=s
                                break
                            time.sleep(.35)
                        assert saved is not None
                    call("Quit")
                    p.stdin.close()
                    assert p.wait(timeout=6)==0
                finally:
                    if p.poll() is None:p.kill()
        assert len(rows)>=250
        result=dict(version=version,archive=digest,engine=sha(engine),script=sha(Path(__file__).read_bytes()),
                    mode="desktop engine, 8x, 420ms clock, periodic child socket observations",
                    framesMeasured=False,webview=False,networkDisconnected=False,packetCapture=False,
                    calls=0,restored=True,samples=len(rows),tick=saved["tick"],elapsed=rows[-1]["elapsed"],
                    events=len(saved["voyage"]["history"]),ending=saved["voyage"]["ending"],
                    connectionsOutsideLoopback=sum(r["other"] for r in rows),
                    medianPrivateBytes=statistics.median(r["private"] for r in rows),
                    peakPrivateBytes=max(r["private"] for r in rows))
        out=Path(__file__).with_name("desktop-run-085.json")
        out.write_text(json.dumps(dict(summary=result,observations=rows),indent=2)+"\n",encoding="utf8")
        print(result)
if __name__=="__main__":
    if not __debug__:raise SystemExit("Run without -O")
    run()
