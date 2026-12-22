"""Watch a complete, unfunded voyage for 60 game days in a temporary profile."""
import os, tempfile, sys
from forge_live import engine, root, wait


def main():
    villages = '--villages' in sys.argv
    exe = root/"target/release/soulwild.exe"
    with tempfile.TemporaryDirectory(prefix="sw-observer-") as folder:
        env = {k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
        env.update(TEMP=folder, TMP=folder, SOULWILD_TEST_DIR=folder, LOCALAPPDATA=folder,
                   TOKIO_WORKER_THREADS="1", RUST_MIN_STACK="33554432", UV_THREADPOOL_SIZE="1")
        samples = {}
        with engine(exe, folder, env) as call:
            call("Begin", slot=1, seed=741, difficulty=1, roles=[0,1,2], auto=True,
                 expeditions=True, delegate_letters=True, livelihoods=True, villages=villages)
            call("Speed", value=8)

            def observe(x):
                v = x["voyage"]
                l = v["living"]
                assert not l["pacts"]
                day = x["tick"]//360
                if day and day not in samples:
                    t, port = l["towns"][0], v["ports"][0]
                    samples[day] = (t["health"], t["residents"], t["hungry"], port["patients"],
                                    port["stock"][2], port["route"], t["nursery"])
                    if day%5 == 0:
                        print(day, "health residents hungry patients herbs open nursery", samples[day], flush=True)
                return v["event"] == 25

            wait(call, observe)
            assert call()["speed"] == 0
            call("Speed", value=8)
            for milestone in (25, 45, 60):
                wait(call, lambda x:observe(x) and x["tick"] >= 360*milestone)
            call("Speed", value=0)
            last = call()["voyage"]
            l = last["living"]
            assert not l["pacts"]
            if villages:
                census = l["villages"]
                people = census["residents"]
                districts = census["districts"]
                assert 60 < len(people) <= 100
                assert len(people) == sum(t["residents"] for t in l["towns"])
                assert sum(d["newcomers"] for d in districts) == len(people)-60
                assert sum(d["arrivals"] for d in districts) == sum(r["moves"] for r in people)
                assert sum(d["received"] for d in districts) == sum(d["sent"] for d in districts)
                print("census", len(people), "buildings", sum(sum(d["built"]) for d in districts),
                      "friendships", sum(r["rapport"]>=3 for r in people)//2,
                      "moves", sum(r["moves"] for r in people), "parcels",sum(d["sent"] for d in districts))
            assert all(p["trips"] and p["openings"] and sum(p["honors"]) for p in l["people"])
            assert sum(p["paid"] for p in l["people"]) == sum(p["wages"] for p in l["people"]) > 0
            print("residents", [t["residents"] for t in l["towns"]],
                  "trips", [p["trips"] for p in l["people"]],
                  "wages", [p["wages"] for p in l["people"]], flush=True)
            print("home port", len(samples), "day samples",
                  "patient backlog", sum(row[3]>=5 for row in samples.values()),
                  "out of herbs", sum(row[4]==0 for row in samples.values()),
                  "closed", sum(not row[5] for row in samples.values()),
                  "nursery", sum(row[6] for row in samples.values()), flush=True)
        with engine(exe, folder, env) as call:
            call("Load", slot=1, backup=0)
            assert call()["voyage"] == last
        print("PASS 60 days of autonomous play, no player funding, reload")


if __name__ == "__main__":
    main()
