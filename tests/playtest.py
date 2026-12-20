"""Aggregate a local anonymized playtest. A blank template contains no observations."""
import argparse, csv, re
from pathlib import Path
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
        assert row["independent"]=="1",f"{code} is not an independent player"
        for key in ("helped","guided","explained","alternative","continued"):
            assert row[key] in ("0","1"),f"{code} missing {key}"
        assert row["seconds"].isdigit() and int(row["seconds"])>0,f"{code} invalid duration"
        assert row["route"] in ("medicine","light","delegate","split","exit"),f"{code} invalid route"
        ref=row["evidence"].strip()
        assert ref and ref not in evidence,f"{code} needs a unique evidence reference"
        evidence.add(ref)
        if row["route"]=="exit":
            assert all(row[key]=="0" for key in ("continued","explained","alternative")),f"{code} exited before E07"
        seen+=1
        totals[0]+=int(row["seconds"])<=300 and row["helped"]=="0" and row["guided"]=="1"
        totals[1]+=row["route"]!="exit" and row["explained"]=="1" and row["alternative"]=="1"
        totals[2]+=row["route"]!="exit" and row["continued"]=="1"
    return {"observed":seen,"independentGuidance":totals[0],"consequenceAndAlternative":totals[1],"choseToContinue":totals[2],"thresholdsReached":seen==10 and all(n>=cut for n,cut in zip(totals,(8,7,6)))}
if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("input",type=Path,nargs="?",default=Path(__file__).resolve().parents[1]/"knowledge_base/playtest-template.csv")
    with parser.parse_args().input.open(encoding="utf-8-sig",newline="") as src:
        print(score(list(csv.DictReader(src))))

