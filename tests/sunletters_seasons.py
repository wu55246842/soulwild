"""Measure the seal bonus against a no-reply fork of each season of one real save."""
import json
import os
from pathlib import Path
import sys
import tempfile
import zipfile

from climate import engine
from rc_intake import ROOT, QA, master, sha
from rc_return import advance, order, reject

if not __debug__:
    raise RuntimeError("Run with assertions enabled")


def replay():
    manifest = master()[0]["blank"]
    version = manifest["version"]
    archive = ROOT / "dist" / f"Soulwild-{version}-playtest.zip"
    assert sha(archive.read_bytes()) == manifest["archive"]
    reports = []
    with tempfile.TemporaryDirectory(prefix="sw-sun-seasons-") as folder:
        tmp = Path(folder)
        exe = tmp / "Engine.exe"
        with zipfile.ZipFile(archive) as z:
            blob = z.read(archive.stem + "/Engine.exe")
            assert sha(blob) == manifest["engine"]
            exe.write_bytes(blob)

        def run(path):
            env = {k:v for k,v in os.environ.items() if k in ("PATH", "WINDIR", "SYSTEMROOT")}
            env.update(TEMP=folder, TMP=folder, LOCALAPPDATA=str(path), SOULWILD_TEST_DIR=str(path),
                       RUST_MIN_STACK="33554432", TOKIO_WORKER_THREADS="1")
            return engine(exe, path, env)

        def reopen(call):
            call("Load", slot=1, backup=0, pause=True)
            s = call()
            assert not s["speed"] and s["saved"] and not s["cloud"]["stats"]["calls"]
            return s

        def inherit(call, key):
            call("Inherit", instance=key)
            s = call()
            assert not s["tick"] and not s["speed"] and s["voyage"]["id"] != key
            assert not s["cloud"]["stats"]["calls"]
            reject(call, "Inherit", instance=key)
            return s

        primary = tmp/"world"
        primary.mkdir()
        with run(primary) as call:
            call("Begin", slot=1, seed=741, difficulty=1, roles=[0,1,2], auto=True, expeditions=True,
                 delegate_letters=True, survey_priority=1, livelihoods=True, villages=True, society=True)
            call("Speed", value=0)
        carried = 0
        for season, (route, seal) in enumerate([("00000",0), ("11111",1), ("01100",2), ("11111",1)], 1):
            with run(primary) as call:
                start = reopen(call)
                v = start["voyage"]
                assert start["villageInfo"]["sunletters"]["collection"] == carried
                if not v["auto"]:
                    call("Auto", instance=v["id"], value=True)
                advance(call, lambda s:s["voyage"]["event"] == 25, 7200)
                call("Auto", instance=v["id"], value=False)
                if call()["voyage"]["living"]["villages"]["mode"] != 2:
                    order(call, "govern", mode=2)
                final = call()
            # Both arms start from identical bytes. No save field is edited.
            control = tmp/str(season)
            control.mkdir()
            slot = "check.slot1.json"
            (control/slot).write_bytes((primary/slot).read_bytes())
            with run(control) as call:
                assert reopen(call)["voyage"] == final["voyage"]
                baseline = inherit(call, v["id"])
                assert baseline["villageInfo"]["sunletters"]["collection"] == carried
            with run(primary) as call:
                assert reopen(call)["voyage"] == final["voyage"]
                for n, c in enumerate(route):
                    receipt = order(call, "sunletter", revision=n, choice=int(c))
                    reject(call, "Enterprise", **receipt)
                updated = call()["villageInfo"]["sunletters"]
                assert updated["stamp"] == seal
                result = inherit(call, v["id"])
                reject(call, "Enterprise", **receipt)
                changes = [a["trust"]-b["trust"] for a,b in zip(result["voyage"]["ports"],baseline["voyage"]["ports"])]
                expected = [0]*5
                if not carried & (1 << seal):
                    expected[[1,0,3][seal]] = 2
                assert changes == expected, changes
                carried |= 1 << seal
                assert result["voyage"]["living"]["sunletters"] == dict(entries=[], inherited=carried)
                reports.append(dict(season=season, route=route, seal=seal, collection=carried,
                                    tick=final["tick"], delta=changes))
            print("PASS", reports[-1], flush=True)
        with run(primary) as call:
            assert reopen(call)["voyage"] == result["voyage"]
    return dict(version=version, engine=manifest["engine"], archive=manifest["archive"],
                driver=sha(Path(__file__).read_bytes()), seasons=reports, finalColdRead=True)


if __name__ == "__main__":
    data = replay()
    if "--record" in sys.argv:
        path = QA/("rc"+data["version"].replace(".","").lstrip("0")+"-sun-seasons.json")
        path.write_bytes((json.dumps(data,indent=2)+"\n").encode())
