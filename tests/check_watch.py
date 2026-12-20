"""Replay rescue paths independently of Rust using only the public evidence files."""
import json
from pathlib import Path
from collections import Counter

kb = Path(__file__).resolve().parents[1] / "knowledge_base"
boards = (
    ("..A..", "~.#.~", "S~.~E", ".#.#.", "K.BP."),
    ("KA.~.", ".#.~.", "S..~E", "~.#.P", "..B.."),
    ("K~.B.", ".#.#.", "S.~.E", ".#.~.", "..AP."),
    (".A.P.", "~#.#.", "S.~.E", ".#~#.", "K..B."),
    (".B.~.", ".#.#.", "S.K~E", "~#.#.", ".PA.."),
)

def read(name):
    return json.loads((kb / f"preview-{name}.json").read_text(encoding="utf8"))

def replay(seed, difficulty, i, receipt):
    h = seed ^ (777 * (i+1))
    for shift, factor in ((16, 0x7feb352d), (15, 0x846ca68b)):
        h = ((h ^ (h >> shift)) * factor) & 0xffffffff
    h ^= h >> 16
    cells = "".join(boards[i][::-1] if h & 1 else boards[i])
    fuel = [16, 13, 11][difficulty] + 2 * receipt["prepared"]
    pos, flags, finished = 10, 0, False

    def cost(p):
        if not 0 <= p < 25:
            return None
        if abs(pos // 5 - p // 5) + abs(pos % 5 - p % 5) != 1:
            return None
        tile = cells[p]
        if tile == "#" or (tile == "B" and not flags & 8):
            return None
        if tile != "~" or (i in (0, 1) and flags & 1) or (i == 3 and flags & 4):
            return 1
        if i == 2 and flags & 2 and not flags & 1:
            return 4
        if i == 4 and (flags & 1 or p == pos + 1):
            return 1
        return 2 + ((fuel + (h >> 3) + p) % 3 == 0)

    for n, p in enumerate(receipt["moves"]):
        assert not finished
        if p == 25:
            finished = True
        elif p == 26:
            assert n == 0
            fuel += 3
        else:
            price = cost(p)
            assert price is not None and fuel >= price, (seed, i, pos, p, fuel)
            fuel -= price
            if cells[p] == "K" and i == 1 and not flags & 8:
                fuel += 2
            flags |= {"A":1, "B":2, "P":4, "K":8}.get(cells[p], 0)
            pos = p
            finished = pos == 14 or not any(
                c is not None and c <= fuel for c in map(cost, range(25)))
    assert finished and receipt["secured"] == (flags & 7 if pos == 14 else 0)
    limit = 4 if i == 1 and not receipt["secured"] & 1 else 0
    assert 0 <= receipt["loss"] <= limit
    return fuel

def check():
    cases, http, journey, options, crash = map(read, ("expeditions", "http", "journey", "options", "watch"))
    assert len(cases) == 72 and len(options["routes"]) == 4
    for row in (journey, options, crash):
        assert row["engine"] == http["engine"]
    assert crash["previous"] == "2c9f9cc44800aff27625796358732d7ca6d9bafa6b0030ee2a6ac86fdf1698c3"
    assert crash["migration"] == [5,11] and crash["oldWriteBlocked"] and crash["matchesControl"]
    assert crash["replayBlocked"] and crash["charged"] == 2 and not crash["calls"]
    assert crash["autoDelay"] == 20 and crash["autoPath"][0] == 11
    assert crash["interruptedAt"] < crash["pausedAt"]
    plan = crash["plan"]
    assert crash["moves"] == [26] + plan["path"][:2] and plan["flags"] == 7
    assert replay(741,1,0,dict(prepared=True,moves=[26]+plan["path"],secured=7,loss=0)) == plan["left"]

    leads, outcomes = Counter(), Counter()
    def inspect(seed,difficulty,records,automatic):
        assert [r["id"] for r in records] == list(range(5))
        last = -1
        for i, r in enumerate(records):
            assert r["automatic"] == automatic and last < r["opened"]
            assert r["closed"] - r["opened"] == 20 * automatic
            last = r["closed"]
            if automatic:
                assert r["advisor"] in (0,1,2)
                leads[r["advisor"]] += 1
                outcomes[r["secured"]] += 1
            replay(seed,difficulty,i,r)
    for row in cases:
        inspect(row["seed"], row["difficulty"], row["alerts"], True)
    assert len(leads) == 3 and sum(leads.values()) == 360
    inspect(http["seed"],0,http["boards"],False)
    for r,event in zip(http["boards"], (3,10,12,14,19)):
        assert r["opened"] == http["history"][event-1]["tick"] < http["history"][event]["tick"]
    zh, en = journey["runs"]
    for row in (zh, en):
        inspect(741, 1, row["boards"], False)
    assert all(r["advisor"] is None for r in zh["boards"]) and zh["boards"][0]["moves"][0] == 26
    assert [r["advisor"] for r in en["boards"]] == [0,0,0,None,0]
    assert en["boards"][3]["moves"] == [25]
    for n,row in enumerate(options["routes"]):
        inspect(row["seed"],row["difficulty"],row["boards"],False)
        for r in row["boards"]:
            assert r["advisor"] == n if n < 3 else r["moves"] == [25] and r["advisor"] is None
    return dict(automated=sum(leads.values()), guided=35, leaders=[leads[i] for i in range(3)],
                allGoals=outcomes[7], protected=sum(v for f,v in outcomes.items() if f & 1),
                families=sum(v for f,v in outcomes.items() if f & 4),
                upgrade=crash["migration"], resumed=crash["interruptedAt"])

if __name__ == "__main__":
    print(check())
