"""24 scripted hours of ideal timer pulses, never 24 hours of physical uptime."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time
import zipfile
import psutil
from rc_intake import ROOT, master, sha
from build_lab import isolated, copy_project
from climate import engine


def simulate():
    board, files = master()
    manifest = json.loads(files["build-check.json"])
    version = manifest["version"]
    stem = f"Soulwild-{version}-playtest"
    assert "if fast { 10 } else { 420 }" in (ROOT / "src/server.rs").read_text("utf8")
    kernel = ROOT.joinpath("tests/fixtures/single_pc_clock.rs").read_bytes()
    with tempfile.TemporaryDirectory(dir=ROOT/"target", prefix="sim-time-") as tmp:
        stage = Path(tmp).resolve()
        src = stage / "game"
        copy_project(ROOT, src, manifest)
        # Instrument only the copy's tests. No test symbols in the shipped program.
        with (src / "tests/internal/society.rs").open("ab") as out:
            out.write(b"\n" + kernel + b"\n")
        env = isolated(stage)
        env.pop("SW_MATRIX")
        env.update(CARGO_PROFILE_TEST_DEBUG="0", CARGO_PROFILE_TEST_INCREMENTAL="false",
                   CARGO_PROFILE_TEST_OPT_LEVEL="1")
        command = ["cargo", "test", "--offline", "--locked", "-j", "1", "--no-run"]
        subprocess.run(command, cwd=src, env=env, check=True, timeout=900,
                       creationflags=subprocess.BELOW_NORMAL_PRIORITY_CLASS)
        test, = (src/"target/debug/deps").glob("soulwild-*.exe")
        command = [str(test), "virtual_day_rehearsal", "--test-threads=1", "--nocapture"]
        start = time.monotonic()
        samples = []
        with subprocess.Popen(command, cwd=src, env=env, stdout=subprocess.PIPE,
                              creationflags=subprocess.BELOW_NORMAL_PRIORITY_CLASS) as p:
            try:
                proc = psutil.Process(p.pid)
                while p.poll() is None:
                    if time.monotonic() - start > 300:
                        raise TimeoutError("virtual day exceeded five-minute execution limit")
                    try:
                        samples.append(proc.memory_info().private)
                    except psutil.NoSuchProcess:
                        break
                    time.sleep(.25)
                log = p.stdout.read()
                assert p.wait(timeout=5) == 0 and b"1 passed; 0 failed" in log, log[-350:]
            finally:
                if p.poll() is None:
                    p.kill()
        seconds = round(time.monotonic()-start, 2)
        result = json.loads((src/"clock.json").read_bytes())
        assert result["simulatedSeconds"] == 86400 and result["reloads"] == 25
        assert sum(result["stepsBySpeed"]) == result["tick"] and result["tick"] > 600000
        print("PASS virtual day", result["tick"], "steps in", seconds, "seconds", flush=True)
        exe = stage / "Engine.exe"
        bundle = ROOT / "dist" / (stem+".zip")
        assert sha(bundle.read_bytes()) == manifest["archive"]
        with zipfile.ZipFile(bundle) as z:
            blob = z.read(stem + "/Engine.exe")
        assert sha(blob) == manifest["engine"]
        exe.write_bytes(blob)
        baseline = json.loads((src / "check.slot1.json").read_bytes())
        profile = stage / "profile"
        profile.mkdir()
        env = {k: v for k, v in os.environ.items() if k in ("SYSTEMROOT", "WINDIR", "PATH")}
        env.update(TEMP=tmp, TMP=tmp, LOCALAPPDATA=str(profile), SOULWILD_TEST_DIR=str(src),
                   RUST_MIN_STACK="33554432", TOKIO_WORKER_THREADS="1")
        with engine(exe, stage, env) as call:
            call("Load", slot=1, backup=0, pause=True)
            s = call()
            assert s["voyage"] == baseline["voyage"] and s["tick"] == result["tick"] and not s["speed"]
            perf = json.loads(subprocess.check_output(["node", "--v8-pool-size=1", "tests/performance_browser.cjs"],
                                                      cwd=ROOT, env=dict(env, **{k:v for k,v in os.environ.items()
                                                      if k.upper() in ("PROGRAMFILES", "PROGRAMFILES(X86)", "USERPROFILE")}),
                                                      timeout=65))
            final = call()
            assert not final["speed"] and final["tick"] > result["tick"]
        with engine(exe, stage, env) as call:
            call("Load", slot=1, backup=0, pause=True)
            assert call()["voyage"] == final["voyage"]
        result.update(version=version, engine=manifest["engine"], archive=manifest["archive"],
                      driver=sha(Path(__file__).read_bytes()), instrument=sha(kernel),
                      actualRunSeconds=seconds, wallClockSoak=False, fullServerAutosaveCadence=False,
                      testProcessPrivateBytes=dict(first=samples[0], peak=max(samples), last=samples[-1], count=len(samples)),
                      headlessEdge1080=perf, finalTick=final["tick"], cloudCalls=0, coldStartsMatched=2,
                      releaseApproved=False)
        return result


if __name__ == "__main__":
    result = simulate()
    (ROOT / "target/single-pc-clock.json").write_text(json.dumps(result, indent=2)+"\n", encoding="utf8")
    print("PASS cold reads and keyboard controls on the packaged engine")
