"""Read a genuine schema 22 save with freight under way, using separate engines."""
import os,sys,zipfile,tempfile,hashlib
from pathlib import Path
from forge_live import engine,root,wait

if not __debug__:raise RuntimeError("Enable assertions")
old=root/"dist/Soulwild-0.11.0-preview2.zip"
with tempfile.TemporaryDirectory(prefix="sw-restored-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    exe=Path(tmp)/"previous.exe"
    with zipfile.ZipFile(old) as z:
        data=z.read(old.stem+"/Engine.exe")
        assert hashlib.sha256(data).hexdigest()=="8978d239e14fa8b5e0f0db4cc365e3b4b64609e3221c94ce5bebc88b50318113"
        exe.write_bytes(data)
    with engine(exe,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,
            expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
        for _ in range(8):
            wait(call,lambda s:s["voyage"]["living"]["convoys"] or s["voyage"]["event"]==25)
            call("Speed",value=0)
            if call()["voyage"]["living"]["convoys"]:break
            call("Speed",value=1)
        before=call()
        assert before["voyage"]["living"]["convoys"]
        assert "frontier" not in before["voyage"]
    with engine(root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe",tmp,env) as call:
        call("Load",slot=1,backup=0)
        now=call()
        chart=now["voyage"].pop("frontier")
        assert len(now["voyage"]["living"].pop("habitats"))==5
        journals=now["voyage"]["living"].pop("journals")
        assert len(journals)==3 and all(not j["lessons"] for j in journals)
        assert not chart["trip"] and not any(chart["rare"])
        assert now["voyage"]["living"]["villages"]["society"].pop("mutual")["reserve"]==0
        for hero in now["voyage"]["living"]["villages"]["society"]["heroes"]:
            assert not hero["brain"].pop("insight")["checked"]
        assert not now["voyage"]["living"]["villages"]["society"]["era"]["quest"].pop("academy")["rest"]
        assert not now["voyage"]["living"]["villages"]["society"]["era"].pop("charters")["reports"]
        for person in now["voyage"]["living"]["villages"]["society"]["citizens"]:
            assert not person.pop("book")["lessons"]
        villages=now["voyage"]["living"]["villages"]
        assert villages.pop("mode")==2 and not villages.pop("expansion")
        for district in villages["districts"]:
            assert not district.pop("wards")
        assert villages["society"].pop("requests")["serial"]==0
        assert before["voyage"]==now["voyage"]
        assert before["sites"]==now["sites"] and before["tick"]==now["tick"]
        call("Outer",instance=now["voyage"]["id"],generation=now["generation"],revision=0,order={"kind":"sail","island":0})
        call("Speed",value=3)
        wait(call,lambda s:s["voyage"]["frontier"]["trip"]["phase"]=="ashore")
        print("PASS actual 0.11.0 archive to schema 35, unchanged in-flight convoy and successful survey launch")
