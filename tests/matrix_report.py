"""Validate release matrix output before updating the public evidence."""
import csv,hashlib,json,re,sys
from pathlib import Path

if not __debug__:raise RuntimeError("Enable assertions")
root=Path(__file__).resolve().parents[1]
def rows(path):
    log=path.read_text(encoding="utf-8-sig")
    assert "test result: ok." in log
    return [json.loads(line.split("MATRIX ",1)[1]) for line in log.splitlines() if "MATRIX {" in line]

def campaign_checks(log):
    [career]=[json.loads(x.split("CAREER ",1)[1]) for x in log.splitlines() if "CAREER {" in x]
    assert (career["seed"],career["difficulty"])==(741,1)
    assert career["acceptedWills"]>0 and min(career["marketUnits"][1::2])>0
    assert 0<career["surveyTick"]<career["reloadedAt"]
    first=career["firstObserved"]
    assert all(0<t<=career["reloadedAt"] for t in first.values())
    assert {"NINE_BEACONS","REOPEN","MASTERWORK","BUILDER","HEIR","EMBASSY","FIELD_MEDIC","THREE_DEPTHS"}<=set(first)
    assert "NEW_SEASON" in career["secondSeason"] and "RUBBING" in career["manualSurvey"]
    long=rows(root/"target/distance12.log")
    assert len(long)==3 and {(r["seed"],r["difficulty"],r["policy"]) for r in long}=={
        (741,1,"planner"),(19,2,"random"),(49283,0,"observe")}
    paths={"career":sorted(first),"manual":career["manualSurvey"],"legacy":career["secondSeason"]}
    for row in long:
        assert row["days"]==9600 and row["restarts"]==640
        assert row["maxSave"]<6000000 and row["archived"]>=32000 and row["history"]<3200
        assert row["hungryPortDays"]<=row["days"]//10 and row["deliveries"]>=30000
        assert row["actions"]>0 if row["policy"]!="observe" else row["actions"]==0
        samples=row["campaign"]
        assert [r["day"] for r in samples]==list(range(300,9601,300))
        assert all(500<=r["active"]<=600 and 0<r["bytes"]<=row["maxSave"] and 0<=r["gold"]<=960 for r in samples)
        assert all(a["delivered"]<b["delivered"] and a["archived"]<=b["archived"] for a,b in zip(samples,samples[1:]))
        assert tuple(samples[-1][k] for k in ("active","archived","delivered"))==(row["alive"],row["archived"],row["deliveries"])
        paths[row["policy"]]=row["awards"]
    with (root/"desktop/achievements/catalog.csv").open(encoding="utf-8-sig",newline="") as f:
        ids=[r["api_name"] for r in csv.DictReader(f)]
    assert len(ids)==len(set(ids))==40
    earned=set().union(*paths.values())
    assert earned==set(ids),sorted(earned^set(ids))
    return long,career,{k:[p for p,v in paths.items() if k in v] for k in ids}

