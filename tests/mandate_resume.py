"""Migrate a real delegated season with a courier at sea and revoke without erasing it."""
import json,tempfile
from pathlib import Path
from upgrade import root,current,unpack,run,send,get,sha
from rescue_resume import LostProcess,wait_for

def main():
    prior=root/"dist/Soulwild-0.8.0-preview.zip"
    assert sha(prior.read_bytes())=="1db3f25d464e00b108dc837a04ee7e985aef7b3e32189684600068413be3ff09"
    with tempfile.TemporaryDirectory(prefix="sw-authority-") as tmp:
        home=Path(tmp)
        old=unpack(prior,home/"previous")
        new=unpack(current,home/"latest")
        profile=home/"trial"
        profile.mkdir()
        slot=profile/"check.slot1.json"
        def start():
            send("Begin",slot=1,seed=741,auto=True,difficulty=1,expeditions=True,delegate_letters=True)
            wait_for(lambda x:x["voyage"]["contracts"]["current"] is not None)
            send("Speed",value=0)
            assert get()["voyage"]["contracts"]["current"] is not None
        run(old,profile,start)
        before=json.loads(slot.read_bytes())
        assert before["schema"]==8 and not before["speed"]
        v=before["voyage"]
        book=v["pledges"]
        entry=book["entries"][2]
        assert entry["via_agent"] and entry["signed"]==0 and not entry["arrived"]
        key=v["id"]
        def load():
            send("Load",slot=1,backup=0)
            return get()["voyage"]
        def mandate(revision,value,expected=200,version=book["version"]):
            send("Mandate",instance=key,version=version,revision=revision,value=value,expected=expected)
        def migrate():
            a=load()
            assert a["pledges"]==dict(book,mandate_revision=0)
            assert all(v[k]==a[k] for k in ["history","contracts","letters","ledger"])
            mandate(0,False,400,0)
            mandate(0,False)
            mandate(0,False,400)
            mandate(1,True)
            mandate(2,False)
            mandate(1,True,400)
            raise LostProcess
        try:run(new,profile,migrate)
        except LostProcess:pass
        else:raise AssertionError("Missing abrupt exit")
        frozen=slot.read_bytes()
        assert json.loads(frozen)["schema"]==11
        run(old,profile,lambda:send("Load",slot=1,backup=0,expected=400))
        assert frozen==slot.read_bytes()
        report=dict(engine=sha(new.read_bytes()),previous=sha(old.read_bytes()),migration=[8,11],oldWriteBlocked=True,
                    interrupted=before["tick"],order=v["contracts"]["current"]["serial"],staleBlocked=True)
        def resume():
            a=load()
            assert a["pledges"]==dict(book,mandate_revision=3,delegate=False)
            assert a["contracts"]==v["contracts"]
            send("Speed",value=8)
            s=wait_for(lambda x:x["voyage"]["ending"] is not None)
            p=s["voyage"]["pledges"]
            assert not p["delegate"] and p["mandate_revision"]==3
            assert [r["signed"] for r in p["entries"]]==[r["signed"] for r in book["entries"]]
            delivery=p["entries"][2]
            assert delivery["order"]==report["order"] and delivery["benefit"]==s["voyage"]["history"][18]["tick"]
            report.update(revision=3,delivery=delivery,revoked=True,calls=s["cloud"]["stats"]["calls"])
        run(new,profile,resume)
        (root/"knowledge_base/preview-mandate.json").write_text(json.dumps(report,indent=2)+"\n",encoding="utf8")
        print("PASS 8 to 11, revocation, stale requests, active delivery and follow-up")
if __name__=="__main__":main()
