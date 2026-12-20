"""Inspect only the five generated fixtures after extraction. Writes nothing."""
import json,hashlib
from pathlib import Path
base=Path(__file__).resolve().parent
def check():
    proof=json.loads((base/"proof.json").read_bytes())
    assert proof["engine"]=="37a371de11d441526fbe7285fd43410dd45081762b2396c52321841e7ad73414" and proof["calls"]==0
    assert set(proof["restored"])=={"E07.json",*(f"E09-{i}.json" for i in range(4))}
    def load(name):
        raw=(base/name).read_bytes()
        item=proof["restored"][name]
        assert hashlib.sha256(raw).hexdigest()==item["digest"]
        s=json.loads(raw)
        v=s["voyage"]
        assert s["schema"]==11 and s["tick"]==item["tick"] and v["waiting"]
        assert item["state"]==dict(event=v["event"],clinic=v["ports"][1]["clinic"],route=v["ports"][0]["route"],
            patientCount=v["ports"][1]["patients"],boats=v["boats"],favor=v["people"][1]["favor"][2],debt=v["debt"])
        return v
    start=load("E07.json")
    assert start["event"]==7 and len(start["history"])==6
    expected=[(True,False,0,1,0),(False,True,1,1,0),(True,False,0,1,1),(True,True,0,0,0)]
    for i,wanted in enumerate(expected):
        v=load(f"E09-{i}.json")
        assert v["event"]==9 and v["id"]==start["id"] and v["history"][:6]==start["history"]
        assert [r["choice"] for r in v["history"][6:]]==[i,0]
        assert tuple(v["fleet"]["on_time"])==wanted[:2]
        actual=(v["ports"][1]["clinic"],v["ports"][0]["route"],v["ports"][1]["patients"],v["boats"],v["people"][1]["favor"][2])
        assert actual==wanted
        print(i,*actual)
    print("PASS E07 + four E09 outcomes")
if __name__=="__main__":
    if not __debug__:raise SystemExit("Run without -O")
    check()
