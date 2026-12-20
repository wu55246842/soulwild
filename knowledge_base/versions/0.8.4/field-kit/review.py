"""Offline evidence inventory. This never writes data and cannot approve a release."""
import argparse,csv,json,math
from pathlib import Path
from itertools import product

def read(folder,name,identifiers):
    with (folder/name).open(encoding="utf-8-sig",newline="") as f:
        data=csv.DictReader(f)
        assert data.fieldnames and len(set(data.fieldnames))==len(data.fieldnames),name
        rows=list(data)
    assert all(None not in r and None not in r.values() for r in rows),name
    assert len(rows)==len(identifiers) and {r[data.fieldnames[0]] for r in rows}==identifiers,name
    return rows

def valid(v,zero=False):
    try:n=float(v)
    except ValueError:return False
    return math.isfinite(n) and (n>=0 if zero else n>0)

def summarize(folder):
    devices=read(folder,"devices.csv",{"A","B"})
    display=read(folder,"display.csv",{f"V{i:02}" for i in range(1,13)})
    sessions=read(folder,"sessions.csv",{f"P{i:02}" for i in range(1,11)})
    assert {(x["language"],x["screen"],x["text_size"]) for x in display}==set(product(
        ("zh-CN","en"),("1280x720","1920x1080"),("100%","125%","150%")))
    report={"deviceRecords":0,"displayRecords":0,"completedSessions":0,"failed":[],"partial":[],
            "missing":[],"activeMinutes":[],"releaseApproved":False}
    for rows,start,stop,offset,target in [
        (devices,"standard_account","preserved_saves",1,"deviceRecords"),
        (display,"new_game","three_chapters",4,"displayRecords")]:
        for row in rows:
            columns=list(row)
            code=row[columns[0]]
            flags=[row[k] for k in columns[columns.index(start):columns.index(stop)+1] if k!="network_record"]
            assert all(v in ("PASS","FAIL","") for v in flags),code
            if not any(list(row.values())[offset:]):
                report["missing"].append(code)
                continue
            if "FAIL" in flags:
                report["failed"].append(code)
                if not row["defect"] or not row["evidence"]:report["partial"].append(code)
                continue
            ok=all(str(v).strip() for k,v in row.items() if k!="defect")
            if rows is devices:
                ok=ok and all(valid(row[k]) for k in ("ram_gb","start_ms","load_ms","speed8_response_ms",
                    "median_ms","p95_ms","p99_ms","worst_ms"))
                if ok:
                    times=[float(row[k]) for k in ("median_ms","p95_ms","p99_ms","worst_ms")]
                    ok=times==sorted(times)
            else:ok=ok and row["device"] in ("A","B")
            if ok:report[target]+=1
            else:report["partial"].append(code)
    for row in sessions:
        code=row["participant"]
        if not any(list(row.values())[1:]):
            report["missing"].append(code)
            continue
        fields=["chapter1_minutes","chapter2_minutes","chapter3_minutes"]
        if (row["device"] not in ("A","B") or not row["start_version"] or not row["seed"].isdigit()
            or not row["ending"] or not row["evidence"] or not all(valid(row[k]) for k in fields)
            or not all(valid(row[k],True) for k in ("idle_minutes","interruptions_minutes"))):
            report["partial"].append(code)
            continue
        report["completedSessions"]+=1
        report["activeMinutes"].append(round(sum(float(row[k]) for k in fields),2))
    return report

if __name__=="__main__":
    if not __debug__:raise SystemExit("Run without -O")
    parser=argparse.ArgumentParser()
    parser.add_argument("folder",nargs="?",type=Path,default=Path(__file__).parent)
    print(json.dumps(summarize(parser.parse_args().folder),indent=2))