def report():
    matrix=rows(root/"target/rc12-release.log")
    expected={(s,p) for s in (741,19,49283) for p in ("observe","random","planner")}
    assert len(matrix)==9 and {(r["seed"],r["policy"]) for r in matrix}==expected
    for row in matrix:
        assert row["days"]==180 and row["restarts"]==12
        assert 500<=row["peak"]<=600 and row["peak"]>=row["alive"]>=500
        assert row["deliveries"]>=150 and row["hungryPortDays"]<=18 and row["exposedPortDays"]<=18
        assert row["completed"]<=row["posted"] and row["dayP95Us"]>0
        assert all(name in row["awards"] for name in ("LANDFALL","LONG_TIDE","TRADE_WINDS"))
        assert 0<row["maxSave"]<6000000 and re.fullmatch("[0-9a-f]{16}",row["fingerprint"])
        if row["policy"]=="observe":assert row["actions"]==row["completed"]==row["shops"]==row["shifts"]==0
        else:assert row["actions"]>0 and row["completed"]>0 and 0<row["shops"]<=30 and 0<row["shifts"]<=row["wages"]<=2*row["shifts"]
    [endurance]=rows(root/"target/endure12.log")
    assert endurance["days"]==540 and endurance["restarts"]==36 and endurance["alive"]>=500
    assert endurance["hungryPortDays"]<=54 and endurance["maxSave"]<6000000
    [generations]=rows(root/"target/era1800.log")
    assert generations["days"]==1800 and generations["restarts"]==120 and generations["alive"]>=500
    assert generations["archived"]>=3200 and generations["history"]<3200 and generations["maxSave"]<6000000
    assert generations["hungryPortDays"]<=180 and "THREE_GENERATIONS" in generations["awards"]
    for row in [endurance,generations]:assert 0<row["shops"]<=30 and 0<row["shifts"]<=row["wages"]<=2*row["shifts"]
    for row in [*matrix,endurance,generations]:
        bag=row["satchel"]
        if row["policy"]=="observe":assert bag is None
        elif bag is not None:
            assert len(bag["made"])==len(bag["used"])==30
            assert all(0<=m-u<=3 for m,u in zip(bag["made"],bag["used"]))
            assert 0<sum(bag["made"])<=bag["revision"]
        book=row["signals"]
        assert 0<book["serial"]==sum(book["seen"])<=row["days"]//2
        assert len(book["seen"])==len(book["resolved"])==25
        assert all(len(a)==3 and sum(a)<=b for a,b in zip(book["resolved"],book["seen"]))
        assert sum(map(sum,book["resolved"]))>0
        if row["policy"]=="observe":assert not any(sum(a[1:]) for a in book["resolved"])
        patrol=row["rangers"]
        assert len(patrol["offered"])==len(patrol["settled"])==24
        assert 0<patrol["serial"]==sum(patrol["offered"])<=row["days"]//3
        assert all(sum(a)<=n for a,n in zip(patrol["settled"],patrol["offered"]))
        if row["policy"]=="observe":assert not sum(map(sum,patrol["settled"]))
        else:assert sum(map(sum,patrol["settled"]))>0
        school=row["schoolhouse"]
        assert len(school["enrolled"])==len(school["offered"])==24
        assert school["serial"]==sum(school["offered"])>0 and school["last"]<=row["days"]
        assert all(sum(pay)<=offers for pay,offers in zip(school["enrolled"],school["offered"]))
        paid=sum(map(sum,school["enrolled"]))
        assert 0<=school["placed"]<=school["graduated"]<=paid
        if row["policy"]=="observe":assert not paid
        else:assert paid>0 and school["graduated"]>0
        missions=row["missions"]
        assert len(missions["offered"])==len(missions["settled"])==24
        assert sum(missions["offered"])==missions["serial"]>0
        paid=sum(sum(x) for x in missions["settled"])
        assert all(sum(a)<=n for a,n in zip(missions["settled"],missions["offered"]))
        assert paid+missions["lapsed"]+sum(bool(x) for x in missions["active"])==missions["serial"]
        assert (paid==0)==(row["policy"]=="observe")
        dialog=row["questions"]
        assert len(dialog["offered"])==24 and sum(dialog["offered"])==dialog["serial"]>0
        assert 4*dialog["serial"]+2<=row["days"]
        assert len(dialog["answers"])==2 and sum(dialog["answers"])<=dialog["serial"]
        if row["policy"]=="observe":assert sum(dialog["answers"])==0
        else:assert sum(dialog["answers"])>0
        forum=row["forum"]
        assert len(forum["offered"])==24 and sum(forum["offered"])==forum["serial"]>0
        votes=sum(forum["funded"])
        assert votes<=forum["serial"] and 3*votes<=forum["spent"]<=6*votes
        if row["policy"]=="observe":assert not votes
        else:assert votes>0
        history=row["incidents"]
        assert len(history["events"])==5 and sum(history["events"][:4])>0
        assert 0<=history["protected"]<=sum(history["events"][:4])<=row["days"]
        assert 0<=history["deployments"]<=row["reserve"]["released"]
        assert 0<=sum(history["avoided"])<=11*sum(history["events"])
        store=row["reserve"]
        count=store["sites"]
        assert len(store["types"])==count and 0<=count<=40
        assert sum(pair[1] for pair in store["types"])==store["released"]
        assert all(0<=site<32 and 0<=used<=row["days"] for site,used in store["types"])
        assert 0<=store["made"]+store["gifts"]-store["released"]<=4*count
        if row["policy"]=="observe":assert count==store["made"]==store["released"]==store["gifts"]==0
        else:assert count>0 and store["made"]>0 and store["released"]>0
        if row["policy"]=="observe":assert row["pieces"]==0
        else:assert 0<row["pieces"]<=25
        replies=row["funded"]+row["supplied"]
        assert len(row["topics"])==16 and sum(row["topics"])==row["letters"]==row["days"]//6
        assert 0<=store["gifts"]<=row["fallbacks"]<=replies
        assert row["letters"]-replies-row["declined"]-row["lapsed"] in (0,1)
        if row["policy"]=="observe":assert replies==row["declined"]==0
        else:assert replies>0
        assert 0<=row["carrierPay"]<=row["wages"]
        if row["policy"]=="planner":assert row["carrierPay"]>0
    perf=json.loads((root/"target/rc12-ui.json").read_text())
    assert perf["cloudCalls"]==0 and perf["calls"]>=40 and perf["alive"]>=500
    assert perf["edgeHeadless1080"]["frames"]>=150 and perf["edgeHeadless1080"]["steps"]>0
    assert perf["edgeHeadless1080"]["unchanged"]>=3
    inputs=perf["edgeHeadless1080"]["inputs"]
    assert len(inputs)==20
    for n in range(0,20,5):
        up,*moves,stop=inputs[n:n+5]
        assert (up["type"],up["speed"],up["target"])==("speed",0,8)
        assert (stop["type"],stop["speed"],stop["target"])==("speed",8,0)
        assert all(r["type"]=="traveler" and r["speed"]==8 for r in moves)
        assert [r["target"] for r in moves]==[1,2,0]
        assert moves[0]["tick"]>up["after"]
        for receipt in (up,stop):
            assert 0<=receipt["buttonMs"]<=receipt["elapsedMs"] and receipt["saveMs"]>0
    assert all(r["trusted"] and 0<=r["elapsedMs"] and r["after"]>=r["tick"] for r in inputs)
    assert all(a["after"]<=b["tick"] for a,b in zip(inputs,inputs[1:]))
    assert perf["segments"]["calls"]==40 and perf["segments"]["bytes"]>100000
    for phase in ("lock","prepare","serialize","transport","pythonParse","total"):
        timing=perf["segments"]["milliseconds"][phase]
        assert 0<=timing["median"]<=timing["p95"]
    log=(root/"target/rc12-release.log").read_text(encoding="utf-8-sig")
    assert all(row["schoolhouse"]["placed"]>0 for row in matrix if row["policy"]=="planner")
    pupils=[json.loads(x.split("PUPILS ",1)[1]) for x in log.splitlines() if "PUPILS {" in x]
    assert [b["seed"] for b in pupils]==[741,19,49283]
    for b in pupils:
        assert b["days"]==180 and len(b["offered"])==len(b["samples"])==24 and sum(b["offered"])<=60
    for i,sample in enumerate(pupils[-1]["samples"]):
        o=sample["offer"]
        family,age,other=sample["rule"]
        assert family==i//6 and o["topic"]==i and age<=o["age"]<=age+1<=17 and other//6!=family
        assert sample["paths"]==[dict(craft=n,job=n//6,bonus=min(8,18-o["age"]),fee=j+2) for j,n in enumerate([i,other])]
    paired=[json.loads(x.split("PAIRED ",1)[1]) for x in log.splitlines() if "PAIRED {" in x]
    assert [x["seed"] for x in paired]==[741,19,49283,1303,8177,6119]
    for x in paired:
        a,b=x["pair"]
        assert x["days"]==360 and not a["patrol"] and b["patrol"] and a["paid"]==0<b["paid"]<=120
        for r in x["pair"]:assert 0<=r["placed"]<=r["graduated"]<=120 and r["hungryPortDays"]<=36 and r["deliveries"]>=300
    networks=[json.loads(x.split("NETWORK ",1)[1]) for x in log.splitlines() if "NETWORK {" in x]
    assert [(x["seed"],x["ending"]) for x in networks]==[(741,0),(19,2),(49283,1)]
    for city in networks:
        orders=city["orders"]
        sites=city["book"]["sites"]
        assert len(sites)==len(orders)==city["book"]["revision"]==5 and {k for k,*_ in orders}==set(range(5))
        assert orders[0][1]==city["ending"] and city["book"]["heir"] is None
        assert [sum(x["uses"] for x in sites if x["kind"]==n) for n in range(3)]==city["uses"] and min(city["uses"])>0
        earliest=0
        for k,n,t,stock in orders:
            x=sites[k]
            assert not x["inherited"] and t>=earliest and x["kind"]==n and x["started"]==t
            w,o,g,d=[[4,2,2,2],[3,1,3,3],[2,3,2,3]][n]
            fee=g+2*(n!=city["ending"])
            assert x["paid"]==[w,o,fee] and stock[0]>=w+5 and stock[1]>=o+4 and stock[2]>=fee
            earliest=x["opened"]
            assert x["work"]==d and t+d*360<=earliest<=city["tick"]
            if x["uses"]:assert earliest<x["last"]<=city["tick"]
            if n==1:assert x["uses"]<=x["amount"]+x["health"]<=x["uses"]*6
            else:assert x["amount"]==x["uses"] and not x["health"]
    echoes=[json.loads(x.split("ECHOES ",1)[1]) for x in log.splitlines() if "ECHOES {" in x]
    assert [(a["route"],a["seed"]) for a in echoes]==list(enumerate([741,19,49283,881]))
    echo_cases=samples=echoes[-1]["samples"]
    assert len(samples)==51 and all(len(x["topics"])==24 for x in echoes)
    for i,a in enumerate(samples):
        event,choice,k,who,item,qty,task,count,trust=a["rule"]
        r=a["visit"]
        assert r["topic"]==i and r["status"]==3 and a["shipped"]==qty
        assert len(r["actions"])==count and 0<=r["trust"]<=trust
        assert r["started"]<=r["accepted"]<r["actions"][0][0]<=r["end"]<r["started"]+2160
        assert r["end"]==r["actions"][-1][0] and any(x["seed"]==a["seed"] and x["topics"][event-1]==i for x in echoes)
    for x in echoes:
        assert [samples[i]["rule"][0] for i in x["topics"]]==list(range(1,25))
        del x["samples"]
    duels=[json.loads(x.split("COUNTERPAIRS ",1)[1]) for x in log.splitlines() if "COUNTERPAIRS {" in x]
    assert [(a["seed"],a["difficulty"]) for a in duels]==[(741,1),(19,2),(49283,0)]
    contests=[(n,p) for x in duels for n,p in x["contests"]]
    assert {n for n,_ in contests}==set(range(25))
    for n,paths in contests:
        assert len(paths)==3
        for won,hp,ticks in paths:
            assert isinstance(won,bool) and len(hp)==3 and all(0<=h<=100 for h in hp) and 0<ticks<=1080
    for i in (1,2):
        assert any(paths[i][0] and not paths[3-i][0] for _,paths in contests)
    counters=[json.loads(x.split("COUNTERS ",1)[1]) for x in log.splitlines() if "COUNTERS {" in x]
    assert [b["seed"] for b in counters]==[741,19,49283]
    for b in counters:
        assert b["days"]==210 and len(b["seen"])==len(b["samples"])==25
        assert all(n>=sum(a) for n,a in zip(b["seen"],b["resolved"],strict=True))
    for x,b in zip(duels,counters):
        assert [[n for n,_ in x["contests"]].count(i) for i in range(25)]==b["seen"]
    for i,s in enumerate(counters[-1]["samples"]):
        turn,armor,hit,drain,heal,strike,risk,guard,rest=s["rule"]
        a,b,c=s["paths"]
        assert turn in (2,3) and [x["choice"] for x in s["paths"]]==[0,1,2]
        assert len({(x["topic"],x["id"],x["day"]) for x in s["paths"]})==1 and a["topic"]==i
        assert b["damage"]>c["damage"] and b["harm"]>c["harm"] and b["healed"]==b["drain"]==0
        assert a["drain"]<=3*drain and c["drain"]<=3*rest and max(a["healed"],c["healed"])<=heal
    patrols=[json.loads(x.split("RANGERS ",1)[1]) for x in log.splitlines() if "RANGERS {" in x]
    assert [b["seed"] for b in patrols]==[741,19,49283]
    for b in patrols:
        assert b["days"]==180 and len(b["offered"])==len(b["samples"])==24 and 0<sum(b["offered"])<=60
    for i,sample in enumerate(patrols[-1]["samples"]):
        season,kind,limit,item,qty,gain,fee,res,duration,mode=sample["rule"]
        a,b=sample["paths"]
        r=a["report"]
        assert r==b["report"] and r["topic"]==i and season==r["calendar"]%8//2
        assert a["choice"]==0 and b["choice"]==1 and b["before"]==b["after"]==b["target"]==0
        assert 2<=duration<=4 and mode in range(4) and res in range(5) and fee in (2,3) and 1<=qty<=3
        if kind<5:
            assert r["dest"] is None and r["reading"]<=limit and a["before"]<a["after"]==min(100,a["before"]+gain)
        else:
            assert r["dest"]!=r["home"] and r["reading"]>=limit and gain<=a["target"]<=(16 if kind==5 else 12)
            assert a["before"]==r["reading"]==a["after"]+gain
    envoys=[json.loads(x.split("ENVOYS ",1)[1]) for x in log.splitlines() if "ENVOYS {" in x]
    assert [b["seed"] for b in envoys]==[741,19,49283]
    for b in envoys:
        assert b["days"]==180 and len(b["offered"])==len(b["samples"])==24
        assert 0<=sum(b["offered"])-b["expired"]<=3
    for i,sample in enumerate(envoys[-1]["samples"]):
        ship,local=sample["paths"]
        assert ship["offer"]==local["offer"] and ship["offer"]["topic"]==i
        assert ship["day"]==local["day"]==sample["day"]
        assert ship["source"] in range(5) and ship["source"]!=ship["offer"]["zone"] and local["source"] is None
        assert ship["before"]==local["before"] and not ship["treated"]
        phase,signal,n,qty,fee,a,b,slots=sample["terms"]
        assert local["treated"]<=slots
        for outcome,bonus in ((ship,a),(local,b)):
            pred=min(8,outcome["before"]+bonus)
            assert outcome["peace"]==(phase==0 and pred>=-2)
            assert outcome["after"]==(1 if outcome["peace"] else pred)
    assert any(x["paths"][0]["peace"]!=x["paths"][1]["peace"] for x in envoys[-1]["samples"])
    works=[json.loads(x.split("WORKS ",1)[1]) for x in log.splitlines() if "WORKS {" in x]
    assert len(works)==4
    forks=[json.loads(x.split("COUNSEL ",1)[1]) for x in log.splitlines() if "COUNSEL {" in x]
    assert [b["seed"] for b in forks]==[741,19,49283]
    prior=[0]*24
    for b in forks:
        assert all(len(b[k])==24 for k in ("branches","offered","different","attempts"))
        assert b["days"]==180 and sum(b["offered"])<=44
        assert sum(b["attempts"])-sum(prior)==b["forked"]
        for j,n in enumerate(b["attempts"]):
            assert prior[j]<=n<=prior[j]+b["offered"][j]
            assert b["different"][j] in (0,1) and b["different"][j]<=n
        prior=b["attempts"]
    assert forks[-1]["branches"]==[[1,1]]*24 and forks[-1]["different"]==[1]*24
    assert len(forks[-1]["examples"])==24
    for sample in forks[-1]["examples"]:
        assert sample["seed"] in (741,19,49283) and 6<=sample["day"]<=180
        a,b=sample["paths"]
        assert len(a)==len(b)==3 and a!=b
        assert all(0<=j<=4 and isinstance(ok,bool) and not(j==4 and ok) for j,ok in a+b)
    freight=[json.loads(x.split("FREIGHT ",1)[1]) for x in log.splitlines() if "FREIGHT {" in x]
    assert [b["seed"] for b in freight]==[741,19,49283]
    last=[[0,0] for _ in range(25)]
    for b in freight:
        assert b["days"]==180 and all(len(b[k])==25 for k in ("offered","expired","branches","landed"))
        assert all(0<=o-e<=1 and 0<=o<=36 for o,e in zip(b["offered"],b["expired"]))
        for k in range(5):
            q=slice(5*k,5*k+5)
            assert sum(b["offered"][q])<=36 and sum(b["offered"][q])-sum(b["expired"][q])<=1
        for n,(paid,received) in enumerate(zip(b["branches"],b["landed"])):
            assert len(paid)==len(received)==2
            assert all(last[n][j]<=received[j]<=min(paid[j],1) for j in range(2))
        last=b["landed"]
    assert last==[[1,1] for _ in range(25)]
    [service]=[json.loads(x.split("BILL_RUN ",1)[1]) for x in log.splitlines() if "BILL_RUN {" in x]
    assert service["days"]==180 and service["alive"]>=500 and service["hungryPortDays"]<=18
    assert service["paid"]==service["pending"]+service["delivered"] and service["pending"]<=5
    assert service["receipts"]==min(15,service["delivered"]) and service["delivered"]>0
    assert 0<service["gold"]+sum(service["goods"])<=5*service["paid"]
    [finds]=[json.loads(x.split("FINDS ",1)[1]) for x in log.splitlines() if "FINDS [{" in x]
    assert len(finds)==21
    for i,f in enumerate(finds):
        assert f["item"]==i and f["visit"]==2 and f["tick"]>720
        assert f["home"]==[0,1,4,1,3,2,4][i//3] and f["trust"]==f["terms"][-1]
    paths=[json.loads(x.split("PETITIONS ",1)[1]) for x in log.splitlines() if "PETITIONS {" in x]
    assert len(paths)==1 and len(paths[0]["paid"])==28 and all(len(x)==2 and min(x)>0 for x in paths[0]["paid"])
    markets=[json.loads(x.split("PETITION_MARKET ",1)[1]) for x in log.splitlines() if "PETITION_MARKET {" in x]
    assert [m["seed"] for m in markets]==[741,19,49283]
    for m in markets:
        assert m["days"]==180 and len(m["posts"])==7
        assert len(m["offered"])==len(m["paid"])==len(m["benefit"])==28
        for k in ("hunger","sold","people"):
            assert m[k]==sum(b[k] for b in m["posts"])
        assert m["hunger"]<=126 and 21<=m["people"]<=84
        for n,(count,paid,benefit) in enumerate(zip(m["offered"],m["paid"],m["benefit"])):
            p=m["posts"][n//4]["petitions"]
            assert count==p["offered"][n%4] and paid==p["paid"][n%4]
            assert len(benefit)==len(paid)==2 and sum(paid)<=count
            assert all(0<=a<=b for a,b in zip(benefit,paid))
        for b in m["posts"]:
            p=b["petitions"]
            assert sum(p["offered"])==sum(map(sum,p["paid"]))+p["missed"]+int(bool(p["current"] and p["current"]["choice"] is None))
    assert all(sum(m["benefit"][n][a] for m in markets)>0 for n in range(28) for a in range(2))
    posts=[json.loads(x.split("OUTPOSTS ",1)[1]) for x in log.splitlines() if "OUTPOSTS [" in x]
    assert len(posts)==1 and [b["island"] for b in posts[0]]==list(range(7))
    for b in posts[0]:
        assert b["days"]==180 and 0<=b["hunger"]<=18 and 0<b["sold"]<=b["packed"]
        assert 3<=b["people"]==4+b["arrivals"]-b["departures"]<=12
        assert b["food"]+b["meals"]==4+b["harvest"] and b["mined"]==b["raw"]+3*b["packed"]
        assert b["crates"]+b["sold"]==b["packed"]
    branches=[json.loads(x.split("LOADOUT ",1)[1]) for x in log.splitlines() if "LOADOUT {" in x]
    assert len(branches)==1
    trial=branches[0]
    assert trial["opportunities"]>0 and trial["dayLimit"]==240
    assert all(0<x<=trial["dayLimit"]+3 for x in trial["day"])
    herbs,price=trial["vinePurchase"]
    assert 0<=herbs<=2 and (herbs==price==0 or price>=herbs>0)
    for key in ("tries","round","firstSeed","won","day"):
        assert len(trial[key])==30
    assert all(1<=x<=trial["opportunities"] for x in trial["tries"])
    assert all(1<=x<=12 for x in trial["round"])
    assert all(x in (741,19,49283) for x in trial["firstSeed"])
    assert all(isinstance(x,bool) for x in trial["won"])
    for n,x in enumerate(works):
        assert x["group"]==n and x["days"]==180 and len(x["built"])==len(x["used"])==8
        assert all(0<b<=5 and 0<=u<=180*b for b,u in zip(x["built"],x["used"]))
        assert x["hungryPortDays"]<=18 and x["alive"]>=500 and 0<=x["relief"]<=sum(x["used"])
    kits=[json.loads(x.split("KITS ",1)[1]) for x in log.splitlines() if "KITS {" in x]
    assert [k["seed"] for k in kits]==[741,19,49283,741]
    maximum=[2,1,1,5,10,2,2,1,1,3,1,2,2,1,10,2,1,1,2,1,1,1,1,1]
    for group,k in enumerate(kits):
        assert k["group"]==group and k["days"]==180 and k["alive"]>=500 and k["hungryPortDays"]<=18
        assert all(len(k[name])==6 for name in ("built","crafted","used","gain"))
        for i,(plots,made,used,gain) in enumerate(zip(k["built"],k["crafted"],k["used"],k["gain"])):
            assert 0<plots<=5 and 0<used<=6*made<=used+6*plots
            assert used<=gain<=used*maximum[6*group+i]
    samples=[json.loads(x.split("CAPACITY ",1)[1]) for x in log.splitlines() if "CAPACITY {" in x]
    assert [x["day"] for x in samples]==list(range(30,181,30))
    measured=next(r for r in matrix if r["seed"]==741 and r["policy"]=="planner")
    assert samples[-1]["shifts"]==measured["shifts"]==samples[-1]["days"][5]
    assert samples[-1]["pay"]==measured["wages"] and samples[-1]["carrierPay"]==measured["carrierPay"]
    assert all(sum(s["days"][1:])==s["live"] for s in samples)
    trades={k:json.loads(row) for k,row in re.findall(r"TRADE (\d+) (\[[0-9, ]+\])",log)}
    assert sorted(map(int,trades))==[0,6,12,16,18,20]
    assert [sum(r[j] for r in trades.values()) for j in range(8)]==samples[-1]["days"]
    long,career,coverage=campaign_checks(log)
    crews=[json.loads(x.split("CREW_SEASON ",1)[1]) for x in log.splitlines() if "CREW_SEASON {" in x]
    grid=[json.loads(x.split("CREW_GRID ",1)[1]) for x in log.splitlines() if "CREW_GRID [" in x]
    orders=[json.loads(x.split("BOAT_CASE ",1)[1]) for x in log.splitlines() if "BOAT_CASE [" in x]
    assert len(grid)==27 and {(i,j) for i,j,_ in grid}=={(i,j) for i in range(9) for j in range(3)}
    assert all(len(times)==9 and sum(times)==125 and not any(times[:3]) for _,_,times in grid)
    assert len(crews)==3 and {(c["seed"],c["level"]) for c in crews}=={(741,1),(19,0),(49283,2)}
    for c in crews:
        assert c["ending"] in range(3) and 0<c["tick"]<=5400
        assert [e for e,w,n in c["cases"]]==[2,5,8,10,12,15,17,19,23]
        assert all(w in range(3) and 3<=n<=8 for e,w,n in c["cases"])
    assert [i for i,*_ in orders]==list(range(9)) and any(row[4]<3 for row in orders)
    [pilot]=[json.loads(x.split("PILOT ",1)[1]) for x in log.splitlines() if "PILOT [[" in x]
    assert len(pilot)==72 and {(i,p) for i,p,*_ in pilot}=={(i,p) for i in range(18) for p in range(4)}
    assert all(0<direct<=par and 0<=waits<par for i,p,par,direct,waits in pilot)
    assert any(row[-1] for row in pilot) and any(row[2]>row[3] for row in pilot)
    dock=[json.loads(x.split("DOCK ",1)[1]) for x in log.splitlines() if "DOCK {" in x]
    assert len(dock)==12 and {(r["seed"],r["plan"]) for r in dock}=={(s,p) for s in (741,19,49283) for p in range(4)}
    for r in dock:
        d=r["dock"]
        p=r["plan"]
        assert d["start"]==30 and d["first"]==0 and all(d["surveyed"]) and not any(d["held"])
        assert d["plans"]==[p%2,2*(p//2),0] and r["closed"]==[[7,4,2][n] for n in d["plans"]]
        assert r["paid"]==[3*(p%2),2*(p%2),24*(p//2)]
        assert r["defaults"]==sum(d["after"])-sum(d["before"])
        assert d["clean"]==int(all(d["passed"])) and r["delivered"]>=75 and r["suspendedDays"]>=r["defaults"]
    for seed in (741,19,49283):
        a,b,c,d=sorted((r for r in dock if r["seed"]==seed),key=lambda r:r["plan"])
        assert d["defaults"]<min(b["defaults"],c["defaults"])<=max(b["defaults"],c["defaults"])<a["defaults"]
    phases=re.findall(r"SEASON_MAP (\d+) active (\d+) idle (\d+)",log)
    assert [int(k) for k,a,b in phases]==[741,19,49283]
    assert all(int(a)+int(b)==24 and min(int(a),int(b))>0 for k,a,b in phases)
    assert re.search(r"drydock_season_transfer_releases_only_outstanding_deposits \.\.\. ok",log)
    transfers=dict(dockOffsets=33,daysAfter=4,bySeed={k:dict(active=int(a),idle=int(b)) for k,a,b in phases})
    h=hashlib.sha256()
    for f in sorted([*root.glob("src/*.rs"),*root.glob("ui/*"),*root.glob("tests/internal/*.rs"),
                     root/"desktop/achievements/catalog.csv",root/"tests/matrix_report.py",root/"tests/benchmark.py",root/"tests/performance_live.py",root/"tests/performance_browser.cjs",root/"Cargo.lock",root/"Cargo.toml"]):
        h.update(f.relative_to(root).as_posix().encode()+b"\0"+f.read_bytes()+b"\0")
    out={"source":h.hexdigest(),"portNetworks":networks,"echoRoutes":echoes,"echoSamples":echo_cases,"counterOutcomes":duels,"pairedPatrol":paired,"counterForks":counters,"rangerForks":patrols,"schoolForks":pupils,"envoyForks":envoys,"neighborForks":forks,"returnBranches":finds,"freightForks":freight,"freightService":service,"wallClockSoak":False,"hardwareCertification":False,
        "localNews":{"simulatedBuyers":paths[0],"realMarketsWithSurveyAndBudgetFixture":markets},
        "crewResponse":{"seasons":crews,"hard":grid,"replay":orders},"pilotage":pilot,"drydock":dock,"seasonTransfers":transfers,"fullCampaigns":long,"career":career,"earnedVia":coverage,
        "outpostsWithSurveyAndBudgetFixture":posts[0],"loadouts":trial,"publicWorks":works,"shopTools":kits,"trades":trades,"capacity":samples,"networkModelCalls":0,"unit":"360 steps per simulated day","runs":matrix,"extended":endurance,"generations":generations,"client":perf}
    from package_audit import version
    dst=root/f"knowledge_base/qa/rc{version.replace('.','').lstrip('0')}-matrix.json"
    blob=json.dumps(out,indent=2)+"\n"
    if "--record" in sys.argv:
        dst.write_bytes(blob.encode())
    elif "--check" in sys.argv:
        assert json.loads(dst.read_text())==out
    else:
        (root/"target/matrix-local.json").write_bytes(blob.encode())
    print("PASS 40 achievements and three 9600-day campaigns plus nine policy runs,",sum(r["restarts"] for r in [*matrix,endurance,generations,*long]),"reload comparisons and 1080p client sample")

if __name__=="__main__":report()
