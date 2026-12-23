"""Rehearse the field checks locally. Reports can never be used as field approvals."""
import argparse
import copy
import csv
import io
import tempfile
import json
from pathlib import Path
import subprocess
import sys
from rc_intake import ROOT, QA, master, sha, strict
from rc_readiness import report, prefix

NAMES = ("build", "desktop", "routes", "review", "clock")
ADDITIONAL = ("mentor_live", "guide_live", "study_live", "rc_field")
DEST = QA / (prefix + "single-pc.json")


def score_boundaries():
    """Synthetic examiner tests. No observations or scores exported as player data."""
    board, files = master()
    build = board["blank"]
    template = list(csv.reader(io.StringIO(files["playtest-template.csv"].decode("utf-8-sig"))))
    with tempfile.TemporaryDirectory(prefix="sw-scoring-") as temp:
        folder = Path(temp)
        script = folder/"observations.py"
        script.write_bytes(files[script.name])
        def check(rows):
            with (folder/"playtest-template.csv").open("w", encoding="utf8", newline="") as target:
                csv.writer(target).writerows([template[0], *rows])
            cmd = [sys.executable, "-I", "-S", "-B", str(script)]
            result = subprocess.run(cmd, cwd=folder, capture_output=True, timeout=10, check=True)
            return strict(result.stdout)

        cases = [[r[0], 1, 300, 0, int(i<8), int(i<7), int(i<7), int(i<6),
                  "medicine", "dummy-"+str(i), "synthetic", build["version"], build["engine"]]
                 for i, r in enumerate(template[1:])]
        assert check(cases)["thresholdsReached"] is True
        for col, value in ((2,301), (3,1), (4,0), (5,0), (6,0), (7,0)):
            changed = copy.deepcopy(cases)
            changed[0][col] = value
            assert check(changed)["thresholdsReached"] is False
        assert check(cases[:-1]+[template[-1]])["thresholdsReached"] is False
        return dict(syntheticOnly=True, atThreshold=True, rejectedBelow=6, rejectedPartial=True)


def extras():
    rows = []
    for name in ADDITIONAL:
        path = ROOT / "tests" / (name+".py")
        proc = subprocess.run([sys.executable, "-B", path], cwd=ROOT, capture_output=True, timeout=310)
        if proc.returncode:
            (ROOT / "target" / (name+".single-pc.log")).write_bytes(proc.stdout + proc.stderr)
            raise RuntimeError(name+" failed. See local log in target.")
        rows.append(dict(name=name, driver=sha(path.read_bytes()), output=sha(proc.stdout), exit=proc.returncode))
        print("PASS", name, flush=True)
    return rows


