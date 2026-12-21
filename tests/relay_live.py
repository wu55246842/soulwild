"""Read the same naturally encountered messages before and after a test-world reload."""
from council_live import engine, root
from pharmacy_live import wait
import os, subprocess, tempfile

def inbox(state):
    return (state["voyage"]["harbors"].get("relay") or {}).get("inbox", [])

def main():
    exe=root/"target/release/soulwild.exe"
    with tempfile.TemporaryDirectory(prefix="sw-relay-") as d:
        env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
        env.update(TEMP=d,TMP=d,SOULWILD_TEST_DIR=d,LOCALAPPDATA=d,TOKIO_WORKER_THREADS="1",
                   RUST_MIN_STACK="33554432",RUST_TEST_THREADS="1",UV_THREADPOOL_SIZE="1")
        def inspect(lang):
            subprocess.run(["node","--v8-pool-size=1","tests/pharmacy.cjs",lang,"relay"],
                           env=env,cwd=root,check=True,timeout=20)
        with engine(exe,d,env) as call:
            call("Begin",slot=1,seed=19,difficulty=1,roles=[0,1,2],auto=True,
                 expeditions=True,delegate_letters=True)
            call("Speed",value=8)
            wait(call,lambda s:any(inbox(s)) or s["tick"]>=5200)
            call("Speed",value=0)
            before=call()
            assert any(inbox(before)),before["tick"]
            print("First reading",before["tick"],inbox(before),flush=True)
            inspect("zh")
            assert inbox(call())==inbox(before)
        with engine(exe,d,env) as call:
            call("Load",slot=1,backup=0)
            assert inbox(call())==inbox(before)
            inspect("en")
            call("Speed",value=8)
            def checked(s):
                return any(m and m["check"] for m in inbox(s))
            wait(call,lambda s:checked(s) or s["tick"]>=5200)
            call("Speed",value=0)
            after=call()
            assert checked(after),after["tick"]
            print("Verified",after["tick"],inbox(after),flush=True)
            inspect("en")
            inspect("zh")
        with engine(exe,d,env) as call:
            call("Load",slot=1,backup=0)
            assert inbox(call())==inbox(after)
            print("PASS persisted firsthand checks, zero cloud calls")

if __name__=="__main__":
    main()
