"""Audit pinned preview artifacts and a private copy of the field kit. Never grants approval."""
from pathlib import Path
import argparse,hashlib,json,subprocess,sys,zipfile,io,datetime as dt
from endurance_review import audit
from rounds_review import check_samples
here=Path(__file__).resolve().parent
root=here.parents[1]
proof=here/"port-089"
stem="Soulwild-0.8.9-preview"
pin="c048e71e6be4d794aeea5aca60a2615049465b2e903378af8ad338c75ebf2bbd"
sha=lambda b:hashlib.sha256(b).hexdigest()
read=lambda p:json.loads(p.read_bytes())
def logs(raw,digest,now):
    if len(raw)>16_000_000 or not raw.endswith(b"\n"):
        raise ValueError("Incomplete or oversized log")
    rows=[json.loads(line) for line in raw.splitlines()]
    entry=audit(rows,digest,now)
    errors=entry["issues"]
    errors.extend(check_samples(rows))
    tags=[r["stage"] for r in rows]
    if tags.count("start")!=1 or tags.count("pass")!=1 or tags.count("cold-reload")!=1 or tags[-2:]!=["cold-reload","pass"]:
        errors.append("single complete run required")
    points=[r for r in rows if r["stage"]=="sample"]
    if len(points)<288 or any(not isinstance(r["bytes"],int) or r["bytes"]<=0 or not r["pid"] for r in points):
        errors.append("missing memory or process evidence")
    if entry["sixRisingHours"]:errors.append("review rising memory")
    if not points or points[-1]["event"]!=25:errors.append("season not finished")
    return {"sha256":sha(raw),"samples":len(points),"seconds":entry["elapsedSeconds"],"issues":errors,
            "status":"incomplete" if errors else "manual-review-required"}
