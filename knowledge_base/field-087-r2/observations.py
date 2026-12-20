"""Aggregate a local anonymized playtest. A blank template contains no observations."""
import csv, re, json
from pathlib import Path
VERSION="0.8.7-preview.r2"
ENGINE="10ebbc0c9372d94fbf8140229fbbf428d5431651dc3e4a02945a929877b845f4"
HEADER="participant,independent,seconds,helped,guided,explained,alternative,continued,route,evidence,notes,version,engine".split(",")
def score(rows):
    assert len(rows)==10,"Expected ten participant slots"
    ids=set()
    evidence=set()
    totals=[0,0,0]
    seen=0
    for row in rows:
        code=row["participant"]
        assert re.fullmatch("P(0[1-9]|10)",code) and code not in ids,"Missing or duplicate participant"
        ids.add(code)
        if not any(value for k,value in row.items() if k!="participant"): continue
        assert row["version"]==VERSION and row["engine"]==ENGINE,f"{code} belongs to another build"
        assert row["independent"]=="1",f"{code} is not an independent player"
        for key in ("helped","guided","explained","alternative","continued"):
            assert row[key] in ("0","1"),f"{code} missing {key}"
        assert re.fullmatch("[1-9][0-9]*",row["seconds"]),f"{code} invalid duration"
        assert row["route"] in ("medicine","light","delegate","split","exit"),f"{code} invalid route"
        ref=row["evidence"].lower()
        assert re.fullmatch("[a-z0-9][a-z0-9_-]{0,47}",ref) and ref not in evidence,f"{code} needs a unique evidence reference"
        evidence.add(ref)
        if row["route"]=="exit":
            assert all(row[key]=="0" for key in ("continued","explained","alternative")),f"{code} exited before E07"
        seen+=1
        totals[0]+=int(row["seconds"])<=300 and row["helped"]=="0" and row["guided"]=="1"
        totals[1]+=row["route"]!="exit" and row["explained"]=="1" and row["alternative"]=="1"
        totals[2]+=row["route"]!="exit" and row["continued"]=="1"
    return {"observed":seen,"independentGuidance":totals[0],"consequenceAndAlternative":totals[1],"choseToContinue":totals[2],"thresholdsReached":seen==10 and all(n>=cut for n,cut in zip(totals,(8,7,6)))}
def observations(folder):
    if not __debug__:raise SystemExit("Run without -O")
    with (folder/"playtest-template.csv").open(encoding="utf-8-sig",newline="") as src:
        data=csv.DictReader(src)
        assert data.fieldnames==HEADER,"Unexpected observation sheet"
        rows=list(data)
    assert all(None not in row and None not in row.values() for row in rows),"Invalid CSV"
    return score(rows),{row["participant"]:row for row in rows if row["independent"]=="1"}
if __name__=="__main__":
    print(json.dumps(observations(Path(__file__).parent)[0],indent=2))

