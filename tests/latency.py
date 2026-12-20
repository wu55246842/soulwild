"""Measure the shipped desktop engine in isolation. No WebView, game saves, or model."""
import hashlib, json, math, os, subprocess, tempfile, time, urllib.request
from pathlib import Path

root=Path(__file__).resolve().parents[1]
package=root/"dist/Soulwild-0.8.5-preview"
exe=package/"Engine.exe"
origin="http://127.0.0.1:4390"
http=urllib.request.build_opener(urllib.request.ProxyHandler({}))

def stats(samples):
    values=sorted(samples)
    return dict(count=len(values),median=values[math.ceil(len(values)*.5)-1],
                p95=values[math.ceil(len(values)*.95)-1],maximum=values[-1],samples=samples)

def probe():
    key=hashlib.sha256(exe.read_bytes()).hexdigest()
    assert key==json.loads((package/"manifest.json").read_bytes())["files"]["Engine.exe"]
    report=dict(engine=key,unit="ms",webview=False,framesMeasured=False,
                mode="desktop, new localhost connection per request, JSON decode included",runs=[])
    with tempfile.TemporaryDirectory(prefix="sw-response-") as d:
        env=dict(os.environ,LOCALAPPDATA=d)
        env.pop("OPENROUTER_API_KEY",None)
        def call(action=None,**fields):
            before=time.perf_counter_ns()
            command=action is not None
            endpoint="/command" if command else "/state"
            data=json.dumps(dict(action=action,**fields)).encode() if command else None
            req=urllib.request.Request(origin+endpoint,data,{"Content-Type":"application/json","Origin":origin})
            assert engine.poll() is None
            with http.open(req,timeout=6) as res:
                s=json.load(res)
            elapsed=round((time.perf_counter_ns()-before)/1000000,3)
            assert s["saved"]
            if not command:
                assert s["desktop"] and not s["cloud"]["active"] and not s["cloud"]["stats"]["calls"]
            return s,elapsed
        for phase in ("start","restart"):
            before=time.perf_counter_ns()
            with subprocess.Popen([exe,"--desktop"],env=env,cwd=d,stdin=subprocess.PIPE,stdout=subprocess.PIPE,
                                  creationflags=subprocess.CREATE_NO_WINDOW) as engine:
                try:
                    # Only contact the endpoint after this process announces successful binding.
                    ready=False
                    for line in engine.stdout:
                        if line.strip()==("Soulwild "+origin+"/").encode():
                            ready=True
                            break
                    assert ready,"Desktop engine unavailable. Check if port 4390 is occupied."
                    assert (Path(d)/"Soulwild/saves/world.json").exists()
                    call()
                    report[phase+"Ms"]=round((time.perf_counter_ns()-before)/1000000,3)
                    if phase=="start":
                        call("Begin",slot=1,seed=741,difficulty=1,auto=True,expeditions=True,delegate_letters=True)
                        for speed in (1,3,8):
                            call("Speed",value=0)
                            start=call()[0]["tick"]
                            call("Speed",value=speed)
                            reads=[]
                            for _ in range(100):
                                time.sleep(.054)
                                state,elapsed=call()
                                assert state["speed"]==speed and state["slot"]==1
                                reads.append(elapsed)
                            _,pause=call("Speed",value=0)
                            frozen=call()[0]
                            assert frozen["speed"]==0 and frozen["tick"]>start
                            time.sleep(.52)
                            assert call()[0]["tick"]==frozen["tick"]
                            loads=[]
                            for _ in range(10):
                                _,t=call("Load",slot=1,backup=0)
                                loads.append(t)
                                restored=call()[0]
                                assert restored["tick"]==frozen["tick"] and restored["voyage"]==frozen["voyage"]
                            report["runs"].append(dict(speed=speed,start=start,end=frozen["tick"],
                                                       state=stats(reads),load=stats(loads),pause=pause))
                    else:
                        _,report["restartLoadMs"]=call("Load",slot=1,backup=0)
                        restored=call()[0]
                        assert restored["tick"]==frozen["tick"] and restored["voyage"]==frozen["voyage"]
                        report.update(restored=True,calls=restored["cloud"]["stats"]["calls"])
                    call("Quit")
                    # FormClosed closes this pipe after the successful save acknowledgement.
                    engine.stdin.close()
                    assert engine.wait(timeout=6)==0
                finally:
                    if engine.poll() is None:
                        engine.kill()
    return report

if __name__=="__main__":
    result=probe()
    (root/"knowledge_base/preview-latency.json").write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
    print(result["startMs"],result["restartMs"],result["restartLoadMs"])
    for r in result["runs"]:
        print(r["speed"],r["start"],r["end"],r["state"]["p95"],r["load"]["p95"],r["pause"])

