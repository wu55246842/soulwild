"""Begin at E08, interrupt a real watch and keep the simulation running after the ending."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import tempfile
import zipfile

from isolated_port import engine
from package_audit import root, version, save_format
from rc_return import order, reject, advance, day

if not __debug__:
    raise RuntimeError("Enable assertions")


def wild(s):
    assert s["saved"] and not s["cloud"]["stats"]["calls"]
    return s["villageInfo"]["wilds"]


def run(exe, path, difficulty, seed):
    path.mkdir()
    env = {k:v for k,v in os.environ.items() if k in ("PATH","WINDIR","SYSTEMROOT")}
    env.update(TEMP=str(path),TMP=str(path),LOCALAPPDATA=str(path),SOULWILD_TEST_DIR=str(path),
               RUST_MIN_STACK="33554432",TOKIO_WORKER_THREADS="1")

    def reload(call, expected):
        call("Load",slot=1,backup=0,pause=True)
        actual=call()
        assert expected["voyage"]==actual["voyage"] and actual["tick"]==expected["tick"]
        assert wild(expected)==wild(actual)
        return actual

    def act(call,action,leader=3):
        s=call()
        receipt=order(call,"tidewild",revision=wild(s)["revision"],action=action,leader=leader)
        reject(call,"Enterprise",**receipt)
        assert call()["tick"]==s["tick"]

    with engine(exe,path,env) as call:
        call("Begin",slot=1,seed=seed,difficulty=difficulty,roles=[0,1,2],auto=True,expeditions=True,
             survey_priority=1,delegate_letters=True,livelihoods=True,villages=True,society=True)
        first=advance(call,lambda s:s["voyage"]["event"]>=9,3500)
        assert first["voyage"]["event"]<25
        act(call,20+difficulty)
        b=wild(call())
        land=b["state"]["camp"]["terrain"]
        assert land[3:]==[6]*9 and b["state"]["camp"]["storms"][0] in land[:3]
        act(call,17)
        order(call,"govern",mode=0)
        middle=advance(call,lambda s:len(s["voyage"]["living"]["tidewilds"]["logs"][0]["moves"])>=3,first["tick"]+1600)
        assert wild(middle)["active"] and middle["voyage"]["living"]["tidewilds"]["logs"][0]["moves"][1]["auto"]
        reject(call,"Enterprise",instance=middle["voyage"]["id"],generation=middle["generation"],
               order=dict(kind="tidewild",revision=wild(middle)["revision"],tick=middle["tick"],action=17,leader=3))
    with engine(exe,path,env) as call:
        reload(call,middle)
        end=advance(call,lambda s:s["voyage"]["event"]==25 and not wild(s)["active"],7400)
        assert len(end["voyage"]["history"])==24
        order(call,"govern",mode=2)
        # Simulate mismanagement on another coast, then see how the crew recovers.
        act(call,24)
        for i in range(12):
            b=wild(call())
            if not b["active"]:break
            possible=[p for p in b["options"] if p["action"]<12 and p["leader"]==0]
            worst=min(possible,key=lambda p:(p["hp"],-p["deficit"],p["score"]))
            act(call,worst["action"],0)
        failed=not wild(call())["won"]
        if failed:
            act(call,24)
            c=wild(call())["state"]["camp"]
            assert c["stock"][c["storms"][0]]==2
            while wild(call())["active"]:act(call,17)
        deny=call()
        reject(call,"Enterprise",instance=deny["voyage"]["id"],generation=deny["generation"],
               order=dict(kind="tidewild",revision=wild(deny)["revision"],tick=deny["tick"],action=24,leader=3))
        for k in range(5):
            if k in (difficulty,4):continue
            act(call,20+k)
            while wild(call())["active"]:act(call,17)
        old=call()
        assert not wild(old)["active"]
        after=advance(call,lambda s:day(s)>=40,17000)
        assert wild(old)==wild(after)
    with engine(exe,path,env) as call:
        reload(call,after)
        call("Inherit",instance=after["voyage"]["id"])
        call("Speed",value=0)
        future=call()
        assert wild(future)["state"]["levels"]==wild(old)["state"]["levels"]
        assert not any(wild(future)["state"]["tries"])
        finish=advance(call,lambda s:s["voyage"]["event"]==25,7200)
    with engine(exe,path,env) as call:
        reload(call,finish)
        assert wild(finish)["state"]["charters"]==wild(old)["state"]["charters"]
    row=dict(difficulty=difficulty,seed=seed,firstEvent=first["voyage"]["event"],interrupted=wild(middle)["revision"],
             firstEnding=end["voyage"]["ending"],secondEnding=finish["voyage"]["ending"],
             retry=failed,day=day(after),secondDay=day(finish),traditions=wild(old)["state"]["charters"],
             levels=wild(old)["state"]["levels"],restarts=3,cloudCalls=0)
    print("PASS",row,flush=True)
    return row


if __name__=="__main__":
    parser=argparse.ArgumentParser()
    mode=parser.add_mutually_exclusive_group()
    mode.add_argument("--debug",action="store_true")
    mode.add_argument("--record",action="store_true")
    args=parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="sw-wild-campaign-") as folder:
        tmp=Path(folder)
        if args.debug:
            exe=root/"target/debug/soulwild.exe"
        else:
            package=root/"dist"/f"Soulwild-{version}-playtest.zip"
            with zipfile.ZipFile(package) as z:
                exe=tmp/"Engine.exe"
                exe.write_bytes(z.read(package.stem+"/Engine.exe"))
            assert exe.read_bytes()==(root/"target/release/soulwild.exe").read_bytes()
        runs=[run(exe,tmp/str(d),d,seed) for d,seed in enumerate((741,19,49283))]
        assert any(row["retry"] for row in runs)
        if args.record:
            sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
            report=dict(version=version,saveFormat=save_format,engine=sha(exe),archive=sha(package),
                        script=sha(Path(__file__)),runs=runs)
            out=root/f"knowledge_base/qa/rc{version.replace('.','').lstrip('0')}-wild-campaign.json"
            out.write_bytes((json.dumps(report,indent=2)+"\n").encode())
