"""Read a stationary offline copy of field records with this checkout's verified master.
Use python -I -B tests/rc_intake.py --input DIR. Never import from DIR or run its tools.
"""
import argparse
import hashlib
import io
import json
import math
import os
from pathlib import Path
import re
import stat
import subprocess
import sys
import tempfile
import zipfile

if not __debug__:
    raise RuntimeError("Enable assertions")

ROOT = Path(__file__).resolve().parents[1]
QA = ROOT / "knowledge_base" / "qa"
SHEETS = ("sessions", "devices", "display", "playtest-template", "followups", "rights", "defects")
RUNNERS = ("summary", "review", "observations", "frames", "soak", "build_lab")
CONFIG = {"BUILD.json", "build-check.json"} | {n + ".py" for n in RUNNERS}
LOGS = ("rustc", "cargo", "metadata", "compile", "serial", "parallel", "serial_again")
OPTIONAL = {"evidence/framesA.csv": 32, "evidence/framesB.csv": 32, "evidence/samples.jsonl": 2,
            "evidence/build/session.json": 1, **{"evidence/build/" + s + ".log": 8 for s in LOGS}}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def unique(items):
    result = dict(items)
    assert len(result) == len(items)
    return result


def finite(x):
    value = float(x)
    assert math.isfinite(value)
    return value


def strict(data):
    return json.loads(data, object_pairs_hook=unique, parse_constant=finite, parse_float=finite)


def master():
    # The checked-out receipts must come from a trusted revision, never the return.
    src = (ROOT / "desktop/steam_package.py").read_text("utf8")
    version = re.search(r'^version="([0-9]+\.[0-9]+\.[0-9]+)"$', src, re.M)[1]
    prefix = "rc" + version.replace(".", "").lstrip("0") + "-"
    ready = strict((QA / (prefix + "readiness.json")).read_bytes())
    receipt = (QA / (prefix + "field.json")).read_bytes()
    assert sha(receipt) == ready["inputs"]["field"]
    board = strict(receipt)
    kit = (ROOT / "dist" / f"Soulwild-{version}-playtest-field-kit.zip").read_bytes()
    assert sha(kit) == board["kit"]
    with zipfile.ZipFile(io.BytesIO(kit)) as z:
        assert sorted(z.namelist()) == sorted(board["files"])
        files = {name: z.read(name) for name in board["files"]}
    assert {k: sha(v) for k, v in files.items()} == board["files"]
    build = strict(files["BUILD.json"])
    assert build["version"] == version
    for name in ("engine", "version", "archive"):
        assert ready[name] == board["blank"][name] == build[name]
    return board, files


def check_path(path, directory):
    info = path.lstat()
    assert not getattr(info, "st_file_attributes", 0) & stat.FILE_ATTRIBUTE_REPARSE_POINT
    assert stat.S_ISDIR(info.st_mode) if directory else stat.S_ISREG(info.st_mode) and info.st_nlink == 1


def read_record(folder, name, limit, required=True):
    item = folder
    try:
        for part in Path(name).parts:
            item = item / part
            check_path(item, item != folder / name)
        with item.open("rb") as stream:
            data = stream.read(limit * 1024**2 + 1)
        assert len(data) <= limit * 1024**2
        return data
    except FileNotFoundError:
        if required:
            raise
        return None


