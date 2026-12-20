"""Generate E07 fixtures from commands only, then cold-load every fixture in desktop mode."""
from pathlib import Path
import sys,tempfile,time,json,zipfile,os
base=Path(__file__).resolve().parent
root=base.parents[1]
sys.path.insert(0,str(root/"tests"))
from upgrade import sha,current,run,get,send
from desktop_update import run as desktop,extract
def stats(s):
    v=s["voyage"]
    return dict(event=v["event"],clinic=v["ports"][1]["clinic"],route=v["ports"][0]["route"],
                patientCount=v["ports"][1]["patients"],debt=v["debt"],boats=v["boats"],favor=v["people"][1]["favor"][2])
def wait(e):
    for _ in range(800):
        s=get()
        assert s["saved"] and not s["cloud"]["stats"]["calls"]
        if s["voyage"]["event"]==e and s["voyage"]["waiting"]:
            assert s["speed"]==0
            return s
        time.sleep(.02)
    raise TimeoutError(e)
def choose(e,c):
    s=wait(e)
    v=s["voyage"]
    key=dict(instance=v["id"],revision=v["revision"])
    if not s["options"][c]["enabled"]:send("Borrow",**key,choice=c)
    send("Decide",**key,choice=c,command=f"branch-{e}")
    if e==1:send("Speed",value=8)
def main():
    baseline=json.loads((base.parent/"preview-branches.json").read_bytes())
    assert sha(current.read_bytes())=="2887dde1d5b5c57497765b99d6da4a14e9bc1fde29dfe26cd75734a049d86a39"
    proof=dict(engine=baseline["engine"],seed=741,script=sha(Path(__file__).read_bytes()),calls=0,restored={})
    output=root/"dist"/(current.stem+"-crossing.zip")
    files={}
    with tempfile.TemporaryDirectory(prefix="sw-four-crossings-") as folder:
        location=Path(folder)
        binary=location/"bin"
        assert extract(current,binary)==proof["engine"]
        exe=binary/"Engine.exe"
        home=location/"initial"
        home.mkdir()
        def first():
            send("Begin",slot=1,seed=741,auto=False,difficulty=1)
            for e in range(1,7):choose(e,0)
            assert [x["crossing"] for x in wait(7)["options"]]==[p["forecast"] for p in baseline["paths"]]
        run(exe,home,first)
        files["E07.json"]=(home/"check.slot1.json").read_bytes()
        for route in baseline["paths"]:
            b=route["branch"]
            test=location/str(b)
            test.mkdir()
            slot=test/"check.slot1.json"
            slot.write_bytes(files["E07.json"])
            def cross():
                send("Load",slot=1,backup=0)
                choose(7,b)
                choose(8,0)
                s=wait(9)
                assert stats(s)==route["followups"][0]
                assert s["voyage"]["fleet"]["on_time"]==route["arrival"]
            run(exe,test,cross)
            files[f"E09-{b}.json"]=slot.read_bytes()
        # The only sources are files created above in this temporary directory.
        for name,raw in files.items():
            data=location/("cold-"+name)
            slots=data/"Soulwild"/"saves"
            slots.mkdir(parents=True)
            (slots/"world.slot1.json").write_bytes(raw)
            saved=json.loads(raw)
            assert saved["schema"]==11 and saved["voyage"]["waiting"]
            def reload(call):
                call("Load",slot=1,backup=0)
                s=call()
                assert s["speed"]==0 and s["tick"]==saved["tick"] and s["voyage"]==saved["voyage"]
                assert not s["cloud"]["active"] and s["slot"]==1
                proof["restored"][name]=dict(digest=sha(raw),tick=s["tick"],state=stats(s))
            desktop(binary,data,reload)
    files["proof.json"]=(json.dumps(proof,indent=2)+"\n").encode()
    files["README.md"]=(base/"crossing.md").read_bytes()
    files["verify.py"]=(base/"verify_crossing.py").read_bytes()
    assert not output.exists(),"Use a fresh copy for a new run"
    for name,raw in files.items():
        assert str(Path.home()).encode().lower() not in raw.lower()
        import re
        assert not re.search(rb"sk-(?:or-)?[A-Za-z0-9_-]{24,}",raw)
    with zipfile.ZipFile(output,"x",zipfile.ZIP_DEFLATED) as z:
        for n,data in files.items():z.writestr(n,data)
    print(output.name,sha(output.read_bytes()))
    print(proof["restored"])
if __name__=="__main__":
    if not __debug__:raise SystemExit("Run without -O")
    main()
