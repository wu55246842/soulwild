"""Recover an interrupted trial in an isolated packaged engine. Never use an actual key."""
import hashlib,http.client,json,os,subprocess,sys,tempfile,time,zipfile
from pathlib import Path
from package_audit import root,version,save_format
import psutil
if not __debug__:raise RuntimeError("Enable assertions")
def digest(data):return hashlib.sha256(data).hexdigest()
def start(folder,stats,expected_limit=90):
    env={k:os.environ[k] for k in ("SYSTEMROOT","WINDIR","PATH") if k in os.environ}
    env.update(LOCALAPPDATA=str(folder),TEMP=str(folder),TMP=str(folder),SOULWILD_TEST_DIR=str(folder),
               TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    flags=["--test-world","--soak","--plan-test"]
    origin="http://127.0.0.1:4395"
    marker="sk-or-"+"qa-unused"
    if stats:
        flags+=["--openrouter","--resume-trial"]
        env["OPENROUTER_API_KEY"]=marker
    client=http.client.HTTPConnection("127.0.0.1",4395,timeout=6)
    with subprocess.Popen([folder/"Engine.exe",*flags],cwd=folder,env=env,stdout=subprocess.PIPE,
            creationflags=subprocess.CREATE_NO_WINDOW) as p:
        try:
            assert any(line.strip()==f"Soulwild {origin}/".encode() for line in p.stdout)
            proc=psutil.Process(p.pid)
            def call(action=None,**kw):
                assert p.poll() is None
                raw=json.dumps(dict(action=action,**kw)).encode() if action else None
                client.request("POST" if action else "GET","/command" if action else "/state",raw,
                    {"Origin":origin,"Content-Type":"application/json"})
                r=client.getresponse()
                result=r.read()
                assert r.status==200 and marker.encode() not in result
                out=json.loads(result)
                assert out["saved"]
                return out
            if not stats:
                call("Speed",value=0)
                call("Connect",key=marker,limit=90)
                s=call()
                assert not s["speed"] and not s["cloud"]["stats"]["calls"]
            else:
                s=call()
                c=s["cloud"]
                assert not s["speed"] and c["active"] and c["router"]
                assert c["limit"]==expected_limit and not c["pending"] and c["stats"]==stats
                assert c["exhausted"] or stats["calls"]>=expected_limit
                call("Speed",value=1)
                samples=0
                for _ in range(7):
                    time.sleep(.22)
                    live=call()
                    assert live["cloud"]["stats"]==stats and live["thinking"] is None
                    connections=proc.net_connections(kind="inet")
                    assert connections and all(tuple(x.laddr)==("127.0.0.1",4395) and
                        (not x.raddr or x.raddr.ip=="127.0.0.1") for x in connections)
                    samples+=1
                call("Speed",value=0)
                assert live["tick"]>s["tick"]
                call("Disconnect")
                assert not call()["cloud"]["active"]
            call("Quit")
            assert p.wait(timeout=6)==0
        finally:
            client.close()
            if p.poll() is None:p.kill()
    assert all(marker.encode() not in f.read_bytes() for f in folder.glob("check*") if f.is_file())
    if stats:return dict(samples=samples,steps=live["tick"]-s["tick"],callsAdded=live["cloud"]["stats"]["calls"]-stats["calls"])
def verify(engine):
    results=[]
    with tempfile.TemporaryDirectory(prefix="sw-budget-") as temp:
        folder=Path(temp)
        (folder/"Engine.exe").write_bytes(engine)
        start(folder,None)
        path=folder/"check.trial.json"
        for scenario in ("legacy","pending","unpriced","nearLimit","customCap"):
            snapshot=json.loads(path.read_bytes())
            stats=snapshot["stats"]
            stats.update(calls=1,failures=int(scenario=="unpriced"),success=int(scenario in ("nearLimit","customCap")),
                         unpriced=int(scenario in ("pending","unpriced")),usd=0.049 if scenario=="nearLimit" else 0.0)
            if scenario=="legacy":snapshot.pop("limit",None)
            if scenario=="customCap":snapshot["limit"]=1
            path.write_bytes(json.dumps(snapshot).encode())
            if scenario=="legacy":stats["unpriced"]=1
            result=start(folder,stats,1 if scenario=="customCap" else 90)
            assert json.loads(path.read_bytes())["stats"]==stats
            results.append(dict(scenario=scenario,**result))
    return results
def main():
    if "--debug" in sys.argv:
        assert "--record" not in sys.argv
        print("PASS debug",verify((root/"target/debug/soulwild.exe").read_bytes()))
        return
    archive=root/"dist"/f"Soulwild-{version}-playtest.zip"
    with zipfile.ZipFile(archive) as z:engine=z.read(archive.stem+"/Engine.exe")
    assert engine==(root/"target/release/soulwild.exe").read_bytes()
    results=verify(engine)
    evidence=dict(version=version,saveFormat=save_format,engine=digest(engine),archive=digest(archive.read_bytes()),
        script=digest(Path(__file__).read_bytes()),synthetic=True,providerBillingVerified=False,trials=results)
    dst=root/f"knowledge_base/qa/rc{version.replace('.','').lstrip('0')}-budget.json"
    if "--record" in sys.argv:dst.write_bytes((json.dumps(evidence,indent=2)+"\n").encode())
    print("PASS offline budget stops",results)
if __name__=="__main__":main()