def inspect(field,log=None):
    if not __debug__:raise RuntimeError("Assertions required")
    summary=read(proof/"summary.json")
    assert summary["archive"]==pin
    raw=(root/"dist"/(stem+".zip")).read_bytes()
    assert sha(raw)==pin
    with zipfile.ZipFile(io.BytesIO(raw)) as z:
        info=json.loads(z.read(stem+"/manifest.json"))
        assert len(z.namelist())==6 and z.testzip() is None
        assert all(sha(z.read(stem+"/"+f))==expected for f,expected in info["files"].items())
    h=info["files"]["Engine.exe"]
    assert h==summary["audit"]["engine"] and info["source"]==summary["audit"]["source"]
    assert all(sha((proof/n).read_bytes())==v for n,v in summary["evidence"].items())
    def evidence(k):return read(proof/("preview-"+k+".json"))
    for k in ["http","journey","branches","resume","inventory"]:
        assert evidence(k)["engine"]==h
    for suffix,pinned in [("source","7bfd3bb5a8c48be0511905f806b09280c28a24da0b2aa17fbd921499f252dc02"),("qa","1dff2d906a52fd581f57cca0ff8e17966d83aa4b603e445a52a885ff50dd5730")]:
        companion=(root/"dist"/(stem+"-"+suffix+".zip")).read_bytes()
        assert sha(companion)==pinned
        if suffix=="qa":
            with zipfile.ZipFile(io.BytesIO(companion)) as z:
                assert len(z.namelist())==21 and z.testzip() is None
                for name in z.namelist():
                    assert name.startswith("knowledge_base/qa/") and (root/name).read_bytes()==z.read(name)
    buttons=read(here/"buttons-089.json")
    assert buttons["engine"]==h and buttons["archive"]==pin
    assert all(sha((root/"tests"/n).read_bytes())==v for n,v in buttons["scripts"].items())
    assert len(buttons["runs"])==3 and all(r["receipts"]==r["cancelled"]==r["accepted"]==5 and r["reload"] for r in buttons["runs"])
    assert len(evidence("host")["offers"])==5 and evidence("host")["refused"]==55 and evidence("host")["writeFailure"]
    assert all(r["assigned"]==r["assignmentCancellations"]==8 and r["cleanSeason"] and r["review"] and r["refused"]==6 and r["first"]["port"]==4 for r in buttons["runs"])
    assert summary["audit"]["fullBuildDays"]==480
    fresh=read(here/"portable-089.json")
    ag=read(here/"ag01-089.json")
    update=read(here/"desktop-update-089.json")
    assert fresh["archive"]==pin and fresh["engine"]==h and len(fresh["cases"])==9
    assert update["bundle"]==pin and update["engine"]==h and update["restored"] and update["retained"]
    assert sha((root/"dist"/(stem+"-source.zip")).read_bytes())==ag["archive"] and ag["synthetic"] and not ag["paidCalls"]
    for f,digest in [("port_portable.py",fresh["script"]),("ag01_089.py",ag["script"]),("ag01_probe.rs",ag["harness"]),("port_update.py",update["script"])]:
        location=root/"probes"/f if f.startswith("ag01_") and (root/"probes"/f).is_file() else root/"tests"/f
        assert sha(location.read_bytes())==digest
    assert len(ag["rows"])==10 and all(x["award"]==x["branch"] and x["recallViews"]==2*x["branch"] for x in ag["rows"])
    content=read(here/"content-089.json")
    assert content["archive"]==pin and all(sha((root/"tests"/n).read_bytes())==digest for n,digest in content["scripts"].items())
    options,letters=content["options"],content["letters"]
    assert options["engine"]==letters["engine"]==h and options["mainOptions"]==51
    assert len(options["routes"])==4 and all(len(r["decisions"])==24 and not r["calls"] for r in options["routes"])
    for i in range(24):
        assert {r["decisions"][i] for r in options["routes"]}==set(range({6:4,23:3}.get(i,2)))
    assert letters["replayBlocked"] and not letters["calls"] and len(letters["letters"])==6
    assert {r["thread"] for r in letters["letters"]}==set(range(6)) and all(r["xpGain"]==4 for r in letters["letters"])
    # Use the audited reader, never execute scripts supplied inside a private submission.
    trusted=here.parent/"field-089"
    kit=(root/"dist"/(stem+"-field-kit.zip")).read_bytes()
    assert sha(kit)=="3ea6632dcf1af0ba9a9d931bb57ae3b7c0e03f7500b295442b03b7f312d155fd"
    with zipfile.ZipFile(io.BytesIO(kit)) as z:
        for n in ["review.py","observations.py"]:
            assert z.read(n)==(trusted/n).read_bytes()
    f=json.loads(subprocess.check_output([sys.executable,"-I","-B",trusted/"review.py",field.resolve()]))
    assert f["engine"]==h and f["version"]=="0.8.9-preview"
    endurance=logs(log.read_bytes(),h,dt.datetime.now(dt.timezone.utc).timestamp()) if log else None
    pending={
        "R01":"two clean devices and removal records",
        "R02":"human campaign on a disconnected device and recording",
        "R03":"51 choices and 6 deliveries verified on 0.8.9. Repeat on the final candidate",
        "R04":"independent player observations and follow-up comparison",
        "R05":"system fault and recovery review on isolated hardware",
        "R06":"1080p frame trace and minimum hardware decision",
        "R07":"continuous 24-hour run, memory and cold-restart review",
        "R08":"visual, input and sound review on 12 display settings",
        "R09":"network evidence and billing review",
        "R10":"manual rights review, signing and deployment rehearsal",
        "R11":"unresolved reboot incidents and intermittent exits"}
    return dict(version=f["version"],archive=pin,engine=h,releaseApproved=False,unresolved=pending,
        field=f,endurance=endurance,archivedInterrupted=[dict(build=r["tag"],lastTick=r["last"]) for r in evidence("cold")["logs"]],
        checks=dict(mainOptions=options["mainOptions"],relationshipDeliveries=len(letters["letters"]),automatedJourneys=[dict(lang=r["lang"],events=r["events"],ending=r["ending"]) for r in evidence("journey")["runs"]],
                    outcomes=[r["ending"] for r in evidence("branches")["paths"]],syntheticHistories=len(ag["rows"]),
                    daysAfterConstruction=480,serviceAssignments=sum(r['assigned'] for r in buttons['runs']),fairsPerSeason=5,syntheticButtonRoutes=len(buttons["runs"]),offlineCampaigns=len(evidence("expeditions")),desktopStarts=update["desktopStarts"],portableCases=len(fresh["cases"])))
if __name__=="__main__":
    args=argparse.ArgumentParser()
    args.add_argument("--field",type=Path,default=here.parent/"field-089")
    args.add_argument("--log",type=Path)
    args.add_argument("--require-release",action="store_true")
    opts=args.parse_args()
    data=inspect(opts.field,opts.log)
    print(json.dumps(data,indent=2))
    if opts.require_release and not data["releaseApproved"]:raise SystemExit(2)
