"""Join only the fixed offline evidence files in a copy of this kit. Never approves release."""
import argparse,csv,hashlib,json,statistics,sys
from pathlib import Path
if not __debug__:raise RuntimeError("Enable assertions")
ROOT=Path(__file__).resolve().parent
sys.path.insert(0,str(ROOT))
import review,frames,soak,build_lab

def sha(data):return hashlib.sha256(data).hexdigest()

def summarize(folder):
    current=review.BUILD
    manifest=json.loads((folder/"build-check.json").read_bytes())
    assert all(current[key]==manifest[key] for key in ("version","engine","archive"))
    assert manifest["runner"]==sha((folder/"build_lab.py").read_bytes())
    report=review.summarize(folder)
    missing,failed,inspect=[],[],[]
    rows=[]
    def item(key,status,amount=None):
        assert status in ("missing","failed","inspect")
        rows.append(dict(check=key,status=status,detail=amount))
        {"missing":missing,"failed":failed,"inspect":inspect}[status].append(key)
    cases=report["failed"]
    for name,count,limit,prefix in [("devices","deviceRecords",2,("A","B")),("screens","displayRecords",24,("V",))]:
        n=report[count]
        bad=sum(code.startswith(prefix) for code in cases)
        item(name,"failed" if bad else "missing" if n<limit else "inspect",dict(records=n,expected=limit,failures=bad))
    score=report["observations"]
    item("firstChapter","missing" if score["observed"]<10 else "inspect" if score["thresholdsReached"] else "failed",score)
    minutes=report["activeMinutes"]
    item("journeys","inspect" if minutes else "missing",dict(completed=len(minutes),inTarget=report["inTargetDuration"],
        medianActiveMinutes=statistics.median(minutes) if minutes else None,
        medianWaitingMinutes=statistics.median(report["waitingMinutes"]) if minutes else None,
        observedWithoutCompletion=len(report["withoutCompletedJourney"])))
    depth=report["followups"]
    item("followups","inspect" if depth["sessions"] else "missing",depth)
    rights=report["rights"]
    item("rights","failed" if rights["holds"] else "missing" if rights["pending"] else "inspect",
        dict(reviewed=rights["reviewed"],pending=rights["pending"],holds=len(rights["holds"])))
    defects=report["defects"]
    item("fieldDefects","failed" if defects["blocking"] or defects["unlinkedFailures"] else "inspect",
        dict(reported=defects["total"],blocking=len(defects["blocking"]),pending=len(defects["pending"]),
             notLinked=len(defects["unlinkedFailures"])))
    base=folder/"evidence"
    device_data=(folder/"devices.csv").read_bytes()
    traces=set()
    for code in ("A","B"):
        key="frames"+code
        p=base/(key+".csv")
        if not p.exists():
            item(key,"missing")
            continue
        try:
            summary,_=frames.analyze(p.read_bytes())
            frames.compare(summary,device_data)
            assert summary["device"]==code and summary["trace"].lower() not in traces
            traces.add(summary["trace"].lower())
            item(key,"inspect",dict(sha256=summary["sha256"],pooled=summary["pooled"],
                intervals={n:r["intervals"] for n,r in summary["segments"].items()}))
        except (OSError,csv.Error,KeyError,AssertionError,ValueError,TypeError):
            item(key,"failed")
    log=base/"samples.jsonl"
    if not log.exists():item("soak","missing")
    else:
        try:
            trial=soak.review(log)
            assert trial["status"] in ("needs-human-review","investigate")
            item("soak","inspect" if trial["status"]=="needs-human-review" else "failed",
                dict(seconds=trial["elapsedSeconds"],reloads=trial["reloads"],digest=trial["log"],alerts=trial["alerts"]))
        except (OSError,KeyError,AssertionError,ValueError,TypeError,IndexError):
            item("soak","failed")
    lab=base/"build"
    if not lab.exists():item("compiler","missing")
    else:
        try:
            build_lab.review(manifest,lab)
            item("compiler","inspect",sha((lab/"session.json").read_bytes()))
        except (OSError,KeyError,AssertionError,ValueError,TypeError):
            item("compiler","failed")
    # Never export free-form notes, personal names, paths, exact hardware or runtime logs.
    return dict(version=current["version"],engine=current["engine"],archive=current["archive"],
        missing=missing,failed=failed,inspect=inspect,checks=rows,releaseApproved=False,
        requiresManualReview=True,identityVerified=False,sourceVerified=False,issuesClosed=False)

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("--out",type=Path)
    args=parser.parse_args()
    try:
        doc=summarize(ROOT)
    except (OSError,KeyError,AssertionError,TypeError,ValueError,csv.Error):
        raise SystemExit("Invalid sheets or build mismatch. Check the kit, then run review.py locally.") from None
    text=json.dumps(doc,indent=2)
    if args.out:
        with args.out.open("x",encoding="utf8") as out:out.write(text+"\n")
    print(text)

if __name__=="__main__":main()
