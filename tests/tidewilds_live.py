"""Exercise a migrated campaign, manual steering, autonomous watches and inheritance."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import zipfile

from forge_live import engine, root, key, wait
from rc_return import advance, order, reject
from upgrade_desktop import BASELINES

if not __debug__:
    raise RuntimeError("Enable assertions")

debug = "--debug" in sys.argv
exe = root/"target"/("debug" if debug else "release")/"soulwild.exe"
previous, digest = BASELINES[51]

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def ui(lang,phase="manual"):
    subprocess.run(["node","--v8-pool-size=1","tests/tidewilds_browser.cjs",lang,phase],cwd=root,timeout=115,check=True)

def atlas(s):
    assert not s["cloud"]["stats"]["calls"]
    return s["villageInfo"]["wilds"]

def load(call):
    call("Load",slot=1,backup=0,pause=True)
    return call()

def deny(call,action,leader=3,shift=0,skip=0):
    s=call()
    reject(call,"Enterprise",**key(s),order=dict(kind="tidewild",tick=s["tick"]+shift,
           revision=atlas(s)["revision"]+skip,action=action,leader=leader))

with tempfile.TemporaryDirectory(prefix="sw-wilds-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    save=Path(tmp)/"check.slot1.json"
    old=root/f"dist/Soulwild-{previous}.zip"
    prev=Path(tmp)/"previous.exe"
    with zipfile.ZipFile(old) as z:
        blob=z.read(old.stem+"/Engine.exe")
        assert hashlib.sha256(blob).hexdigest()==digest
        prev.write_bytes(blob)
    with engine(prev,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,expeditions=True,
             survey_priority=1,delegate_letters=True,livelihoods=True,villages=True,society=True)
        before=advance(call,lambda s:s["voyage"]["event"]>=3,2200)
    assert json.loads(save.read_bytes())["schema"]==51
    with engine(exe,tmp,env) as call:
        assert load(call)["voyage"]==before["voyage"]
        deny(call,20)
        assert not any(p["ready"] for p in atlas(call())["preview"])
        advance(call,lambda s:s["voyage"]["event"]==25,5400)
        for mode in (0,1,2):
            order(call,"govern",mode=mode)
            if mode<2:deny(call,20)
        deny(call,20,shift=1)
        deny(call,20,skip=1)
        deny(call,25)
        ui("zh")
        deny(call,21)
        deny(call,11,0)
        deny(call,20,skip=-2)
        active=call()
        assert atlas(active)["revision"]==2
    assert json.loads(save.read_bytes())["schema"]==52
    with engine(exe,tmp,env) as call:
        assert load(call)["voyage"]==active["voyage"]
        ui("en")
        first=atlas(call())
        assert first["won"] and first["state"]["levels"][0]>0
        deny(call,20)
        print("PASS old campaign, bilingual steering and forecasts",flush=True)
        for port in range(1,5):
            receipt=order(call,"tidewild",revision=atlas(call())["revision"],action=20+port,leader=3)
            reject(call,"Enterprise",**receipt)
            start=call()["tick"]
            if port==1:
                ui("zh","auto")
                assert not call()["speed"]
            call("Speed",value=8)
            wait(call,lambda s:s["tick"]>=start+12*90)
            call("Speed",value=0)
            assert not atlas(call())["active"]
        end=call()
        runs=end["voyage"]["living"]["tidewilds"]["logs"]
        assert [r["port"] for r in runs]==list(range(5))
        for r in runs[1:]:
            assert all(m["auto"] and m["tick"]==r["since"]+90*(i+1) for i,m in enumerate(r["moves"]))
        done=atlas(end)["state"]
        assert max(map(max,done["skills"]))>=3
        print("PASS autonomous shores",done["levels"],done["skills"],flush=True)
    with engine(exe,tmp,env) as call:
        assert load(call)["voyage"]==end["voyage"]
        call("Inherit",instance=end["voyage"]["id"])
        call("Speed",value=0)
        fresh=call()
        new=atlas(fresh)["state"]
        assert new["tries"]==[0]*5 and new["levels"]==done["levels"] and new["charters"]==done["charters"]
        assert [sum(row) for row in new["skills"]]==[3 if max(row)>=3 else 0 for row in done["skills"]]
        deny(call,20)
    with engine(exe,tmp,env) as call:
        assert load(call)["voyage"]==fresh["voyage"]
        print("PASS inherited traditions, mentors and second cold read")

if not debug:
    from package_audit import version, save_format
    from rc_evidence import check_wilds
    bundle=root/f"dist/Soulwild-{version}-playtest.zip"
    with zipfile.ZipFile(bundle) as z:
        assert sha(exe)==hashlib.sha256(z.read(bundle.stem+"/Engine.exe")).hexdigest()
    data=dict(version=version,saveFormat=save_format,engine=sha(exe),archive=sha(bundle),previous=previous,
              previousEngine=digest,levels=done["levels"],charters=done["charters"],skills=done["skills"],
              inherited=new["skills"],automatic=[len(r["moves"]) for r in runs[1:]],won=done["earned"],
              scripts={n:sha(root/"tests"/n) for n in ("tidewilds_live.py","tidewilds_browser.cjs")})
    check_wilds(data,sha(exe),sha(bundle))
    dst=root/f"knowledge_base/qa/rc{version.replace('.','').lstrip('0')}-wilds.json"
    dst.write_bytes((json.dumps(data,indent=2)+"\n").encode())
