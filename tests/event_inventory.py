"""Count playable event definitions, once each. Only use shipped labels and measured runs."""
import ast,json,re,sys
from package_audit import root,version
if not __debug__:raise RuntimeError("Enable assertions")

def section(text,start,stop):
    return text.split(start,1)[1].split(stop,1)[0]
def rules(module,name):
    src=(root/f"src/{module}.rs").read_text(encoding="utf8")
    raw=section(src.split(f"const {name}:",1)[1]," = [","\n];")
    arr=ast.literal_eval("["+re.sub("//[^\n]*","",raw)+"]")
    assert len(set(map(str,arr)))==len(arr),(module,name)
    return arr
def pairs(text):
    return re.findall(r'L\("([^"]+)","([^"]+)"\)',text)
def load_data(m):
    ui=(root/"ui/voyage.js").read_text(encoding="utf8")
    runs=[*m["runs"],m["extended"],m["generations"]]
    assert len(runs)==11
    def sums(rows):
        return [sum(a) for a in zip(*rows,strict=True)]
    def table(labels,plans,frequency,expected):
        assert len(labels)==len(plans)==len(frequency)==expected
        assert all(isinstance(n,int) and n>0 for n in frequency)
        return [dict(zh=zh,en=en,rule=plan,observations=n) for (zh,en),plan,n in zip(labels,plans,frequency)]
    # One full 12-offer cycle permutes all work types. Ignore partial cycles.
    req=(root/"src/requests.rs").read_text(encoding="utf8")
    assert "self.requests.serial % 12" in req and "self.requests.serial / 12" in req
    assert "phase * [1, 5, 7, 11][(cycle % 4) as usize] + cycle % 12" in req
    for offset in range(12):
        for step in (1,5,7,11):
            assert len({(i*step+offset)%12 for i in range(12)})==12
    cycles=sum(r["posted"]//12 for r in runs)
    names=pairs(section(ui,"function requestBook(){\n    const titles=[","];"))
    goals=json.loads("["+section(req,"const TARGET: [u32; 12] = [","];")+"]")
    needs=[[a,b,g] for (a,b),g in zip(rules("requests","NEED"),goals,strict=True)]
    qty,goals_ui=section(ui,"const quantities=[","];\n    return {titles,work,quantities,targets}").split("],targets=[")
    assert [g for _,_,g in needs]==json.loads("["+goals_ui+"]")
    assert [v for _,v,_ in needs]==json.loads("["+qty+"]")
    assert all(t==i%4 for i,(t,_,_) in enumerate(needs))
    work=table(names,needs,[cycles]*12,12)
    mail=section(ui,"function harborLetters(){","function islandCouncil(")
    headings=[pairs(line)[0] for line in mail.splitlines() if line.strip().startswith("[L(")]
    letters=table(headings,rules("dispatch","CASES"),sums(r["topics"] for r in runs),16)
    forum=section(ui,"function forumStories(){","function harborLetters(){")
    en,zh=section(forum,"return en?[","\n  ];").split("]:[")
    titles=[(z[0],e[0]) for z,e in zip(json.loads("["+zh+"]"),json.loads("["+en+"]"),strict=True)]
    motions=table(titles,rules("forum","PLANS"),sums(r["forum"]["offered"] for r in runs),24)
    posts=m["localNews"]["realMarketsWithSurveyAndBudgetFixture"]
    assert len(posts)==3
    book=json.loads("["+section(ui,"const petitionBook=[","\n];")+"]")
    petitions=table([x[:2] for x in book],rules("petitions","TERMS"),sums(r["offered"] for r in posts),28)
    en,zh=section(ui,"const disasterName=k=>(en?",")[k]").split(":")
    names=list(zip(json.loads(zh),json.loads(en),strict=True))
    names+=pairs(section(ui,"const title=i=>i===4?",":disasterName(i)"))
    disasters=table(names,[list(x) for x in rules("hazards","DAMAGE")],sums(r["incidents"]["events"] for r in runs),5)
    book=json.loads("["+section(ui,"const findBook=[","\n];")+"]")
    plans=rules("finds","RULES")
    assert [b["terms"] for b in m["returnBranches"]]==plans
    assert all(len({row[j] for row in book})==21 for j in range(6))
    finds=table([x[:2] for x in book],plans,[1 for b in m["returnBranches"]],21)
    book=json.loads("["+section(ui,"const billBook=[","\n];")+"]")
    assert all(len({row[j] for row in book})==25 for j in range(6))
    bills=table([x[:2] for x in book],rules("waybills","PLANS"),sums(r["offered"] for r in m["freightForks"]),25)
    book=json.loads("["+section(ui,"const questionBook=[","\n];")+"]")
    cases=rules("questions","SCENES")
    assert len({(k,d) for k,d,_,_ in cases})==24 and all(a!=b for _,_,a,b in cases)
    assert all(len({row[i] for row in book})==24 for i in range(4))
    questions=table([x[:2] for x in book],cases,sums(r["questions"]["offered"] for r in runs),24)
    assert m["neighborForks"][-1]["different"]==[1]*24
    book=json.loads("["+section(ui,"const envoyBook=[","\n];")+"]")
    terms=rules("envoys","TERMS")
    assert len({(x[0],x[1]) for x in terms})==24
    assert all(len({row[j] for row in book})==24 for j in range(8))
    assert terms==[x["terms"] for x in m["envoyForks"][-1]["samples"]]
    missions=table([x[:2] for x in book],terms,sums(b["offered"] for b in m["envoyForks"]),24)
    book=json.loads("["+section(ui,"const pupilBook=[","\n];")+"]")
    tracks=rules("pupils","TRACKS")
    assert all(len({row[j] for row in book})==24 for j in range(4))
    assert tracks==[x["rule"] for x in m["schoolForks"][-1]["samples"]]
    assert len({(a,b) for a,b,_ in tracks})==24
    pupils=table([x[:2] for x in book],tracks,sums(b["offered"] for b in m["schoolForks"]),24)
    book=json.loads("["+section(ui,"const rangerBook=[","\n];")+"]")
    sites=rules("rangers","SITES")
    assert all(len({row[i] for row in book})==24 for i in range(4))
    assert sites==[x["rule"] for x in m["rangerForks"][-1]["samples"]]
    assert {(season,kind) for season,kind,*_ in sites}=={(s,k) for s in range(4) for k in range(1,7)}
    patrols=table([x[:2] for x in book],sites,sums(b["offered"] for b in m["rangerForks"]),24)
    book=json.loads("["+section(ui,"const signalBook=[","\n];")+"]")
    moves=rules("signals","MOVES")
    assert all(len({row[j] for row in book})==25 for j in range(4))
    assert moves==[x["rule"] for x in m["counterForks"][-1]["samples"]]
    signals=table([x[:2] for x in book],moves,sums(b["seen"] for b in m["counterForks"]),25)
    letters_after=json.loads("["+section(ui,"const echoBook=[","\n];")+"]")
    visits=rules("echoes","RETURNS")
    assert all(len({row[j] for row in letters_after})==51 for j in range(4))
    assert visits==[x["rule"] for x in m["echoSamples"]]
    assert len({tuple(r[:2]) for r in visits})==51 and len({tuple(r[2:]) for r in visits})==51
    after=table([x[:2] for x in letters_after],visits,[sum(x["topics"].count(i) for x in m["echoRoutes"]) for i in range(51)],51)
    categories={"echoes":after,"boss":signals,"patrol":patrols,"school":pupils,"envoys":missions,"neighbors":questions,"freight":bills,"finds":finds,"work":work,"letters":letters,"forum":motions,"posts":petitions,"hazards":disasters}
    items=[x for group in categories.values() for x in group]
    for lang in ("zh","en"):
        labels=[a[lang].casefold().strip() for a in items]
        duplicates={s for s in labels if labels.count(s)>1}
        assert all(labels) and not duplicates,(lang,duplicates)
        assert all(bool(re.search("[一-鿿]",s))==(lang=="zh") for s in labels)
    return dict(source=m["source"],target=300,distinct=len(items),workCountsAreLowerBounds=True,
                echoesFromFourRoutesWithSupplyFixtureAndSeparateWitnessRuns=True,bossTellsForkedFromLiveRaids=True,patrolsForkedFromNaturalHabitats=True,schoolForksFollowedToAdulthood=True,envoysForkedFromLiveOffers=True,freightTrialsForkedFromPublicOffers=True,postSurveysAndBudgetPreloaded=True,returnVisitsForkedWithSuppliesGoldAndPortCapacityFixture=True,groups=categories)

def verify():
    tag=version.replace(".","").lstrip("0")
    folder=root/"knowledge_base/qa"
    data=load_data(json.loads((folder/f"rc{tag}-matrix.json").read_bytes()))
    dst=folder/f"rc{tag}-events.json"
    if "--record" in sys.argv:dst.write_bytes((json.dumps(data,indent=2,ensure_ascii=False)+"\n").encode("utf8"))
    else:assert data==json.loads(dst.read_bytes())
    print("PASS",data["distinct"],"event definitions covered",{k:len(v) for k,v in data["groups"].items()})

if __name__=="__main__":verify()
