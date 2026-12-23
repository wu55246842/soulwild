"""Restricted single-PC replay. Separate scratch compiler inputs, no field receipts."""
import io
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time
import zipfile
import psutil
from rc_intake import ROOT, QA, master, sha
from build_lab import copy_project, isolated, check_linker, execute, inspect_log


def simulate():
    board, files = master()
    manifest = json.loads(files["build-check.json"])
    version = manifest["version"]
    prefix = "rc" + version.replace(".", "").lstrip("0")
    handoff = json.loads((QA / (prefix + "-handoff.json")).read_bytes())
    name = "lab/engine-source.zip"
    data = (ROOT / "dist" / f"Soulwild-{version}-internal" / name).read_bytes()
    assert handoff["engine"] == manifest["engine"] and sha(data) == handoff["files"][name]
    checked = execute(ROOT, manifest, None)
    assert checked["status"] == "inputs-checked"
    report = dict(version=version, engine=manifest["engine"], source=sha(data), kit=board["kit"],
                  files=len(manifest["sources"]), crates=len(manifest["deps"]), jobs=1,
                  mode="local-rebuild", independentBuild=False, releaseApproved=False, runs=[])
    with tempfile.TemporaryDirectory(dir=ROOT / "target", prefix="sim-compile-") as tmp:
        stage = Path(tmp).resolve()
        src = stage / "source"
        with zipfile.ZipFile(io.BytesIO(data)) as z:
            for rel, digest in manifest["sources"].items():
                f = src / rel
                payload = z.read("game/" + rel)
                assert sha(payload) == digest
                f.parent.mkdir(parents=True, exist_ok=True)
                f.write_bytes(payload)
        game = stage / "game"
        copy_project(src, game, manifest)
        env = isolated(stage)
        env.pop("SW_MATRIX")
        env.update(RUST_TEST_THREADS="1", CARGO_ENCODED_RUSTFLAGS="\x1f".join([
            "--remap-path-prefix=" + str(game) + "=game", "--remap-path-prefix=" + str(Path.home()) + "=user",
            "-C", "strip=symbols"]))
        check_linker(env)
        for name in ("cargo", "rustc"):
            report[name] = subprocess.check_output([name, "-V"], cwd=game, env=env).decode().strip()

        def run(label, command, timeout):
            print(label, flush=True)
            start = time.monotonic()
            p = subprocess.run(command, cwd=game, env=env, stdout=subprocess.PIPE,
                               stderr=subprocess.STDOUT, timeout=timeout,
                               creationflags=subprocess.BELOW_NORMAL_PRIORITY_CLASS)
            row = dict(step=label, seconds=round(time.monotonic()-start, 2),
                       code=p.returncode, digest=sha(p.stdout))
            print(row, flush=True)
            if p.returncode:
                (ROOT / "target" / ("single-pc-" + label + ".log")).write_bytes(p.stdout)
                raise RuntimeError(label + " failed, local error log in target")
            report["runs"].append(row)
            return p.stdout

        compile_args = ["cargo", "test", "--offline", "--locked", "--release", "-j", "1", "--no-run"]
        run("compile", compile_args, 1000)
        exe, = (game / "target/release/deps").glob("soulwild-*.exe")
        report["binary"] = sha(exe.read_bytes())
        # Keep even the two-worker scheduling rehearsal on ONE logical CPU.
        current = psutil.Process()
        original = current.cpu_affinity()
        try:
            current.cpu_affinity([original[-1]])
            assert len(current.cpu_affinity()) == 1
            for label, workers in (("serial", 1), ("interleaved", 2), ("serialAgain", 1)):
                assert sha(exe.read_bytes()) == report["binary"]
                output = run(label, [str(exe), "--test-threads=" + str(workers), "--color=never"], 900)
                count = inspect_log(output, manifest["expected"])
                report["runs"][-1].update(passed=count, ignored=len(manifest["expected"])-count,
                                           logicalCpus=1, workers=workers)
        finally:
            current.cpu_affinity(original)
        return report


if __name__ == "__main__":
    result = simulate()
    result["driver"] = sha(Path(__file__).read_bytes())
    (ROOT / "target/single-pc-build.json").write_text(json.dumps(result, indent=2)+"\n", encoding="utf8")
    print("PASS local rebuild and 1/2/1 scheduling on one logical processor")