def validate(data):
    board, files = master()
    state = report()
    assert state == strict((QA / (prefix+"readiness.json")).read_bytes())
    assert data["version"] == state["version"] and data["archive"] == state["archive"]
    assert data["mode"] == "single-pc-simulation" and data["releaseApproved"] is False
    assert data["blockers"] == state["blockers"] and data["humanParticipants"] == 0
    assert data["driver"] == sha(Path(__file__).read_bytes())
    assert data["kit"] == board["kit"] and data["osInstallations"] == 1
    assert data["rubric"] == dict(syntheticOnly=True, atThreshold=True, rejectedBelow=6, rejectedPartial=True)
    assert set(data["results"]) == set(NAMES)
    results = data["results"]
    for name, row in results.items():
        assert row["version"] == state["version"] and row["engine"] == state["engine"]
        assert row["driver"] == sha((ROOT/"tests"/("single_pc_"+name+".py")).read_bytes())
        assert row["releaseApproved"] is False
        if name != "build":
            assert row["archive"] == state["archive"]
    assert [r["name"] for r in data["extra"]] == list(ADDITIONAL)
    for r in data["extra"]:
        assert r["exit"] == 0 and r["driver"] == sha((ROOT/"tests"/(r["name"]+".py")).read_bytes())
    build = results["build"]
    assert build["kit"] == board["kit"] and build["independentBuild"] is False
    lab = strict(files["build-check.json"])
    assert build["files"] == len(lab["sources"]) and build["crates"] == len(lab["deps"])
    assert build["source"] == strict((QA/(prefix+"handoff.json")).read_bytes())["files"]["lab/engine-source.zip"]
    assert [r["step"] for r in build["runs"]] == ["compile","serial","interleaved","serialAgain"]
    assert all(r["code"] == 0 for r in build["runs"])
    assert [(r["logicalCpus"], r["workers"], r["passed"], r["ignored"]) for r in build["runs"][1:]] == [
        (1, n, len(lab["expected"])-2, 2) for n in (1,2,1)]
    desktop = results["desktop"]
    assert desktop["cleanMachinesTested"] == desktop["cloudCalls"] == 0 and desktop["sharedWindowsUser"]
    assert [p["profile"] for p in desktop["profiles"]] == ["A","B"] and desktop["separateRoots"]
    for p in desktop["profiles"]:
        assert p["savesPreserved"] and p["clean"]["launcherPipeClosed"]
        for a, b in (("clean","restart"),("prior","rollback"),("upgraded","reinstalled")):
            assert all(p[k]["duplicateRejected"] and len(p[k]["slots"]) == 3 for k in (a,b))
            assert [s["state"] for s in p[a]["slots"]] == [s["state"] for s in p[b]["slots"]]
    test = results["routes"]
    assert test["humanParticipants"] == 0 and all(test[k] is None for k in
           ("guidanceScore","understandingScore","continuationScore"))
    routes = test["runs"]
    assert [r["script"] for r in routes] == list(range(1, 11))
    assert all(r["reloadMatched"] and not r["cloudCalls"] and len(r["decisions"]) == 24 for r in routes)
    for lang in ("en","zh"):
        runs = [r for r in routes if r["language"] == lang]
        assert len(runs) == 5 and {r["decisions"][6] for r in runs} == set(range(4))
        assert {r["ending"] for r in runs} == {0,1,2}
        assert all(r["decisions"][2] == 0 for r in runs if r["decisions"][6] == 3)
    review = results["review"]
    assert not review["independentApprovals"] and not review["physicalDisconnect"] and not review["signed"]
    assert len(review["records"]) == 82 and review["inventoryMatched"]
    for item, source in zip(review["records"], strict(files["BUILD.json"])["rights"], strict=True):
        assert [item[k] for k in ("id","scope","component","version","declared","digest","notices")] == [
            *source[:4], source[5], source[6], int(source[7] or 0)]
    assert sum(r["notices"] for r in review["records"]) == review["noticeCount"]
    assert [r["name"] for r in review["checks"]] == [
        "webview_host.py","snapshot_live.py","rc_story.py","rc_intake.py"]
    for check in review["checks"]:
        assert not check["exit"] and sha((ROOT/"tests"/check["name"]).read_bytes()) == check["script"]
    assert len(review["budget"]) == 5 and not any(r["callsAdded"] for r in review["budget"])
    assert len(review["socketRuns"]) == 4 and all(r["samples"] > 1 and not r["otherObservedEndpoints"]
        and not r["cloudCalls"] for r in review["socketRuns"])
    c = results["clock"]
    assert c["instrument"] == sha((ROOT/"tests/fixtures/single_pc_clock.rs").read_bytes())
    assert c["wallClockSoak"] is False and c["fullServerAutosaveCadence"] is False
    assert c["simulatedSeconds"] == 86400 and c["intervalMs"] == 420
    assert c["stepsBySpeed"] == [0,102858,0,154284,0,0,0,0,411424] and c["tick"] == sum(c["stepsBySpeed"])
    assert c["saves"] == 291 and c["reloads"] == len(c["samples"]) == 25 and not c["cloudCalls"]
    assert c["samples"][-1]["tick"] == c["tick"] < c["finalTick"] and c["coldStartsMatched"] == 2
    assert c["samples"][-1]["active"] >= 500 and c["samples"][-1]["delivered"] > 0
    assert all(b["tick"] > a["tick"] and b["delivered"] >= a["delivered"]
               for a,b in zip(c["samples"], c["samples"][1:]))
    stats = c["headlessEdge1080"]
    assert stats["frames"] == 150 and len(stats["inputs"]) == 20 and all(r["trusted"] for r in stats["inputs"])


def reject_promotions(data):
    for section, key, value in [("routes","humanParticipants",10),("clock","wallClockSoak",True),
                                ("desktop","cleanMachinesTested",2),("build","independentBuild",True),
                                ("review","independentApprovals",82),("routes","continuationScore",6)]:
        bad = copy.deepcopy(data)
        bad["results"][section][key] = value
        try:
            validate(bad)
        except AssertionError:
            continue
        raise AssertionError("Simulated evidence promoted to field data")


def main():
    parser = argparse.ArgumentParser()
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--run", action="store_true", help="Replay all stages locally, no field records")
    mode.add_argument("--collect", action="store_true", help="Add guide tests to existing local stage results")
    args = parser.parse_args()
    if args.run or args.collect:
        if args.run:
            for name in NAMES:
                path = ROOT / "tests" / ("single_pc_"+name+".py")
                subprocess.run([sys.executable, "-B", path], cwd=ROOT, check=True)
        results = {name:strict((ROOT/"target"/("single-pc-"+name+".json")).read_bytes()) for name in NAMES}
        assert sha((ROOT/"target/release/soulwild.exe").read_bytes()) == results["routes"]["engine"]
        state = report()
        data = dict(mode="single-pc-simulation", driver=sha(Path(__file__).read_bytes()),
                    version=state["version"], archive=state["archive"], kit=master()[0]["kit"],
                    osInstallations=1, humanParticipants=0, releaseApproved=False, blockers=state["blockers"],
                    results=results, extra=extras(), rubric=score_boundaries())
    else:
        data = strict(DEST.read_bytes())
    validate(data)
    assert data["rubric"] == score_boundaries()
    reject_promotions(data)
    if args.run or args.collect:
        (ROOT/"target"/DEST.name).write_text(json.dumps(data,ensure_ascii=False,indent=2)+"\n",encoding="utf8")
    print("PASS single-PC checks only. No field approval. Open issues:", *data["blockers"])


if __name__ == "__main__":
    main()
