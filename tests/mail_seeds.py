"""Compare actual opening letters with fresh, unmodified game slots, outside the expansion matrix."""
import json,os,sys,tempfile
from pathlib import Path
from forge_live import root,engine,wait

if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
rows=[]
for seed in range(1,19):
    with tempfile.TemporaryDirectory(prefix="sw-seed-check-") as tmp:
        env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
        env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
        with engine(exe,tmp,env) as call:
            call("Begin",slot=1,seed=seed,difficulty=seed%3,roles=[0,1,2],auto=True,
                 expeditions=True,delegate_letters=True,livelihoods=True,villages=True,society=True)
            call("Speed",value=8)
            wait(call,lambda s:s["tick"]>=720)
            call("Speed",value=0)
            state=call()
            assert state["seed"]==seed and state["cloud"]["stats"]["calls"]==0
            life=state["voyage"]["living"]
            letter=life["villages"]["society"]["mail"]["pending"]
            assert letter["posted"]==2 and letter["serial"]==1 and not letter["reply"]
            k=letter["k"]
            row=dict(seed=seed,difficulty=seed%3,topic=letter["n"],port=k,health=life["towns"][k]["health"])
            rows.append(row)
            print(row,flush=True)
print("PASS fresh games",len(rows),"topics",sorted(set(r["topic"] for r in rows)))
(root/"target"/("mail-openings-"+exe.parent.name+".json")).write_text(json.dumps(rows,indent=2)+"\n")
