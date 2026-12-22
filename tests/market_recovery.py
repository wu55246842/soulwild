"""Exercise the released order and construction handlers through an isolated game process."""
import copy,json,tempfile
from pathlib import Path
from upgrade import root,current,run,get,send,unpack,sha,http,request,origin
from rescue_resume import wait_for,LostProcess

GOODS=("food","wood","herb","ore")
GEAR=("armor","rope","lamp")
RECIPES=((3,0,2,4,45),(6,2,0,3,90),(4,3,0,6,80),(8,4,0,8,120))
def cost(k):
    wood,ore,herb,gold,delay=RECIPES[k]
    return dict(food=0,wood=wood,ore=ore,herb=herb,gold=gold),delay

def check_profile(exe,folder):
    folder.mkdir()
    slot=folder/"check.slot1.json"
    result=dict(engine=sha(exe.read_bytes()),orders=[],projects=[],faults=[],rejected=0,reloads=0)
    replay=[]
    checkpoint={}
    def frozen():
        s=get()
        assert not s["speed"] and s["slot"]==1 and not s["cloud"]["stats"]["calls"]
        return s["tick"],s["voyage"]
    def checked():
        t,v=frozen()
        on_disk=json.loads(slot.read_bytes())
        assert (t,v)==(on_disk["tick"],on_disk["voyage"]) and get()["saved"]
        return t,v
    def reject(cmd):
        old=checked()
        send(**cmd,expected=400)
        assert old==checked()
        result["rejected"]+=1
    def apply(cmd,wanted,fault):
        t,old=checked()
        if fault:
            original=slot.read_bytes()
            barrier=folder/(slot.name+".pending")
            barrier.mkdir()
            try:
                req=request.Request(origin+"/command",json.dumps(cmd).encode(),{"Origin":origin,"Content-Type":"application/json"})
                with http.open(req,timeout=5) as res:
                    assert not json.load(res)["saved"]
                assert slot.read_bytes()==original and (t,old)==frozen()
                result["faults"].append([t,cmd["action"],cmd.get("kind")])
            finally:
                barrier.rmdir()
            failed=get()
            if failed.get("saveHold"):
                send("RetrySave",slot=1,generation=failed["generation"])
        send(**cmd)
        assert (t,wanted)==checked(),cmd["action"]
        replay.append(cmd)
        reject(cmd)
    def reload_slot():
        before=checked()
        send("Load",slot=1,backup=0)
        assert before==checked()
        result["reloads"]+=1
    def trade(good,preferred,person=0,fault=False):
        tick,v=checked()
        k,qty,extra=[(0,1,0),(1,1,0),(2,1,0),(3,1,0),(3,2,3),(1,2,2),(2,1,4)][good]
        def offer(i):
            port=v["ports"][i]
            return port["quote"][k]*qty+extra+3*int(not port["route"])-2*int(good>=4 and v["people"][person]["xp"]>=5)
        choices=[i for i,p in enumerate(v["ports"]) if p["stock"][k]>=qty]
        assert choices,(tick,good)
        i=preferred if preferred in choices else min(choices,key=offer)
        price=offer(i)
        cmd=dict(action="Trade",port=i,good=good,person=person,order=v["supplies"],instance=v["id"],quote=price)
        assert v["ledger"]["gold"]>=price,(tick,v["ledger"],price)
        reject(dict(cmd,quote=price+1))
        reject(dict(cmd,instance="other-game"))
        x=copy.deepcopy(v)
        x["supplies"]+=1
        x["ledger"]["gold"]-=price
        x["ports"][i]["cash"]+=price
        x["ports"][i]["stock"][k]-=qty
        if good<4:x["ledger"][GOODS[good]]+=1
        else:x["people"][person][GEAR[good-4]]+=3
        apply(cmd,x,fault)
        result["orders"].append([tick,cmd["order"],i,person,good,price,qty,v["ports"][i]["quote"][k],
            v["ports"][i]["route"],v["people"][person]["xp"],v["ledger"]["gold"],x["ledger"]["gold"]])
    def build(port,kind,fault=False):
        tick,v=checked()
        x=copy.deepcopy(v)
        w=x["works"][port]
        cmd=dict(action="Build",port=port,kind=kind,revision=w["revision"],instance=v["id"])
        w["revision"]+=1
        reject(dict(cmd,revision=w["revision"]))
        if kind==4:
            project=w["active"]
            elapsed=tick-project["start"]
            original=project["kind"]
            delta={a:n//(2 if elapsed>10 else 1) for a,n in project["cost"].items()}
            w["active"]=None
        else:
            original=kind
            elapsed=0
            price,delay=cost(kind)
            assert get()["recipes"][kind]==dict(cost=price,duration=delay)
            delta={a:-n for a,n in price.items()}
            w["active"]=dict(kind=kind,start=tick,ready=tick+delay,cost=price)
        for a,n in delta.items():x["ledger"][a]+=n
        assert min(x["ledger"].values())>=0
        apply(cmd,x,fault)
        result["projects"].append([tick,port,kind,cmd["revision"],original,elapsed,delta])
        if kind!=4:
            reject(dict(cmd,revision=w["revision"]))
    def stock_for(k):
        for i,name in enumerate(GOODS):
            need=cost(k)[0][name]-checked()[1]["ledger"][name]
            for _ in range(need):trade(i,None)
    def begin():
        send("Begin",slot=1,seed=741,auto=False,difficulty=1,expeditions=True)
        initial=checked()[1]
        trade(0,0,fault=True)
        build(1,0,True)
        reload_slot()
        build(1,4,True)
        assert checked()[1]["ledger"]==dict(initial["ledger"],food=9,gold=13)
        build(2,1)
        send("Decide",instance=initial["id"],revision=0,choice=1,command="market-start")
        wait_for(lambda s:s["tick"]>=12)
        send("Speed",value=0)
        tick,v=checked()
        assert 10<tick<90 and v["works"][2]["active"]["ready"]==90
        checkpoint["early"]=(tick,v)
        raise LostProcess()
    def resume():
        send("Load",slot=1,backup=0)
        assert checked()==checkpoint["early"]
        for cmd in replay:reject(cmd)
        build(2,4)
        reload_slot()
        send("Auto",instance=checked()[1]["id"],value=True)
        send("Speed",value=8)
        wait_for(lambda s:s["voyage"]["event"]==25)
        tick,v=checked()
        assert len(v["history"])==24
        result.update(ending=tick,early=checkpoint["early"][0],chapterGold=v["ledger"]["gold"])
        # Let the economy earn the funds for supplies without editing a save.
        if v["ledger"]["gold"]<310:
            send("Speed",value=8)
            wait_for(lambda s:s["voyage"]["ledger"]["gold"]>=310)
            send("Speed",value=0)
        for good in range(1,7):
            person=0 if good<4 else min(range(3),key=lambda i:checked()[1]["people"][i][GEAR[good-4]])
            trade(good,good%5,person,good==5)
        for kind in range(4):
            stock_for(kind)
            build(kind,kind,kind==3)
        reload_slot()
        checkpoint["late"]=checked()
        raise LostProcess()
    def complete():
        send("Load",slot=1,backup=0)
        assert checked()==checkpoint["late"]
        for cmd in replay:reject(cmd)
        tick,v=checked()
        result["constructionStart"]=tick
        send("Speed",value=8)
        wait_for(lambda s:s["tick"]>=tick+1500)
        send("Speed",value=0)
        now,x=checked()
        output=[]
        for i in range(4):
            w=x["works"][i]
            ready=tick+RECIPES[i][-1]
            assert w["active"] is None and w["buildings"][i]==ready
            assert w["revision"]==v["works"][i]["revision"]+1
            assert sum(w["output"])==w["upkeep"]==w["output"][i]
            assert 0<w["upkeep"]<=now//360-(ready-1)//360,(i,w)
            output.append(w["upkeep"])
            reject(dict(action="Build",instance=v["id"],revision=w["revision"],kind=i,port=i))
            reject(dict(action="Build",instance=v["id"],revision=w["revision"],kind=4,port=i))
        reload_slot()
        result.update(output=output,finish=now,ordersPaid=x["supplies"],calls=get()["cloud"]["stats"]["calls"])
        checkpoint["final"]=checked()
    for handler in (begin,resume):
        try:run(exe,folder,handler)
        except LostProcess:pass
        else:raise AssertionError("Interruption not reached")
    run(exe,folder,complete)
    def final():
        send("Load",slot=1,backup=0)
        assert checked()==checkpoint["final"]
        for cmd in replay:reject(cmd)
        result["coldRestores"]=3
    run(exe,folder,final)
    return result

def main():
    with tempfile.TemporaryDirectory(prefix="sw-market-") as temp:
        exe=unpack(current,Path(temp)/"bin")
        data=check_profile(exe,Path(temp)/"profile")
        data["bundle"]=sha(current.read_bytes())
        data["script"]=sha(Path(__file__).read_bytes())
        print({k:v for k,v in data.items() if k not in ("orders","projects")})
        (root/"knowledge_base/preview-market.json").write_text(json.dumps(data,indent=2)+"\n",encoding="utf8")
if __name__=="__main__":main()
