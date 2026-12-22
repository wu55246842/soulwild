"""Use the local population fixture emitted by the Rust simulation, never personal data."""
import os,json,sys,tempfile,subprocess,shutil
from pathlib import Path
from forge_live import root,engine,wait
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
with tempfile.TemporaryDirectory(prefix="sw-memorial-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    save=Path(tmp)/"check.slot1.json"
    shutil.copyfile(root/"target/memorial-sample.json",save)
    fixture=json.loads(save.read_bytes())
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        before=call()
        assert before["voyage"]==fixture["voyage"] and not before["speed"]
        subprocess.run(["node","tests/memorial_browser.cjs"],cwd=root,timeout=80,check=True)
        assert call()["voyage"]==before["voyage"]
        call("Speed",value=8)
        wait(call,lambda x:x["tick"]>=before["tick"]+360)
        call("Speed",value=0)
        latest=call()
    with engine(exe,tmp,env) as call:
        call("Load",slot=1,backup=0)
        assert call()["voyage"]==latest["voyage"]
        print("PASS archive, next dawn and reload")
