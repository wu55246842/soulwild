"""Exercise two actual engine builds against copies. No live user data."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time
from urllib import request, error
from zipfile import ZipFile

root=Path(__file__).resolve().parents[1]
previous=root/"dist/Soulwild-0.2.0-preview.zip"
current=root/"dist/Soulwild-0.8.5-preview.zip"
origin="http://127.0.0.1:4388"
http=request.build_opener(request.ProxyHandler({}))

def sha(data):
    return hashlib.sha256(data).hexdigest()

def unpack(bundle,dest):
    dest.mkdir()
    with ZipFile(bundle) as z:
        assert len(set(z.namelist()))==len(z.namelist())
        files=json.loads(z.read(bundle.stem+"/manifest.json"))["files"]
        raw=z.read(bundle.stem+"/Engine.exe")
        assert sha(raw)==files["Engine.exe"]
        exe=dest/"Engine.exe"
        exe.write_bytes(raw)
        return exe

def get(path="/state"):
    with http.open(origin+path,timeout=4) as resp:
        return json.load(resp)

def send(action,expected=200,**data):
    body=json.dumps(dict(action=action,**data)).encode()
    req=request.Request(origin+"/command",body,{"Content-Type":"application/json","Origin":origin})
    try:
        with http.open(req,timeout=5) as resp:
            assert resp.status==expected and json.load(resp)["saved"],action
    except error.HTTPError as e:
        if e.code!=expected:
            raise

def run(exe,profile,test):
    try:
        get()
    except error.URLError:
        pass
    else:
        raise RuntimeError("Isolated test port is in use")
    env=dict(os.environ,SOULWILD_TEST_DIR=str(profile))
    env.pop("OPENROUTER_API_KEY",None)
    flags=["--preview"] if origin=="http://127.0.0.1:4389" else []
    with subprocess.Popen([str(exe),"--test-world","--fast",*flags],env=env,
            stdout=subprocess.DEVNULL,creationflags=subprocess.CREATE_NO_WINDOW) as engine:
        try:
            for _ in range(100):
                assert engine.poll() is None
                try:
                    if get()["saved"]:
                        break
                except error.URLError:
                    time.sleep(.05)
            else:
                raise RuntimeError("Failed to launch")
            assert get()["cloud"]["stats"]["calls"]==0
            test()
            send("Quit")
            assert engine.wait(timeout=5)==0
        finally:
            if engine.poll() is None:
                engine.kill()

def main():
    assert sha(previous.read_bytes())=="107f46fa692a99d9fd1fa6590fb7d2be04f18d34ef42cac6b7d6ee8835b9ddaa"
    with tempfile.TemporaryDirectory(prefix="sw-rollback-") as temp:
        home=Path(temp)
        old=unpack(previous,home/"old")
        new=unpack(current,home/"new")
        profile=home/"profile"
        profile.mkdir()
        slot=profile/"check.slot1.json"
        receipt={"revision":0,"choice":1,"command":"qa-port"}
        def begin():
            send("Begin",slot=1,auto=False,seed=741,difficulty=1)
            receipt["instance"]=get()["voyage"]["id"]
            send("Decide",**receipt)
            for _ in range(200):
                if get()["voyage"]["waiting"]:
                    break
                time.sleep(.03)
            assert get()["tick"]==95
        run(old,profile,begin)
        before=slot.read_bytes()
        assert json.loads(before)["schema"]==2
        def upgrade():
            send("Load",slot=1,backup=0)
            state=get()
            assert state["voyage"]["journal"] is None
            send("Decide",**receipt)
            assert get()["voyage"]["ledger"]==state["voyage"]["ledger"]
            send("Decide",instance=receipt["instance"],revision=1,choice=0,command="qa-promise")
            assert len(get()["voyage"]["history"])==2
        run(new,profile,upgrade)
        after=slot.read_bytes()
        assert json.loads(after)["schema"]==11
        def incompatible():
            send("Load",expected=400,slot=1,backup=0)
            assert get()["slot"]==0
        run(old,profile,incompatible)
        assert slot.read_bytes()==after
        future=json.loads(after)
        future["schema"]=99
        slot.write_text(json.dumps(future),encoding="utf8")
        def guard():
            assert get("/slots")[1]["newer"]
            incompatible()
            send("Load",expected=400,slot=1,backup=1)
        run(new,profile,guard)
        assert json.loads(slot.read_bytes())["schema"]==99
        rollback=home/"rollback"
        rollback.mkdir()
        (rollback/slot.name).write_bytes(before)
        def restore():
            send("Load",slot=1,backup=0)
            state=get()
            assert state["tick"]==95
            assert state["voyage"]["history"]==json.loads(before)["voyage"]["history"]
            assert state["voyage"]["ledger"]==json.loads(before)["voyage"]["ledger"]
        run(old,rollback,restore)
        slot.write_bytes(after)
        def resume():
            send("Load",slot=1,backup=0)
            assert len(get()["voyage"]["history"])==2
        run(new,profile,resume)
        result={"fromEngine":sha(old.read_bytes()),"engine":sha(new.read_bytes()),
                "fromSchema":2,"toSchema":11,"rollbackTick":95,"receipts":[1,2,1,2],
                "futurePrimaryAndBackupRestoreBlocked":True,"offline":True}
        (root/"knowledge_base/preview-upgrade.json").write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
        print(json.dumps(result))
if __name__=="__main__":
    main()

