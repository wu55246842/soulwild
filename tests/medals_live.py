"""Demonstrate a full nine-medal route without editing resources or a save."""
import os, subprocess, tempfile
from forge_live import engine, root, order, wait


def main():
    exe = root/"target/release/soulwild.exe"
    with tempfile.TemporaryDirectory(prefix="sw-medals-") as folder:
        env = {k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
        env.update(TEMP=folder, TMP=folder, SOULWILD_TEST_DIR=folder, LOCALAPPDATA=folder,
                   TOKIO_WORKER_THREADS="1", RUST_MIN_STACK="33554432", UV_THREADPOOL_SIZE="1")
        with engine(exe, folder, env) as call:
            call("Begin", slot=1, seed=741, difficulty=0, roles=[1,1,1], auto=True,
                 expeditions=True, delegate_letters=True)
            for site in range(3):
                if site:
                    call("Speed", value=8)
                    wait(call, lambda s:s["voyage"]["event"]>=site*8+1)
                    call("Speed", value=0)
                for _ in range(24):
                    s = call()
                    c = s["grotto"]
                    pairs = [[i,x["invite"]] for i,x in enumerate(c["crew"]) if x["invite"] is not None]
                    if pairs and c["sites"][site]["ready"]:
                        break
                    call("Speed", value=8)
                    wait(call, lambda x:x["tick"]>=s["tick"]+80)
                    call("Speed", value=0)
                else:
                    raise AssertionError((site,c["crew"],s["voyage"]["ledger"]))
                order(call,"enter",site=site,team=pairs[0])
                order(call,"bell",enabled=True)
                for turn, choice in enumerate([1,1,1,5,6,7]+([9] if site==2 else [])):
                    state = order(call,"move",turn=turn,choice=choice)
                while state["grotto"]["active"]:
                    c = state["grotto"]
                    state = order(call,"move",turn=c["board"]["turn"],choice=c["advice"])
                honors = state["grotto"]["honors"]
                assert honors["medals"][site]==3, (site,honors)
                order(call,"claim",run=site,split="supply")
                print("PASS elite",site,honors["scores"][-1],flush=True)
        with engine(exe, folder, env) as call:
            call("Load", slot=1, backup=0)
            assert call()["grotto"]["honors"]==honors
            assert honors["medals"]==[3,3,3] and honors["clears"]==3
            assert sum(r["score"] for r in honors["scores"])==honors["points"]
            for lang in ("zh","en"):
                subprocess.run(["node","--v8-pool-size=1","tests/pharmacy.cjs",lang,"cave","medals"],
                               env=env,cwd=root,timeout=20,check=True)
            print("PASS nine medals, reload and bilingual title",honors["points"])


if __name__=="__main__":
    main()
