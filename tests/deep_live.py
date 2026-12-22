"""Opt-in one-call OpenRouter smoke in a temporary, unmodified seed world."""
from pathlib import Path
import json,os,sys,subprocess,tempfile,time
from urllib import request
from shore_090 import origin,root


def run():
    if not __debug__ or sys.argv[1:]!=["--paid"]:raise SystemExit("Requires --paid and assertions")
    secret=os.environ.pop("OPENROUTER_API_KEY","")
    if not secret.startswith("sk-or-"):raise SystemExit("Missing OpenRouter credential")
    client=request.build_opener(request.ProxyHandler({}))
    with tempfile.TemporaryDirectory(prefix="sw-deep-") as folder:
        env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
        env.update(TEMP=folder,TMP=folder,LOCALAPPDATA=folder,SOULWILD_TEST_DIR=folder,
                   TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
        with subprocess.Popen([root/"target/release/soulwild.exe","--test-world"],cwd=folder,env=env,
                stdout=subprocess.PIPE,creationflags=subprocess.CREATE_NO_WINDOW) as proc:
            try:
                assert any(line.strip()==("Soulwild "+origin+"/").encode() for line in proc.stdout)
                def call(action=None,**args):
                    assert proc.poll() is None
                    req=request.Request(origin+("/command" if action else "/state"),
                        json.dumps(dict(action=action,**args)).encode() if action else None,
                        {"Origin":origin,"Content-Type":"application/json"})
                    with client.open(req,timeout=6) as response:raw=response.read()
                    assert secret.encode() not in raw
                    data=json.loads(raw)
                    assert data["saved"]
                    return data
                call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=False,
                     expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
                assert not call()["speed"]
                call("Auto",instance=call()["voyage"]["id"],value=True)
                call("Speed",value=0)
                call("Connect",key=secret,limit=1)
                c=call()["cloud"]
                assert c["router"] and c["limit"]==1 and c["stats"]["calls"]==0
                call("Speed",value=1)
                for _ in range(110):
                    time.sleep(.25)
                    state=call()
                    stats=state["cloud"]["stats"]
                    if stats["success"]+stats["failures"]==1:break
                call("Speed",value=0)
                result={k:stats[k] for k in ("calls","success","failures","input","output","usd","unpriced","latency_ms","error")}
                for key in ("staged","assisted","applied","stale","dispatched","dropped"):
                    result[key]=sum(p["tracking"][key] for p in state["progress"])
                call("Disconnect")
                call("Quit")
                assert proc.wait(timeout=8)==0
                assert all(secret.encode() not in p.read_bytes() for p in Path(folder).glob("check*") if p.is_file())
                print(json.dumps(result,ensure_ascii=False))
                assert result["calls"]==1 and result["success"]==1 and not result["unpriced"]
            finally:
                if proc.poll() is None:proc.kill()


if __name__=="__main__":run()
