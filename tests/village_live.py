"""Bilingual village UI, construction, invitations and succession in a disposable world."""
from pathlib import Path
import json, os, subprocess, tempfile
from forge_live import engine, root, wait, reject, key


def main():
    exe = root/"target/release/soulwild.exe"
    with tempfile.TemporaryDirectory(prefix="sw-village-") as folder:
        env = {k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
        env.update(TEMP=folder, TMP=folder, SOULWILD_TEST_DIR=folder, LOCALAPPDATA=folder,
                   TOKIO_WORKER_THREADS="1", RUST_MIN_STACK="33554432", UV_THREADPOOL_SIZE="1")

        def ui(lang, mode):
            subprocess.run(["node","--v8-pool-size=1","tests/pharmacy.cjs",lang,"village",mode],
                           env=env, cwd=root, timeout=25, check=True)

        save = Path(folder)/"check.slot1.json"
        with engine(exe, folder, env) as call:
            call("Begin", slot=1, seed=741, difficulty=1, roles=[0,1,2], auto=False,
                 expeditions=True, delegate_letters=True, livelihoods=True, villages=True)
            initial = call()
            assert len(initial["voyage"]["living"]["villages"]["residents"]) == 60
        raw = save.read_bytes()
        old = json.loads(raw)
        assert old["schema"] == 46
        old["schema"] = 19
        del old["voyage"]["living"]["villages"]
        save.write_bytes(json.dumps(old).encode())
        with engine(exe, folder, env) as call:
            call("Load", slot=1, backup=0)
            assert not call()["voyage"]["living"].get("villages")
            ui("en", "enable")
            assert call()["voyage"] == initial["voyage"]
            reject(call,"Enterprise",**key(call()),order=dict(kind="organize",tick=0))
        save.write_bytes(raw)
        with engine(exe, folder, env) as call:
            call("Load", slot=1, backup=0)
            s = call()
            order = dict(kind="construct", tick=0, port=0, plan=0)
            for bad in [dict(tick=1),dict(port=5),dict(plan=4),dict(wood=0)]:
                reject(call,"Enterprise",**key(s),order={**order,**bad})
            assert call()["voyage"] == s["voyage"]
            ui("zh", "build")
            pending = call()
            assert pending["voyage"]["ports"][0]["stock"] == [30,12,12,9,3]
            reject(call,"Enterprise",**key(s),order=order)
            reject(call,"Enterprise",**key(pending),order=order)
        with engine(exe, folder, env) as call:
            call("Load", slot=1, backup=0)
            assert call()["voyage"] == pending["voyage"]
            call("Auto",instance=s["voyage"]["id"],value=True)
            call("Speed",value=8)
            for n in range(1,32):
                wait(call,lambda x:x["tick"]>=n*360 or x["voyage"]["event"]==25)
                call("Speed",value=0)
                current=call()
                if current["voyage"]["event"]==25 and current["tick"]<n*360:
                    call("Speed",value=8)
                    wait(call,lambda x:x["tick"]>=n*360)
                    call("Speed",value=0)
                    current=call()
                offers=current["villageInfo"]["offers"]
                if any(0 in row for row in offers) and current["voyage"]["ledger"]["gold"]>=2:
                    break
                call("Speed",value=8)
            else:
                raise AssertionError("No willing migrant in 31 days")
            print("willing migrant on day", n, flush=True)
            assert current["villageInfo"]["beds"][0]>=16
            before=current["voyage"]
            i,h=next((i,row.index(0)) for i,row in enumerate(offers) if 0 in row)
            src=before["living"]["villages"]["residents"][i]["home"]
            invitation=dict(kind="invite",tick=current["tick"],resident=i,port=h)
            reject(call,"Enterprise",**key(current),order={**invitation,"resident":120})
            reject(call,"Enterprise",**key(current),order={**invitation,"port":src})
            ui("en","move")
            moved=call()
            v=moved["voyage"]
            assert v["ledger"]["gold"]+2==before["ledger"]["gold"]
            assert v["ports"][src]["cash"]==before["ports"][src]["cash"]+2
            assert v["living"]["villages"]["residents"][i]["home"]==h
            reject(call,"Enterprise",**key(moved),order=invitation)
        with engine(exe, folder, env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==v
            call("Speed",value=8)
            if v["event"]<25:
                wait(call,lambda x:x["voyage"]["event"]==25)
                call("Speed",value=8)
            wait(call,lambda x:x["tick"]>=12600)
            call("Speed",value=0)
            final=call()["voyage"]
            village=final["living"]["villages"]
            people=village["residents"]
            print("population",len(people),"towns",[t["residents"] for t in final["living"]["towns"]],
                  "buildings",sum(sum(d["built"]) for d in village["districts"]),
                  "friendships",sum(r["rapport"]>=3 for r in people)//2,
                  "moves",sum(r["moves"] for r in people),flush=True)
            assert len(people)>60 and any(r["moves"] for r in people)
            ui("zh","news")
            ui("en","news")
        with engine(exe, folder, env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==final
            call("Inherit",instance=final["id"])
            call("Speed",value=0)
            new=call()["voyage"]
            inherited=new["living"]["villages"]
            assert len(inherited["residents"])==len(people)
            for a,b in zip(people,inherited["residents"]):
                for field in ("home","origin","job","friend","experience","clients","rapport"):
                    assert a[field]==b[field],field
                assert not b["moves"] and not b["since"]
            for a,b in zip(village["districts"],inherited["districts"]):
                assert a["built"]==b["built"] and not b["site"]
            ui("en","inherit")
        with engine(exe, folder, env) as call:
            call("Load",slot=1,backup=0)
            assert call()["voyage"]==new
        print("PASS village register, 19 to 29, construction, relocation, friends, inheritance and reload")


if __name__=="__main__":
    main()
