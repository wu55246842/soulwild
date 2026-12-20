"""Validate real-engine restart, both UI runs and paired survey outcomes."""
from pathlib import Path
import hashlib,json
from policy.survey import summarize
root=Path(__file__).resolve().parents[1]
def read(name):
    return json.loads((root/"knowledge_base"/("preview-"+name+".json")).read_bytes())
def sha(script):
    return hashlib.sha256((root/"tests"/script).read_bytes()).hexdigest()
def check():
    inv=read("inventory")
    s=read("survey-resume")
    ui=read("journey")
    assert inv["engine"]==s["engine"]==ui["engine"]
    assert s["script"]==sha("survey_resume.py")
    assert s["migration"]==[9,11] and s["oldWriteBlocked"] and s["previous"]=="5451c8005918e176a3e07e78be2dfe5e5fe6549fe126b72471d918854490999f"
    assert s["refused"]==13 and s["calls"]==0
    assert s["faults"]==["SurveyPolicy","Scout","RestorePrint","RestorePrint"]
    d=s["depart"]
    assert not d["automatic"] and d["lamp"] and d["saved"]==10 and d["priority"]==2
    assert d["tick"]<s["checkpoint"]<s["via"]<s["arrived"]==d["expected"]
    assert s["solved"]["solved"] and s["solved"]["revision"]==11
    assert [x-y for x,y in zip(s["new"],s["old"])]==[1,1,3]
    assert [r["lang"] for r in ui["runs"]]==["zh","en"]
    for r in ui["runs"]:
        assert [e["event"] for e in r["tactics"]]==[17,23]
        for e in r["tactics"]:
            assert e["hits"]==0 and e["won"]==(r["lang"]=="zh")
            if e["won"]:
                assert e["bonus"] and e["reward"]==7 and len(e["actions"])==21
            else:
                assert e["actions"][-1]==10 and not e["reward"]
        assert len(r["prints"])==6 and r["strategyChanges"]==2 and not r["apiCalls"]
        for i,p in enumerate(r["prints"]):
            assert p==dict(id=i,gear=["rope","lamp","armor"][i%3],hints=int(r["lang"]=="en"),
                           checks=1+int(i==0),ink=[9,13,22,16,34,29][i],size=5+i//2)
    data=read("dispatch")
    assert data["base"]==inv["source"]
    assert data["scripts"]=={p:sha("policy/"+p) for p in ["survey.py","survey.rs"]}
    table=summarize(data["rows"])
    assert table==data["summary"]
    assert all(g["missions"]==g["exact"]==432 and not g["wrongSide"] for g in table.values())
    assert all(g["endings"]==[48,12,12] and g["rescues"]==216 for g in table.values())
    assert all(x["cost"]==(8 if x["arm"]>=5 else 0) for x in data["rows"])
    late=[table[str(i)]["late"] for i in range(9)]
    assert late==[96,37,30,37,31,37,29,37,30]
    from policy.maneuvers import summary
    tested=read("tactics")
    assert tested["source"]==inv["source"] and tested["summary"]==summary(tested["rows"])
    assert tested["scripts"]=={Path(p).name:sha(p) for p in ("policy/maneuvers.rs","policy/maneuvers.py","route_tactics.cjs")}
    tactical=read("tactics-resume")
    assert tactical["engine"]==inv["engine"] and tactical["previous"]=="503a984d1b82be7fce10b4e0744e24f6bb719330eb9f34c866374ad0f0deafd0"
    assert tactical["script"]==sha("tactics_resume.py")
    assert tactical["migration"]==[10,11] and tactical["oldWriteBlocked"] and tactical["interruptions"]==2
    assert not tactical["calls"] and tactical["refused"]>=40 and len(tactical["faults"])==6
    assert [x["event"] for x in tactical["wins"]]==[17,23]
    assert all(x["delta"]==[7,2] and x["resumed"]==4 for x in tactical["wins"])
    return dict(campaigns=len(data["rows"]),dispatches=sum(x["missions"] for x in table.values()),
                tactics=tactical["wins"],tacticRefused=tactical["refused"],tacticWriteFaults=6,boards=tested["summary"],
                late=late,restorations=12,rejected=s["refused"],manualStepsSaved=d["saved"])
if __name__=="__main__":print(check())
