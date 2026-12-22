"""Exercise retained learning, imports and the bilingual UI without remote calls."""
from pathlib import Path
import os, sys, json, tempfile, hashlib, subprocess
from forge_live import root, engine, wait

if not __debug__:
    raise RuntimeError("Enable assertions")
build = "debug" if "--debug" in sys.argv else "release"
exe = root / "target" / build / "soulwild.exe"
with tempfile.TemporaryDirectory(prefix="sw-reflect-") as workspace:
    env = {k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=workspace,TMP=workspace,SOULWILD_TEST_DIR=workspace,LOCALAPPDATA=workspace,
               TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    save = Path(workspace) / "check.slot1.json"
    previous = root / "dist/Soulwild-0.12.0-preview1/content/Engine.exe"
    if "--previous" in sys.argv:
        assert hashlib.sha256(previous.read_bytes()).hexdigest() == "d65095938a0ffe1c281c6f5b4fb79a830efc5145ea8a77ff0a0f7c340cd1cd10"
        with engine(previous,workspace,env) as call:
            call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,
                 expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
            wait(call,lambda s:s["voyage"]["living"]["convoys"])
            call("Speed",value=0)
            before=call()
            assert before["voyage"]["living"]["convoys"]
        assert json.loads(save.read_bytes())["schema"]==23
    with engine(exe,workspace,env) as call:
        if "--previous" in sys.argv:
            call("Load",slot=1,backup=0)
            now=call()
            assert now["tick"]==before["tick"]
            expected=before["voyage"]["frontier"].copy()
            assert expected["trip"] is None
            for field in ("visits","rare","gathered","made","ready","known"):
                assert len(expected[field])==3
                expected[field]=expected[field]+[0]*4
            expected["projects"]=[0]*4
            assert now["voyage"]["frontier"]==expected
            assert now["voyage"]["living"]["convoys"]==before["voyage"]["living"]["convoys"]
            assert all(not j["lessons"] for j in now["voyage"]["living"]["journals"])
        else:
            call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,
                 expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
        call("Speed",value=8)
        for n in range(1,7):
            checkpoint=wait(call,lambda s:s["tick"]>=n*900 or not s["speed"])
            if not checkpoint["speed"]:
                assert checkpoint["voyage"]["event"]==25
                call("Speed",value=8)
                wait(call,lambda s:s["tick"]>=n*900)
        call("Speed",value=0)
        state=call()
        assert not state["cloud"]["stats"]["calls"]
        living=state["voyage"]["living"]
        js=living["journals"]
        assert sum(j["heard"] for j in js)==sum(j["sent"] for j in js)>0
        assert sum(j["changed"] for j in js)>0
        assert all(0<len(j["lessons"])<=12 for j in js)
        heroes=living["villages"]["society"]["heroes"]
        assert any(h["brain"]["insight"]["checked"] for h in heroes)
        print("PASS",state["tick"],"steps",[(j["heard"],j["changed"],j["checked"]) for j in js],flush=True)
    with engine(exe,workspace,env) as call:
        call("Load",slot=1,backup=0)
        assert call()["voyage"]["living"]==living
        subprocess.run(["node","tests/reflection_browser.cjs"],cwd=root,timeout=65,check=True)
        assert call()["voyage"]["living"]==living
    assert json.loads(save.read_bytes())["schema"]>=24
    print("PASS persistent memory and read-only inspection")
