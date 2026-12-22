"""Short accelerated rehearsal of the field route. Never produces a lab record."""
import io
import json
import sys
import tempfile
import time
import zipfile
from pathlib import Path
from rc_intake import ROOT, master, sha


def rehearse():
    board, files = master()
    build = board["blank"]
    stem = f'Soulwild-{build["version"]}-playtest'
    data = (ROOT / "dist" / (stem + ".zip")).read_bytes()
    assert sha(data) == build["archive"]
    with tempfile.TemporaryDirectory(prefix="sw-route-") as tmp:
        d = Path(tmp)
        for name in ("soak.py", "BUILD.json"):
            (d / name).write_bytes(files[name])
        exe = d / "Engine.exe"
        with zipfile.ZipFile(io.BytesIO(data)) as z:
            exe.write_bytes(z.read(stem + "/Engine.exe"))
        assert sha(exe.read_bytes()) == build["engine"]
        sys.path.insert(0, tmp)
        import soak
        assert Path(soak.__file__).resolve() == (d / "soak.py").resolve()
        checkpoints = []
        with soak.engine(exe,d,True) as (call,pid):
            call("Begin",slot=1,seed=741,roles=[0,1,2],auto=False,difficulty=1,expeditions=True,
                  delegate_letters=True,survey_priority=1,livelihoods=True,villages=True,society=True)
            s=call()
            instance=s["voyage"]["id"]
            call("Enterprise",instance=instance,generation=s["generation"],order=dict(kind="expand",tick=0,active=True))
            call("Auto",instance=instance,value=True)
            call("Speed",value=8)
            start=time.monotonic()
            nxt=360*10
            prev=(0,0,0,0)
            while True:
                time.sleep(1)
                s=call()
                if s["tick"]<nxt and s["speed"]:
                    assert time.monotonic()-start<300
                    continue
                call("Speed",value=0)
                s=call()
                v=s["voyage"]
                if v["event"]==25 and v["guild"]["focus"] is None:
                    call("Subscribe",instance=instance,day=s["tick"]//360,revision=v["guild"]["revision"],choice=1)
                    s=call()
                    v=s["voyage"]
                c=v["living"]["villages"]
                p=v["pledges"]["entries"]
                counters=(len(v["history"]),v["harbors"]["shipped"],v["jobs"],c["society"]["delivered"])
                checkpoint = dict(tick=s["tick"], active=sum(not x["dead"] for x in c["residents"]),
                    history=counters[0], shipped=counters[1], jobs=counters[2], delivered=counters[3],
                    guildDays=v["guild"]["days"], guildGold=v["guild"]["funding"][1],
                    quests=[len(k["story"]) for k in v["callings"]],
                    accepted=sum(bool(x["via_agent"]) for x in p), kept=sum(x["benefit"] is not None for x in p),
                    boards=sum(x["closed"] is not None for x in v["alerts"]),
                    rescues=sum(x["stage"]=="Done" for x in v["rescues"]),
                    surveys=sum(x["closed"] is not None for x in v["journal"]["missions"]))
                checkpoints.append(checkpoint)
                assert all(a<=b for a,b in zip(prev,counters))
                prev=counters
                snap=soak.snapshot(s)
                call("Load",slot=1,backup=0)
                assert soak.snapshot(call())==snap
                if s["tick"]>=360*80:break
                if s["tick"]>=nxt:nxt+=3600
                assert time.monotonic()-start<300
                call("Speed",value=8)
        with soak.engine(exe,d,True) as (call,pid):
            call("Load",slot=1,backup=0)
            assert soak.snapshot(call())==snap
        last = checkpoints[-1]
        assert len(checkpoints) >= 8 and last["active"] >= 500 and last["history"] == 24
        assert last["shipped"] and last["delivered"] and last["guildDays"] and last["guildGold"] >= 240
        assert last["quests"] == [3, 3, 3] and last["boards"] == 5 and last["rescues"] == 3
        assert last["surveys"] == 6 and 0 < last["kept"] <= last["accepted"] <= 6
        return dict(version=build["version"], engine=build["engine"], archive=build["archive"],
                    driver=sha(Path(__file__).read_bytes()), kit=board["kit"], seed=741,
                    mode="accelerated-local-only", reloads=len(checkpoints), coldSnapshot=snap["snapshot"],
                    coldMatched=True, cloudCalls=snap["calls"], checkpoints=checkpoints,
                    wallClockSoak=False, humanParticipants=0, releaseApproved=False)


if __name__ == "__main__":
    print(json.dumps(rehearse(), indent=2))
