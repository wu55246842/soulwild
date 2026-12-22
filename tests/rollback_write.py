"""Two packed engines. Induce a failed primary replacement without altering user saves."""
import json,tempfile
from pathlib import Path
from upgrade import root,current,unpack,run,send,get,sha,http,request,origin
from rescue_resume import wait_for

def exercise(exe,profile,duplicate):
    profile.mkdir()
    slot=profile/"check.slot1.json"
    paths=[slot,slot.with_suffix(".bak1"),slot.with_suffix(".bak2")]
    def snapshots():
        return [json.loads(p.read_bytes())["voyage"]["pledges"]["mandate_revision"] for p in paths]
    row=dict(engine=sha(exe.read_bytes()),attempts=0)
    def test():
        send("Begin",slot=1,seed=741,auto=False,difficulty=1,expeditions=True)
        key=get()["voyage"]["id"]
        send("Decide",instance=key,revision=0,choice=1,command="dock")
        wait_for(lambda x:x["voyage"]["waiting"] and x["tick"]==95)
        for rev in range(3):
            send("Mandate",instance=key,revision=rev,version=0,value=rev%2==0)
        row["before"]=snapshots()
        assert row["before"]==[3,2,1]
        original=slot.read_bytes()
        gold=get()["voyage"]["ledger"]["gold"]
        data=dict(action="Letter",instance=key,id=4,choice=1)
        # The backup writes succeed. Only the new primary cannot be committed.
        barrier=profile/"check.slot1.json.pending"
        barrier.mkdir()
        try:
            for attempt in range(3):
                failed=get()
                retry=dict(action="RetrySave",slot=1,generation=failed["generation"]) if failed.get("saveHold") else data
                req=request.Request(origin+"/command",json.dumps(retry).encode(),{"Content-Type":"application/json","Origin":origin})
                with http.open(req,timeout=5) as res:
                    assert not json.load(res)["saved"]
                assert slot.read_bytes()==original
                s=get()
                assert s["voyage"]["ledger"]["gold"]==gold and s["threads"][4]["answer"] is None
                row["attempts"]+=1
        finally:
            barrier.rmdir()
        failed=get()
        if failed.get("saveHold"):
            send("RetrySave",slot=1,generation=failed["generation"])
            assert get()["voyage"]["ledger"]["gold"]==gold
        send(**data)
        send(**data,expected=400)
        assert get()["voyage"]["ledger"]["gold"]==gold-5
        row.update(after=snapshots(),beforeGold=gold,afterGold=gold-5,primaryIdentical=True,replayRejected=True)
        assert row["after"]==([3,3,3] if duplicate else [3,3,2])
        assert [json.loads(p.read_bytes())["voyage"]["letters"][4]["choice"] for p in paths]==[1,None,None]
    run(exe,profile,test)
    def restore():
        send("Load",slot=1,backup=2)
        s=get()
        assert not s["cloud"]["stats"]["calls"] and s["voyage"]["ledger"]["gold"]==row["beforeGold"]
        assert s["voyage"]["pledges"]["mandate_revision"]==row["after"][2]
        assert s["threads"][4]["answer"] is None
        row.update(recovered=True,calls=0)
    run(exe,profile,restore)
    return row

def main():
    prior=root/"dist/Soulwild-0.8.1-preview.zip"
    assert sha(prior.read_bytes())=="debd49030bd2e301f8d979a031773aa5488b2f648b61aed188a76982bd61481b"
    with tempfile.TemporaryDirectory(prefix="sw-backup-") as tmp:
        home=Path(tmp)
        old=unpack(prior,home/"old")
        new=unpack(current,home/"new")
        rows=[exercise(old,home/"old-world",True),exercise(new,home/"new-world",False)]
        (root/"knowledge_base/preview-rollback-write.json").write_text(json.dumps(rows,indent=2)+"\n",encoding="utf8")
        print("PASS revision after failed saves and retry",[r["after"] for r in rows])
if __name__=="__main__":main()
