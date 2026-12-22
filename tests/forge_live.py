"""Exercise the forge and next expedition through the embedded bilingual journal."""
from pathlib import Path
import json, os, subprocess, tempfile
from caves_live import engine, root, reject, wait


def key(s):
    return dict(instance=s["voyage"]["id"], generation=s["generation"])


def order(call, kind, **args):
    call("Dive", **key(call()), order=dict(kind=kind, **args))
    return call()


def main():
    exe = root/"target/release/soulwild.exe"
    with tempfile.TemporaryDirectory(prefix="sw-forge-") as folder:
        env = {k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
        env.update(TEMP=folder, TMP=folder, SOULWILD_TEST_DIR=folder, LOCALAPPDATA=folder,
                   TOKIO_WORKER_THREADS="1", RUST_MIN_STACK="33554432", UV_THREADPOOL_SIZE="1")

        def ui(lang, mode):
            subprocess.run(["node","--v8-pool-size=1","tests/pharmacy.cjs",lang,"cave",mode],
                           env=env, cwd=root, timeout=25, check=True)

        save = Path(folder)/"check.slot1.json"
        with engine(exe, folder, env) as call:
            call("Begin", slot=1, seed=741, difficulty=1, roles=[0,1,2], auto=False,
                 expeditions=True, delegate_letters=True)
            team = [0,call()["grotto"]["crew"][0]["invite"]]
            order(call, "enter", site=0, team=team)
            for turn, choice in enumerate([1,1,0,3,3,4,2]):
                s = order(call, "move", choice=choice, turn=turn)
            assert s["grotto"]["cores"][0]["rare"]
            order(call, "claim", run=0, split="sell")
        raw = save.read_bytes()
        # Before crafting, the record has no fields that were added in format 17.
        legacy = json.loads(raw)
        assert legacy["schema"] == 17
        assert not {"craft","equipped"}.intersection(legacy["voyage"]["dives"][0])
        legacy["schema"] = 16
        for lang in ("zh","en"):
            save.write_bytes(json.dumps(legacy).encode() if lang=="zh" else raw)
            with engine(exe, folder, env) as call:
                call("Load", slot=1, backup=0)
                old = call()
                offer = next(q for q in old["grotto"]["cores"][0]["plans"]
                             if q["tool"]=="line" and q["owner"]==1)
                reject(call, "Dive", **key(old), order=dict(kind="forge",offer=dict(offer,gain=90)))
                ui(lang, "forge")
                paid = call()
                assert paid["voyage"]["people"][1]["rope"] == offer["before"]+3
                assert paid["voyage"]["dives"][0]["craft"] == offer
                expected = old["voyage"]["ledger"].copy()
                expected["gold"] -= 2
                expected["wood"] -= 1
                assert paid["voyage"]["ledger"] == expected
                reject(call, "Dive", **key(paid), order=dict(kind="forge",offer=offer))
            with engine(exe, folder, env) as call:
                call("Load", slot=1, backup=0)
                assert json.loads(save.read_bytes())["schema"] == 17
                assert call()["voyage"] == paid["voyage"]
                call("Auto", instance=paid["voyage"]["id"], value=True)
                call("Speed", value=8)
                wait(call, lambda x:x["voyage"]["event"]>=9)
                for _ in range(22):
                    call("Speed", value=0)
                    s = call()
                    j = s["grotto"]["crew"][1]["invite"]
                    if j is not None and s["grotto"]["sites"][1]["ready"]:
                        break
                    call("Speed", value=8)
                    wait(call, lambda x:x["tick"]>=s["tick"]+120)
                else:
                    raise AssertionError(s["grotto"]["crew"])
                s = order(call, "enter", site=1, team=[1,j])
                start = save.read_bytes()
                ui(lang, "equip")
                now = call()
                b = now["grotto"]["board"]
                assert b["triggered"] and b["life"]==10 and b["tool"]=="line"
                assert now["voyage"]["people"][1]["rope"] == s["voyage"]["people"][1]["rope"]
                reject(call, "Dive", **key(now), order=dict(kind="equip",run=None))
            with engine(exe, folder, env) as call:
                call("Load", slot=1, backup=0)
                assert call()["grotto"] == now["grotto"]
                order(call, "leave")
            save.write_bytes(start)
            with engine(exe, folder, env) as call:
                call("Load", slot=1, backup=0)
                ui(lang, "ridge")
                assert call()["grotto"]["runs"][-1]["moves"] == [0,0]
            print("PASS", lang, "forge, payment, reload and locked loadout", flush=True)


if __name__=="__main__":
    main()