def check_samples(data):
    # Supplement the frozen reviewer's timing, cadence and final gameplay checks.
    events = [strict(line) for line in data.splitlines()]
    assert 4 <= len(events) <= 1024
    assert re.fullmatch("[a-f0-9]{32}", events[0]["run"])
    latest = {}
    last_tick = -1
    history = 0
    for e in events:
        assert all(type(e[k]) in (int, float) for k in ("time", "seconds"))
        if e["stage"] in ("start", "end"):
            continue
        assert type(e["pid"]) is int and e["pid"] > 0
        assert e["saved"] is True and e["expanded"] is True and e["cloud"] is False
        assert type(e["calls"]) is int and e["calls"] == 0
        assert re.fullmatch("[a-f0-9]{64}", e["snapshot"])
        assert type(e["tick"]) is int and e["tick"] >= 0
        assert type(e["history"]) is int and 0 <= e["history"] <= 24
        assert last_tick <= e["tick"] and history <= e["history"]
        last_tick, history = e["tick"], e["history"]
        if e["stage"] in ("reload", "cold"):
            assert e["matched"] is True
        if e["stage"] == "sample":
            for k in ("memory", "speed", "active", "delivered", "shipped", "jobs", "guildDays",
                      "guildGold", "accepted", "kept", "boards", "rescues", "surveys"):
                assert type(e[k]) is int and e[k] >= 0
            assert e["active"] <= 600 and e["guildDays"] <= e["tick"] // 360
            assert type(e["n"]) is int and type(e["quests"]) is list and len(e["quests"]) == 3
            assert all(type(k) is int and 0 <= k <= 3 for k in e["quests"])
            if latest:
                previous = latest[e["n"] - 1]
                assert all(e[k] >= previous[k] for k in ("guildDays", "guildGold"))
            latest[e["n"]] = e
        if e["stage"] == "reload":
            before = latest[e["n"]]
            assert before["history"] <= e["history"]
            if before["tick"] == e["tick"]:
                assert before["snapshot"] == e["snapshot"] and before["history"] == e["history"]


def inspect(folder, files):
    # Only fixed names. Don't traverse the rest of the return, even for diagnostics.
    folder = folder.absolute()
    if os.name == "nt":
        assert re.fullmatch(r"[A-Za-z]:", folder.drive)
    assert ".." not in folder.parts
    for parent in (*reversed(folder.parents), folder):
        check_path(parent, True)
    with tempfile.TemporaryDirectory(prefix="sw-intake-") as temp:
        scratch = Path(temp)
        assert not scratch.is_relative_to(folder)
        for name in CONFIG:
            (scratch / name).write_bytes(files[name])
        for sheet in SHEETS:
            name = sheet + ".csv"
            (scratch / name).write_bytes(read_record(folder, name, 2))
        for name, limit in OPTIONAL.items():
            data = read_record(folder, name, limit, required=False)
            if data is None:
                continue
            if name.endswith(".jsonl"):
                check_samples(data)
            if name.endswith(".json"):
                strict(data)
            target = scratch / name
            target.parent.mkdir(exist_ok=True, parents=True)
            target.write_bytes(data)
        env = {k: v for k, v in os.environ.items() if k.upper() in ("WINDIR", "SYSTEMROOT")}
        result = subprocess.run([sys.executable, "-I", "-S", "-B", "-X", "utf8", "summary.py"],
                                cwd=scratch, env=env, stdin=subprocess.DEVNULL, capture_output=True, timeout=45)
        assert result.returncode == 0
        report = strict(result.stdout)
        assert report["releaseApproved"] is False and report["requiresManualReview"] is True
        report["masterScriptsOnly"] = True
        report["verifiedDataOrigin"] = False
        return report


