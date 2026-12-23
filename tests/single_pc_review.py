"""Local inventory and recovery checks. Does not amend rights.csv or close field issues."""
import csv
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import zipfile
from rc_intake import ROOT, QA, master, sha
from rc_field import rights_table
from package_audit import audit
import rc_assets
import rc_budget
import rc_offline


def verify():
    board, files = master()
    build = board["blank"]
    version = build["version"]
    prefix = "rc" + version.replace(".", "").lstrip("0")
    stage = ROOT/"dist"/f"Soulwild-{version}-playtest"
    pkg = audit(stage)
    assert pkg == json.loads((QA/f"{prefix}-package.json").read_bytes())
    assert pkg["files"]["Engine.exe"] == build["engine"] and pkg["zipSha256"] == build["archive"]
    rows = list(csv.reader(io.StringIO(files["rights.csv"].decode("utf-8-sig"))))[1:]
    assert rows == [r+["", "", "", build["engine"], build["archive"]] for r in rights_table(pkg)]
    assert len(rows) == len({r[0] for r in rows}) == 82
    entries = []
    for number, scope, name, v, source, declared, digest, count, *_ in rows:
        assert source and len(digest) == 64
        if scope == "preview-only":
            assert name not in pkg["standaloneMembers"] and pkg["files"][name] == digest
            manual = "steam-distribution"
        elif scope == "project":
            assert digest == pkg["sources"]
            manual = "authorship-and-fonts"
        elif count == "0":
            assert name == "Microsoft.NET.ILLink.Tasks"
            manual = "tool-scope"
        elif declared == "LICENSE.txt":
            manual = "runtime-terms"
        elif " AND " in declared:
            manual = "multiple-notices"
        else:
            manual = "component-terms"
        entries.append(dict(id=number, component=name, scope=scope, version=v, declared=declared,
                            digest=digest, notices=int(count or 0), review=manual))
    assert sum(r["notices"] for r in entries) == pkg["noticeCount"]
    print("PASS 82 inventory links, including separate Steam and tool entries", flush=True)
    rc_assets.verify()
    with zipfile.ZipFile(stage.with_name(stage.name+".zip")) as z:
        blob = z.read(stage.name+"/Engine.exe")
    assert sha(blob) == build["engine"]
    with tempfile.TemporaryDirectory(prefix="sw-net-local-") as tmp:
        folder = Path(tmp)
        (folder/"test").mkdir()
        (folder/"Engine.exe").write_bytes(blob)
        runs = [rc_offline.session(folder, desktop, reload) for desktop in (True, False) for reload in (False, True)]
        for a, b in (runs[:2], runs[2:]):
            assert all(a[k] == b[k] for k in ("tick", "history", "ending"))
    print("PASS socket samples", sum(x["samples"] for x in runs), flush=True)
    trials = rc_budget.verify(blob)
    assert len(trials) == 5 and not any(t["callsAdded"] for t in trials)
    checks = []
    for name, args in (("webview_host.py", [stage/"content/Engine.exe"]), ("snapshot_live.py", [stage/"content/Engine.exe"]),
                       ("rc_story.py", []), ("rc_intake.py", ["--self-test"])):
        path = ROOT / "tests" / name
        p = subprocess.run([sys.executable, "-B", path, *args], cwd=ROOT, stdout=subprocess.PIPE,
                           stderr=subprocess.STDOUT, timeout=420)
        if p.returncode:
            (ROOT / "target" / ("single-pc-"+name+".log")).write_bytes(p.stdout)
            raise RuntimeError("Local check failed: " + name)
        checks.append(dict(name=name, script=sha(path.read_bytes()), log=sha(p.stdout), exit=p.returncode))
        print("PASS", name, flush=True)
    return dict(version=version, engine=build["engine"], archive=build["archive"],
                driver=sha(Path(__file__).read_bytes()), checks=checks, socketRuns=runs, budget=trials,
                noticeCount=pkg["noticeCount"], records=entries, inventoryMatched=True,
                simulatedBudget=True, providerBillingChecked=False, physicalDisconnect=False,
                hardwareListening=False, independentApprovals=0, signed=False, releaseApproved=False)


if __name__ == "__main__":
    result = verify()
    (ROOT/"target/single-pc-review.json").write_text(json.dumps(result, indent=2)+"\n", encoding="utf8")
    print("PASS local evidence only, no rights or field decisions")
