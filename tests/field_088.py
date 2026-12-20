"""Exercise the 0.8.8 playtest export and reviewer with synthetic data strictly in a temporary folder."""
import csv,hashlib,json,shutil,subprocess,sys,tempfile,zipfile
from pathlib import Path
root=Path(__file__).resolve().parents[1]
kit=root/"knowledge_base/field-088"
stem="Soulwild-0.8.8-preview"
out=root/"dist"/(stem+"-field-kit.zip")
files="START.md devices.csv display.csv sessions.csv playtest.html playtest-template.csv observations.py review.py".split()
def verify():
    if not __debug__:raise SystemExit("Run without -O")
    game=out.with_name(stem+".zip")
    digest=lambda b:hashlib.sha256(b).hexdigest()
    with zipfile.ZipFile(game) as z:
        engine=digest(z.read(stem+"/Engine.exe"))
    assert engine=="e26c95ff938fdae98498fca3350de6b9b6d4b0eeb367dc5b00ecc5541832c1e5"
    data={n:(kit/n).read_bytes() for n in files}
    assert digest(game.read_bytes()).encode() in data["START.md"] and engine.encode() in data["START.md"]
    for n in ("playtest.html","observations.py"):
        assert engine.encode() in data[n] and b"0.8.6" not in data[n] and b"998d2120" not in data[n].lower()
    with tempfile.TemporaryDirectory(prefix="sw-field-") as tmp:
        work=Path(tmp)
        for n,v in data.items():(work/n).write_bytes(v)
        def test(blocked=False):
            r=subprocess.run([sys.executable,"-I","-B","review.py"],capture_output=True,cwd=work)
            if blocked:
                assert r.returncode and b"AssertionError" in r.stderr
                return
            assert not r.returncode,r.stderr
            assert b"sample" not in r.stdout
            result=json.loads(r.stdout)
            assert result["releaseApproved"] is False
            return result
        def rows(n):
            with (work/n).open(encoding="utf-8-sig",newline="") as f:return list(csv.DictReader(f))
        def write(n,r):
            with (work/n).open("w",encoding="utf-8-sig",newline="") as f:
                c=csv.DictWriter(f,list(r[0]))
                c.writeheader()
                c.writerows(r)
        empty=test()
        assert not empty["observations"]["observed"] and len(empty["missing"])==24
        form="playtest-template.csv"
        export=subprocess.check_output(["node",root/"tests/fair_export.cjs"],cwd=work)
        assert export.splitlines()[0]==data[form].splitlines()[0]
        (work/form).write_bytes(export)
        r=rows(form)
        assert r[0]["notes"]=="'=sample, \"quote\"\nline2"
        expected={"observed":10,"independentGuidance":8,"consequenceAndAlternative":7,"choseToContinue":6,"thresholdsReached":True}
        assert test()["observations"]==expected
        for k,v in [("evidence","qa1"),("version","0.8.7-preview"),("engine",""),("independent","0"),("seconds","0")]:
            write(form,[{**r[0],k:v},*r[1:]])
            test(True)
        write(form,[{**r[0],"helped":"1"},*r[1:]])
        assert not test()["observations"]["thresholdsReached"]
        write(form,r)
        sessions=rows("sessions.csv")
        for i,row in enumerate(sessions):
            row.update(device="A",start_version="0.8.8-preview",seed="741",ending=str(i%3),evidence="QA"+str(i),
                       chapter1_minutes="80",chapter2_minutes="80",chapter3_minutes="80",idle_minutes="55",interruptions_minutes="18")
        for i,(k,v) in enumerate([("chapter3_minutes","200"),("chapter3_minutes","79.999"),("chapter3_minutes","200.001"),
                                ("start_version","0.8.6"),("seed","742"),("evidence","QA0"),("ending","4"),("idle_minutes","nan")],1):
            sessions[i][k]=v
        write("sessions.csv",sessions)
        result=test()
        assert result["completedSessions"]==4 and result["inTargetDuration"]==2 and len(result["withoutCompletedJourney"])==6
        display=rows("display.csv")
        for i,k in enumerate(("rounds","rounds_reload","rounds_legacy","mail","mail_reload","pending","fair","fair_reserve","fair_legacy")):display[i][k]="FAIL"
        write("display.csv",display)
        assert test()["failed"]==["V01","V02","V03","V04","V05","V06","V07","V08","V09"]
    with zipfile.ZipFile(out) as z:
        assert z.testzip() is None and z.namelist()==sorted(files) and all(z.read(n)==v for n,v in data.items())
    print("PASS 0.8.8 export, validation and matching. Real observations = 0.",digest(out.read_bytes()))
if __name__=="__main__":verify()
