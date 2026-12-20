"""Offline, serial cold reads of specific test fixtures. Never start either endurance controller."""
from pathlib import Path
import json, tempfile, os, sys, shutil
from upgrade import root,sha
import desktop_update as desktop
from urllib.error import HTTPError
runs=[("0.8.5-preview-r2","1797768749061",11,34296),("0.8.6-preview","1797770733837",12,22008)]
def review(new=None):
    record={"verification":"offline serial, temporary paused profiles","script":sha(Path(__file__).read_bytes()),
            "approved":False,"coldReads":[],"logs":[]}
    with tempfile.TemporaryDirectory(prefix="sw-restore-check-") as temp:
        base=Path(temp)
        for tag,number,schema,tick in runs:
            source=root/"target"/("endurance-"+number)
            log=(source/"samples.jsonl").read_bytes()
            events=[json.loads(row) for row in log.splitlines()]
            samples=[r for r in events if r["stage"]=="sample"]
            assert events[0]["stage"]=="start" and not any(x["stage"]=="pass" for x in events)
            assert all(r["cloudCalls"]==0 and r["saved"] for r in samples)
            record["logs"].append(dict(tag=tag,digest=sha(log),samples=len(samples),last=samples[-1]["tick"],
                                      start=events[0]["time"],end=events[-1]["time"],complete=False))
            shipped=root/"dist"/("Soulwild-"+tag)/"Engine.exe"
            assert sha(shipped.read_bytes())==events[0]["engine"]
            items=["json","bak1","bak2"]+(["json.pending"] if schema==11 else [])
            for mode,exe in [("original",shipped)]+([("upgrade",new)] if new else []):
                game=base/(tag+"-"+mode)
                game.mkdir()
                shutil.copyfile(exe,game/"Engine.exe")
                for suffix in items:
                    f=source/("check.slot1."+suffix)
                    data=f.read_bytes()
                    saved=json.loads(data)
                    assert saved["schema"]==schema and len(saved["voyage"]["history"])==24
                    if suffix=="json":assert saved["tick"]==tick
                    profile=game/suffix
                    save=profile/"Soulwild/saves/world.json"
                    save.parent.mkdir(parents=True)
                    save.write_bytes(data)
                    def check(call):
                        s=call()
                        assert s["speed"]==0 and s["tick"]==saved["tick"] and s["voyage"]==saved["voyage"]
                        assert s["saved"] and not s["cloud"]["stats"]["calls"]
                        assert len(s["agents"])==3
                        for a,b in zip(s["agents"],saved["agents"]):
                            for k in ("id","pos","energy","hp","bag","decisions","revision","path"):assert a[k]==b[k]
                    desktop.run(game,profile,check)
                    reread=json.loads(save.read_bytes())
                    assert reread["voyage"]==saved["voyage"] and reread["schema"]==(schema if mode=="original" else 14)
                    assert data==f.read_bytes()
                    record["coldReads"].append(dict(tag=tag,mode=mode,engine=sha(exe.read_bytes()),fixture=suffix,
                       input=sha(data),tick=saved["tick"],history=len(saved["voyage"]["history"]),
                       before=schema,after=reread["schema"],visits=sum(len(r["visits"]) for r in saved["voyage"].get("rounds",[]))))
            assert (source/"samples.jsonl").read_bytes()==log
            if new and schema==11:
                profile=base/"recover"
                folder=profile/"Soulwild/saves"
                folder.mkdir(parents=True)
                for suffix in items:
                    shutil.copyfile(source/("check.slot1."+suffix),folder/("world.slot1."+suffix))
                initial=desktop.digest_saves(profile)
                def restore(call):
                    with desktop.http.open(desktop.origin+"/slots",timeout=5) as response:
                        slot=json.load(response)[1]
                    state=call()
                    assert slot["world"]["tick"]==34296 and slot["interrupted"] and slot["pending"]["tick"]==34308
                    args=dict(slot=1,generation=state["generation"],token=slot["pending"]["token"])
                    def reject(payload):
                        try:call("ResumePending",**payload)
                        except HTTPError as refusal:
                            assert refusal.code==400
                            return
                        raise AssertionError("Accepted stale save selection")
                    reject(dict(args,token="stale"))
                    reject(dict(args,generation=state["generation"]+1))
                    assert initial.items()<=desktop.digest_saves(profile).items()
                    call("ResumePending",**args)
                    reject(args)
                    s=call()
                    assert s["tick"]==34308 and not s["speed"] and s["slot"]==1
                    assert s["voyage"]==json.loads((source/"check.slot1.json.pending").read_bytes())["voyage"]
                    with desktop.http.open(desktop.origin+"/slots",timeout=5) as response:
                        assert not json.load(response)[1]["interrupted"]
                desktop.run(game,profile,restore)
                final=desktop.digest_saves(profile)
                kept=sorted(h for f,h in final.items() if f.startswith("world.slot1.preserved-"))
                assert kept==sorted([initial["world.slot1.json"],initial["world.slot1.json.pending"]])
                assert final["world.slot1.bak2"]==initial["world.slot1.bak2"]
                record["recovery"]=dict(before=34296,after=34308,engine=sha(new.read_bytes()),refused=3,kept=kept,paused=True)
    return record
if __name__=="__main__":
    assert len(sys.argv)<=2
    if not __debug__:raise SystemExit("Assertions required")
    os.environ["TOKIO_WORKER_THREADS"]="1"
    result=review(Path(sys.argv[1]).resolve() if len(sys.argv)==2 else None)
    dest=root/"target"/("fair-cold.json" if len(sys.argv)==2 else "prior-cold.json")
    dest.write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
    print("PASS",len(result["coldReads"]),"serial cold reads. Source artifacts unchanged.")
