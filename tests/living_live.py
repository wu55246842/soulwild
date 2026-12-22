"""Branch one paused save, drive the bilingual journal and follow both seasons."""
from pathlib import Path
import json, os, subprocess, tempfile
from forge_live import engine, root, wait, reject, key


def main():
    exe = root/"target/release/soulwild.exe"
    with tempfile.TemporaryDirectory(prefix="sw-living-") as folder:
        env = {k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
        env.update(TEMP=folder, TMP=folder, SOULWILD_TEST_DIR=folder, LOCALAPPDATA=folder,
                   TOKIO_WORKER_THREADS="1", RUST_MIN_STACK="33554432", UV_THREADPOOL_SIZE="1")

        def ui(lang, mode):
            subprocess.run(["node","--v8-pool-size=1","tests/pharmacy.cjs",lang,"living",mode],
                           env=env, cwd=root, timeout=25, check=True)

        save = Path(folder)/"check.slot1.json"
        with engine(exe, folder, env) as call:
            call("Begin", slot=1, seed=741, difficulty=1, roles=[0,1,2], auto=False,
                 expeditions=True, delegate_letters=True, livelihoods=True)
            assert call()["voyage"]["living"]["pacts"] == []
        raw = save.read_bytes()
        classic = json.loads(raw)
        assert classic["schema"] == 37
        classic["schema"] = 18
        del classic["voyage"]["living"]
        save.write_bytes(json.dumps(classic).encode())
        with engine(exe, folder, env) as call:
            call("Load", slot=1, backup=0)
            old = call()
            assert not old["voyage"].get("living")
            ui("en", "enable")
            enabled = call()
            assert enabled["voyage"]["ledger"] == old["voyage"]["ledger"]
            assert enabled["voyage"]["living"]["pacts"] == []
            reject(call, "Enterprise", **key(enabled), order=dict(kind="enable"))

        for lang, shared in [("zh",True), ("en",False)]:
            save.write_bytes(raw)
            with engine(exe, folder, env) as call:
                call("Load", slot=1, backup=0)
                s = call()
                v = s["voyage"]
                order = dict(kind="back", event=v["event"], tick=s["tick"], owner=1, partner=0,
                             port=4, shared=shared)
                for bad in [dict(tick=s["tick"]+1), dict(event=9), dict(owner=3),
                            dict(partner=1), dict(port=5)]:
                    reject(call, "Enterprise", **key(s), order={**order, **bad})
                reject(call, "Enterprise", instance=v["id"], generation=s["generation"]+1, order=order)
                assert call()["voyage"] == v
                ui(lang, "shared" if shared else "exclusive")
                paid = call()
                after = paid["voyage"]
                assert after["ledger"]["gold"] == v["ledger"]["gold"]-6
                assert paid["agents"][1]["bag"]["gold"] == s["agents"][1]["bag"]["gold"]+6
                for a,b in [(0,1),(1,0)]:
                    assert after["people"][a]["trust"][b] == v["people"][a]["trust"][b]+(5 if shared else -6)
                reject(call, "Enterprise", **key(s), order=order)
                reject(call, "Enterprise", **key(paid), order=order)
                assert call()["voyage"] == after
                call("Auto", instance=v["id"], value=True)
                call("Speed", value=8)
                for _ in range(12):
                    wait(call, lambda x:x["voyage"]["living"]["convoys"] or x["tick"]>4000)
                    call("Speed", value=0)
                    sea = call()
                    if sea["voyage"]["living"]["convoys"]:
                        break
                    call("Speed", value=8)
                ui(lang, "atsea")
            with engine(exe, folder, env) as call:
                call("Load", slot=1, backup=0)
                assert call()["voyage"] == sea["voyage"]
                call("Speed", value=8)
                daily = {}
                def terminal(x):
                    world = x["voyage"]
                    town, port = world["living"]["towns"][0], world["ports"][0]
                    day = x["tick"]//360
                    if day:
                        daily.setdefault(day, (town["health"], town["residents"], town["hungry"],
                                               port["patients"], port["stock"][2], port["route"]))
                    return world["event"] == 25
                # The final choice pauses play so the player can read the ending.
                wait(call, terminal)
                assert call()["speed"] == 0
                call("Speed", value=8)
                def postscript(x):
                    return terminal(x) and x["tick"] >= 9000
                wait(call, postscript)
                print(lang, "home port", len(daily), "sampled days", list(daily.values())[-1],
                      "patient backlog", sum(row[3]>=5 for row in daily.values()),
                      "out of herbs", sum(row[4]==0 for row in daily.values()),
                      "closed", sum(not row[5] for row in daily.values()), flush=True)
                call("Speed", value=0)
                finished = call()
                living = finished["voyage"]["living"]
                p, = living["pacts"]
                print(lang, "tick", finished["tick"], "pact", p, flush=True)
                assert p["shared"] == shared and p["deliveries"] and p["returned"]
                if shared:
                    assert p["household"] is not None
                else:
                    assert p["contests"] and p["household"] is None
                ui(lang, "report")
            with engine(exe, folder, env) as call:
                call("Load", slot=1, backup=0)
                assert call()["voyage"] == finished["voyage"]
                call("Inherit", instance=v["id"])
                call("Speed", value=0)
                heir = call()["voyage"]
                assert heir["living"]["pacts"] == []
                assert heir["living"]["inherited"] == [1,0,4,shared]
                if not shared:
                    assert heir["living"]["people"][1]["stall"] == 4
                ui(lang, "inherit")
        print("PASS livelihoods: format 18, bilingual journal, funded routes, freight reload and succession")


if __name__ == "__main__":
    main()