def self_test(board, files):
    with tempfile.TemporaryDirectory(prefix="sw-fake-return-") as temp:
        folder = Path(temp)
        for key in SHEETS:
            (folder / (key + ".csv")).write_bytes(files[key + ".csv"])
        blank = inspect(folder, files)
        assert len(blank["missing"]) == 10 and not blank["failed"]
        for name in CONFIG | {"sitecustomize.py", "csv.py"}:
            (folder / name).write_bytes(b'raise SystemExit("unexpected import")\n')
        assert inspect(folder, files) == blank
        sheet = folder / "playtest-template.csv"
        build = board["blank"]
        row = f'P01,1,98,0,1,1,1,1,medicine,case01,PRIVATE_NOTE,{build["version"]},{build["engine"]}'
        sheet.write_bytes(files[sheet.name].replace(b"P01" + b"," * 12, row.encode()))
        partial = inspect(folder, files)
        assert "PRIVATE_NOTE" not in json.dumps(partial) and "case01" not in json.dumps(partial)
        first = next(r for r in partial["checks"] if r["check"] == "firstChapter")
        assert first["status"] == "missing" and first["detail"]["observed"] == 1

        def reject():
            try:
                inspect(folder, files)
            except (AssertionError, OSError, ValueError):
                return
            raise AssertionError("Unsafe input accepted")

        sheet.write_bytes(sheet.read_bytes().replace(build["engine"].encode(), b"wrong"))
        reject()
        sheet.write_bytes(b"," * (2 * 1024**2 + 1))
        reject()
        sheet.unlink()
        os.link(folder / "summary.py", sheet)
        reject()
        sheet.unlink()
        sheet.write_bytes(files[sheet.name])
        evidence = folder / "evidence"
        evidence.mkdir()
        log = evidence / "samples.jsonl"
        smoke = board["smokeLog"].encode()
        log.write_bytes(smoke)
        assert inspect(folder, files)["failed"] == ["soak"]
        log.write_bytes(smoke.replace(b'"saved": true', b'"saved": false,"saved": true', 1))
        reject()
        log.write_bytes(smoke.replace(b'"calls": 0', b'"calls": NaN', 1))
        reject()
        rows = [strict(line) for line in smoke.splitlines()]
        rows[2].update(tick=rows[1]["tick"], history=rows[1]["history"], snapshot="a" * 64)
        log.write_bytes(b"".join(json.dumps(x).encode() + b"\n" for x in rows))
        reject()
        # Exercise a well-formed log too. Construct it in memory and discard the
        # synthetic results immediately. This must never act as a lab receipt.
        events = [dict(rows[0], mode="lab", seconds=0, time=1600000000)]
        for n in range(289):
            t = 1 + n * 300
            sample = dict(rows[1], n=n, tick=n*1800, history=24, snapshot=sha(str(n).encode()),
                          time=1600000000+t, seconds=t, speed=[1, 3, 8][n % 3] if n < 288 else 0,
                          shipped=n, jobs=n, delivered=n, quests=[3]*3, boards=5, rescues=3, surveys=6,
                          guildDays=n, guildGold=240*n, active=550, kept=4, accepted=4)
            events.append(sample)
            if n % 12 == 11:
                events.append(dict(sample, stage="reload", time=1600000002+t, seconds=t+2, pause=1.2, matched=True))
        events += [dict(sample, stage="cold", time=1600086405, seconds=86405, matched=True, pid=1),
                   dict(rows[-1], time=1600086406, seconds=86406)]
        log.write_bytes(b"".join(json.dumps(x).encode() + b"\n" for x in events))
        mock = inspect(folder, files)
        assert "soak" in mock["inspect"] and mock["releaseApproved"] is False
        log.unlink()
        (evidence / "framesA.csv").write_bytes(b"malformed")
        (evidence / "build").mkdir()
        (evidence / "build" / "session.json").write_bytes(b"{}")
        assert inspect(folder, files)["failed"] == ["framesA", "compiler"]
    print("PASS trusted master, blank and partial forms, no returned imports or notes, "
          "invalid records, shortened test, inconsistent reload, incomplete frame and lab logs")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--input", type=Path, metavar="DIR")
    mode.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    board, files = master()
    if args.self_test:
        self_test(board, files)
    else:
        try:
            result = inspect(args.input, files)
        except (AssertionError, ValueError, TypeError, KeyError, IndexError, OSError,
                RecursionError, OverflowError, subprocess.TimeoutExpired):
            sys.exit("Invalid or unreadable records. Keep the originals and review locally.")
        result["kit"] = board["kit"]
        print(json.dumps(result, indent=2, allow_nan=False))
        if result["failed"] or result["missing"]:
            sys.exit(2)
