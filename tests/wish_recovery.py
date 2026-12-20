"""Check the two offline wish planners against the sealed engine in private profiles."""
import json
import tempfile
from pathlib import Path
from upgrade import current,root,run,get,send,unpack,sha,http,origin,request
from rescue_resume import wait_for

def reply(command):
    req=request.Request(origin+"/command",json.dumps(command).encode(),{
        "Content-Type":"application/json","Origin":origin})
    with http.open(req,timeout=5) as r:
        return json.load(r)

def exercise(exe,profile,lang,persona):
    profile.mkdir()
    slot=profile/"check.slot1.json"
    log=dict(lang=lang,faults=[],refused=0)
    def snapshot():
        g=get()
        assert not g["speed"] and not g["cloud"]["stats"]["calls"]
        return g["tick"],g["agents"],g["voyage"],slot.read_bytes()
    def refuse(cmd):
        old=snapshot()
        send(**cmd,expected=400)
        assert old==snapshot()
        log["refused"]+=1
    def fail_write(cmd):
        old=snapshot()
        pending=slot.with_name(slot.name+".pending")
        pending.mkdir()
        try:
            assert reply(cmd)["saved"] is False
            assert old==snapshot()
            log["faults"].append(cmd["action"])
        finally:
            pending.rmdir()
        send(**cmd)
        assert get()["saved"]
        assert json.loads(slot.read_bytes())["agents"]==get()["agents"]
        refuse(cmd)
    def init():
        send("Begin",slot=1,seed=741,auto=False,difficulty=1)
        g=get()
        key=dict(index=0,generation=g["generation"],revision=g["agents"][0]["revision"])
        before=snapshot()
        preview=dict(action="PreviewWish",persona=persona,**key)
        plan=reply(preview)
        assert plan==reply(preview) and before==snapshot()
        assert [p["state"] for p in plan["stages"]]==["blocked","unknown","active"]
        assert plan["first"]["kind"]=="herb" and plan["first"]["sea"]<=plan["first"]["distance"]
        log["plan"]=plan
        edit=dict(preview,action="Edit")
        for cmd in (preview,edit):
            refuse(dict(cmd,generation=key["generation"]+1))
            refuse(dict(cmd,revision=key["revision"]+1))
        fail_write(edit)
        refuse(preview)
        assert get()["agents"][0]["persona"]==persona
        key["revision"]+=1
        fail_write(dict(action="Ban",kind=1,enabled=True,**key))
        key["revision"]+=1
        updated=get()["agents"][0]["persona"]
        second=reply(dict(action="PreviewWish",persona=updated,**key))
        assert len(second["blocked"])>len(plan["blocked"]) and second["first"]==plan["first"]
        send("Load",slot=1,backup=0)
        refuse(dict(edit,revision=key["revision"]))
        refuse(dict(preview,revision=key["revision"]))
        log["revision"]=key["revision"]
    run(exe,profile,init)
    def restart():
        send("Load",slot=1,backup=0)
        g=get()
        a=g["agents"][0]
        assert a["revision"]==log["revision"] and a["persona"]["prompt"]==persona["prompt"]
        assert not a["visited"]
        send("Decide",instance=g["voyage"]["id"],revision=0,choice=1,command="first")
        s=wait_for(lambda x:x["agents"][0]["visited"] or x["voyage"]["waiting"])
        i=s["agents"][0]["visited"][0]
        log.update(actual=s["sites"][i]["id"],calls=s["cloud"]["stats"]["calls"])
        assert log["actual"]==log["plan"]["first"]["site"]
    run(exe,profile,restart)
    return log

def main():
    with tempfile.TemporaryDirectory(prefix="sw-wish-") as tmp:
        folder=Path(tmp)
        exe=unpack(current,folder/"bin")
        result=dict(bundle=sha(current.read_bytes()),engine=sha(exe.read_bytes()),
                    script=sha(Path(__file__).read_bytes()),runs=[])
        for lang,soul,prompt in (("zh","勇敢，绝不狩猎","狩猎再唱歌再去松针湾送药"),
                                  ("en","Brave, no hunting","Hunt then sing then help Pine Bay")):
            entry=exercise(exe,folder/lang,lang,dict(name="Tao",soul=soul,prompt=prompt))
            result["runs"].append(entry)
            print(lang,entry["actual"],entry["refused"],entry["faults"])
        assert result["runs"][0]["actual"]==result["runs"][1]["actual"]
        (root/"knowledge_base/preview-wish.json").write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")

if __name__=="__main__":main()
