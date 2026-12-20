"""Read-only proof checks for the issued receipts, wishes and four sailings."""
from pathlib import Path
import hashlib,json
base=Path(__file__).resolve().parent
kb=base.parent/"knowledge_base"
def read(report):
    return json.loads((kb/f"preview-{report}.json").read_text(encoding="utf8"))

def check(bundle=None):
    market=read("market")
    wishes=read("wish")
    inventory=read("inventory")
    update=read("desktop-update")
    assert update["engine"]==inventory["engine"] and update["bundle"]==market["bundle"]
    assert update["oldEngine"]=="503a984d1b82be7fce10b4e0744e24f6bb719330eb9f34c866374ad0f0deafd0"
    assert update["script"]==hashlib.sha256((base/"desktop_update.py").read_bytes()).hexdigest()
    assert update["restored"] and update["retained"] and not update["webview"] and not update["calls"]
    assert update["slots"]==[1,2,3] and update["desktopStarts"]==5 and update["purchases"]==update["revisions"]==3
    for n in update["slots"]:
        key=f"world.slot{n}.json"
        assert update["before"][key]!=update["after"][key]
    for log,name in [(market,"market"),(wishes,"wish")]:
        assert log["engine"]==inventory["engine"]
        assert log["bundle"]==(bundle or read("verification")["archive"])
        assert log["script"]==hashlib.sha256((base/f"{name}_recovery.py").read_bytes()).hexdigest()
    orders=market["orders"]
    assert len(orders)==market["ordersPaid"] and {o[4] for o in orders}==set(range(7))
    for n,(tick,index,port,who,item,price,units,quote,open_route,xp,old,new) in enumerate(orders):
        assert index==n and 0<=port<5 and 0<=who<3 and 0<=tick<=market["constructionStart"]
        assert units==[1,1,1,1,2,2,1][item] and price==old-new>0 and new>=0
        assert price==quote*units+[0,0,0,0,3,2,4][item]+3*(not open_route)-2*(item>=4 and xp>=5)
    projects=market["projects"]
    assert [x[2] for x in projects]==[0,4,1,4,0,1,2,3]
    revisions=[0]*5
    for t,p,k,r,original,elapsed,delta in projects:
        assert r==revisions[p]
        revisions[p]+=1
        prices=[(3,0,2,4),(6,2,0,3),(4,3,0,6),(8,4,0,8)][original]
        expected=dict(zip(["wood","ore","herb","gold"],prices),food=0)
        if k==4:
            assert elapsed==t and t in (0,market["early"])
            assert delta=={a:v//(2 if t>10 else 1) for a,v in expected.items()}
        else:
            assert k==original and not elapsed and delta=={a:-v for a,v in expected.items()}
    assert 10<market["early"]<90 and market["ending"]<=market["constructionStart"]<=market["finish"]-1500
    for i,item in enumerate(projects[-4:]):
        assert item[:3]==[market["constructionStart"],i,i]
        assert 0<market["output"][i]<=market["finish"]//360-(item[0]+[45,90,80,120][i]-1)//360
    assert market["rejected"]>=len(orders)*5 and (market["reloads"],market["coldRestores"],market["calls"])==(4,3,0)
    assert [x[1] for x in market["faults"]]==["Trade","Build","Build","Trade","Build"]
    runs=wishes["runs"]
    assert [x["lang"] for x in runs]==["zh","en"]
    for x in runs:
        assert not x["calls"] and x["faults"]==["Edit","Ban"] and x["refused"]==9
        assert x["actual"]==x["plan"]["first"]["site"]==runs[0]["actual"]
        assert [s["state"] for s in x["plan"]["stages"]]==["blocked","unknown","active"]
    for i,path in enumerate(read("branches")["paths"]):
        f=path["forecast"]
        assert f["eta"]==path["eta"] and f["scores"]==[6,3] and f["deadline"]==path["depart"]+90
        assert f["on_time"]==path["arrival"]==[t<=f["deadline"] for t in path["eta"]]
        assert f["winner"]==int(i==1) and f["yielded"]==(i==2)
    assert all(r["previews"]>=2 for r in read("journey")["runs"])
    return dict(updateSlots=update["slots"],orders=len(orders),goods=7,projects=len(projects),rejected=market["rejected"],
                constructionOutput=market["output"],coldRestores=market["coldRestores"],
                writeFaults=len(market["faults"])+sum(len(x["faults"]) for x in runs),
                staleWishes=sum(x["refused"] for x in runs),firstSite=runs[0]["actual"],sailings=4)
if __name__=="__main__":print(check())
