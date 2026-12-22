"""Offline field review. Never records personal details or grants release approval."""
import csv,json,re,sys
from itertools import product
from pathlib import Path
if not __debug__:raise RuntimeError("Assertions required")
sys.path.insert(0,str(Path(__file__).resolve().parent))
from observations import observations,VERSION,ENGINE

SCREENS=("960x640","1280x720","1280x800","1920x1080")
CONFIGS=list(product(("zh-CN","en"), SCREENS, ("100%","125%","150%")))
IDS={f"P{i:02}" for i in range(1,11)}
BUILD=json.loads(Path(__file__).with_name("BUILD.json").read_bytes())
assert (BUILD["version"],BUILD["engine"])==(VERSION,ENGINE)

def read(folder,name,ids):
    with (folder/name).open(encoding="utf-8-sig",newline="") as f:
        data=csv.DictReader(f,strict=True)
        assert data.fieldnames==BUILD["columns"][name],name
        rows=list(data)
        key=data.fieldnames[0]
    assert all(None not in row and None not in row.values() for row in rows),name
    assert len(rows)==len(ids) and {r[key] for r in rows}==ids,name
    assert all(r["engine"]==ENGINE and r["archive"]==BUILD["archive"] for r in rows),name
    return rows

def number(x,zero=False):
    return bool(re.fullmatch(r"[0-9]{1,9}(?:\.[0-9]{1,6})?",x)) and (zero or float(x)>0)

def ref(s):
    return bool(re.fullmatch("[a-zA-Z0-9][a-zA-Z0-9_-]{0,47}",s))

def defects(folder,failed):
    name="defects.csv"
    with (folder/name).open(encoding="utf-8-sig",newline="") as f:
        data=csv.DictReader(f,strict=True)
        assert data.fieldnames==BUILD["columns"][name]
        items=list(data)
    seen=set()
    evidence=set()
    blockers=[]
    pending=[]
    cleared=[]
    for item in items:
        assert None not in item and None not in item.values()
        code=item["id"]
        assert re.fullmatch(r"SW-[0-9]{4,7}",code) and code not in seen
        seen.add(code)
        assert item["severity"] in ("P0","P1","P2","P3")
        assert item["state"] in ("OPEN","FIXED","RETESTED")
        assert item["case"] in {"A","B","LAB","GAME"}|IDS|{f"V{n:02}" for n in range(1,25)}
        assert all(ref(item[k]) for k in ("owner","evidence"))
        assert all(item[k].strip() for k in ("steps","expected","actual","impact","action"))
        assert item["engine"]==ENGINE and item["archive"]==BUILD["archive"]
        assert item["evidence"].lower() not in evidence
        evidence.add(item["evidence"].lower())
        if item["state"]=="RETESTED":
            assert item["retest_version"]==VERSION and ref(item["retest_evidence"])
            assert item["retest_evidence"].lower() not in evidence and code not in failed
            evidence.add(item["retest_evidence"].lower())
            cleared.append(code)
        else:
            assert not item["retest_version"] and not item["retest_evidence"]
            pending.append(code)
            if item["severity"] in ("P0","P1"):blockers.append(code)
    return dict(total=len(items),unlinkedFailures=sorted(failed-seen),pending=pending,reportedRetested=cleared,
                blocking=blockers,reviewedByOwner=False)

def review_rights(folder):
    source={row[0]:row for row in BUILD["rights"]}
    assert len(source)==len(BUILD["rights"]) and source
    rows=read(folder,"rights.csv",set(source))
    seen=set()
    holds=[]
    pending=0
    for row in rows:
        code=row["id"]
        assert list(row.values())[:8]==source[code],code
        result,owner,note=row["conclusion"],row["reviewer"],row["evidence"]
        if not any((result,owner,note)):
            pending+=1
            continue
        assert result in ("CHECKED","HOLD") and ref(owner) and ref(note) and note.lower() not in seen,code
        seen.add(note.lower())
        if result=="HOLD":holds.append(code)
    return dict(total=len(rows),pending=pending,reviewed=len(seen),holds=sorted(holds),authorityVerified=False)

def summarize(folder):
    score,by_id=observations(folder)
    devices=read(folder,"devices.csv",{"A","B"})
    display=read(folder,"display.csv",{f"V{i+1:02}" for i in range(len(CONFIGS))})
    sessions=read(folder,"sessions.csv",IDS)
    report=dict(version=VERSION,engine=ENGINE,archive=BUILD["archive"],observations=score,deviceRecords=0,
                displayRecords=0,completedSessions=0,failed=[],partial=[],missing=[],activeMinutes=[],
                inTargetDuration=0,releaseApproved=False,independenceVerified=False)
    valid_devices=set()
    failure_ids=set()
    evidence=set()
    for rows,start,stop,offset,target in [
        (devices,"standard_account","preserved_saves",1,"deviceRecords"),
        (display,"new_game","three_chapters",4,"displayRecords")]:
        for row in rows:
            cols=list(row)[:-2]
            code=row[cols[0]]
            if rows is display:
                assert tuple(row[k] for k in cols[1:4])==CONFIGS[int(code[1:])-1],code
            if not any(row[k] for k in cols[offset:]):
                report["missing"].append(code)
                continue
            flags=[row[k] for k in cols[cols.index(start):cols.index(stop)+1] if k!="network_record"]
            assert all(v in ("PASS","FAIL","") for v in flags),code
            token=row["evidence"].lower()
            if token:
                assert ref(token) and token not in evidence,code
                evidence.add(token)
            if "FAIL" in flags:
                report["failed"].append(code)
                if not ref(row["defect"]) or not token:report["partial"].append(code)
                failure_ids.add(row["defect"] or "missing-"+code)
                continue
            ok=not row["defect"] and all(row[k].strip() for k in cols if k!="defect")
            if rows is devices:
                times=("median_ms","p95_ms","p99_ms","worst_ms")
                ok=ok and row["resolution"]=="1920x1080" and all(ref(row[k]) for k in ("network_record","frame_trace"))
                ok=ok and all(number(row[k]) for k in ("ram_gb","start_ms","load_ms","speed8_response_ms",*times))
                if ok:
                    vals=[float(row[k]) for k in times]
                    ok=vals==sorted(vals)
                if ok:valid_devices.add(code)
            else:
                ok=ok and row["device"] in valid_devices
            if ok:report[target]+=1
            else: report["partial"].append(code)
    linked=set()
    for row in sessions:
        code=row["participant"]
        if not any(list(row.values())[1:-2]):
            report["missing"].append(code)
            continue
        obs=by_id.get(code)
        fields=["chapter1_minutes","chapter2_minutes","chapter3_minutes"]
        if (not obs or row["device"] not in valid_devices or row["start_version"]!=VERSION or row["seed"]!="741"
            or row["ending"] not in ("0","1","2") or row["exit_reason"] or obs["route"]=="exit"
            or obs["evidence"]!=row["evidence"] or not all(number(row[k]) for k in fields)
            or not all(number(row[k],True) for k in ("idle_minutes","interruptions_minutes"))):
            report["partial"].append(code)
            continue
        total=sum(float(row[k]) for k in fields)
        linked.add(code)
        report["inTargetDuration"]+=int(240<=total<=360)
        report["completedSessions"]+=1
        report["activeMinutes"].append(round(total,2))
    report["defects"]=defects(folder,failure_ids)
    report["rights"]=review_rights(folder)
    report["withoutCompletedJourney"]=sorted(set(by_id)-linked)
    return report

if __name__=="__main__":
    print(json.dumps(summarize(Path(__file__).parent),indent=2))
