"""One Windows host, separate disposable LOCALAPPDATA roots. Never use MSI or a real account."""
import http.client
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import tempfile
import time
import zipfile
import psutil
from rc_intake import ROOT, QA, master, sha
from rc_return import previous, known


def install(package, folder):
    assert not folder.exists()
    stem = package.stem
    expected = json.loads((QA / ("rc"+stem.split("-")[1].replace(".", "").lstrip("0")+"-package.json")).read_bytes())
    assert sha(package.read_bytes()) == expected["zipSha256"]
    members = {"Soulwild.exe", "Engine.exe", "PLAY.txt", "LICENSE.txt", "ThirdParty.txt"}
    folder.mkdir()
    with zipfile.ZipFile(package) as z:
        assert sorted(z.namelist()) == sorted(stem+"/"+s for s in members)
        for member in members:
            blob = z.read(stem+"/"+member)
            assert sha(blob) == expected["files"][member]
            (folder / member).write_bytes(blob)
    return folder / "Engine.exe"


def play(exe, data, seeds, fresh=False, interrupt=False):
    env = {k:v for k,v in os.environ.items() if k.upper() in ("SYSTEMROOT","WINDIR")}
    env.update(LOCALAPPDATA=str(data), TEMP=str(data), TMP=str(data), RUST_MIN_STACK="33554432",
               TOKIO_WORKER_THREADS="1")
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 4390))
    origin = "http://127.0.0.1:4390"
    client = http.client.HTTPConnection("127.0.0.1", 4390, timeout=8)
    start = time.perf_counter()
    with subprocess.Popen([exe, "--desktop"], env=env, cwd=exe.parent, stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, creationflags=subprocess.CREATE_NO_WINDOW) as proc:
        try:
            assert any(line.strip() == f"Soulwild {origin}/".encode() for line in proc.stdout)
            sockets = psutil.Process(proc.pid)
            samples = 0

            def call(action=None, **kwargs):
                nonlocal samples
                assert proc.poll() is None
                body = json.dumps(dict(action=action, **kwargs)).encode() if action else None
                client.request("POST" if action else "GET", "/command" if action else "/state", body,
                               {"Origin":origin, "Content-Type":"application/json"})
                res = client.getresponse()
                state = json.loads(res.read())
                assert res.status == 200 and state["saved"]
                if not action:
                    assert state["desktop"] and not state["cloud"]["active"]
                    assert state["cloud"]["stats"]["calls"] == state["cloud"]["stats"]["usd"] == 0
                    rows = sockets.net_connections(kind="inet")
                    assert rows and all(tuple(r.laddr) == ("127.0.0.1",4390) and
                                        (not r.raddr or tuple(r.raddr) == client.sock.getsockname()) for r in rows)
                    samples += 1
                return state

            assert not call()["speed"]
            launch_ms = round((time.perf_counter() - start)*1000, 1)
            duplicate = subprocess.run([exe, "--desktop"], env=env, cwd=exe.parent, capture_output=True,
                                       input=b"", creationflags=subprocess.CREATE_NO_WINDOW, timeout=10)
            assert duplicate.returncode == 0 and b"Port in use" in duplicate.stdout
            slots = []
            for slot, seed in enumerate(seeds, 1):
                start = time.perf_counter()
                if fresh:
                    call("Begin", slot=slot, seed=seed, difficulty=1, auto=False, roles=[0,1,2],
                         expeditions=True, delegate_letters=True, livelihoods=True, villages=True, society=True)
                    v = call()["voyage"]
                    call("Decide", instance=v["id"], revision=0, command=f"test-{slot}", choice=slot % 2)
                    call("Speed", value=0)
                else:
                    call("Load", slot=slot, backup=0, pause=True)
                s = call()
                assert s["slot"] == slot and s["seed"] == seed and not s["speed"]
                assert [r["choice"] for r in s["voyage"]["history"]] == [slot % 2]
                assert s["voyage"]["living"]["villages"]["society"]
                slots.append(dict(seed=seed, tick=s["tick"], state=sha(json.dumps(s["voyage"], sort_keys=True).encode()),
                                  ms=round((time.perf_counter()-start)*1000, 1)))
            if not interrupt:
                call("Quit")
            client.close()
            proc.stdin.close()
            assert proc.wait(timeout=10) == 0
            return dict(launchToFirstStateMs=launch_ms, slots=slots, duplicateRejected=True,
                        socketSamples=samples, launcherPipeClosed=interrupt)
        finally:
            client.close()
            if proc.poll() is None:
                proc.kill()


def digests(folder):
    return {p.relative_to(folder).as_posix():sha(p.read_bytes()) for p in folder.rglob("*") if p.is_file()}


def run():
    board, _ = master()
    build = board["blank"]
    current = ROOT/"dist"/("Soulwild-"+build["version"]+"-playtest.zip")
    old = ROOT/"dist"/("Soulwild-"+previous+"-playtest.zip")
    reports = []
    with tempfile.TemporaryDirectory(prefix="sw-desktop-sim-") as temp:
        stage = Path(temp).resolve()
        for code, seeds in (("A", [741, 19, 49283]), ("乙 B", [0, 4294967295, 7])):
            root = stage / code
            root.mkdir()
            profile = root/"profile"
            profile.mkdir()
            original = install(old, root/"prior")
            assert sha(original.read_bytes()) == known
            present = root/"current"
            exe = install(current, present)
            assert sha(exe.read_bytes()) == build["engine"]
            install_hashes = digests(present)
            with tempfile.TemporaryDirectory(dir=root) as clean:
                initial = play(exe, Path(clean), seeds, fresh=True, interrupt=True)
                restart = play(exe, Path(clean), seeds)
                assert [x["state"] for x in initial["slots"]] == [x["state"] for x in restart["slots"]]
            prior = play(original, profile, seeds, fresh=True)
            saves = profile/"Soulwild"/"saves"
            assert all((saves/f"world.slot{i}.json").is_file() for i in (1,2,3))
            copy = root/"pre-update"
            shutil.copytree(profile, copy)
            upgrade = play(exe, profile, seeds)
            rollback = play(original, copy, seeds)
            assert [x["state"] for x in prior["slots"]] == [x["state"] for x in rollback["slots"]]
            assert digests(present) == install_hashes
            before = digests(saves)
            assert present.resolve() == stage/code/"current" and present.parent.resolve() == root
            for name in install_hashes:
                (present/name).unlink()
            present.rmdir()
            assert not present.exists() and digests(saves) == before
            reinstalled = play(install(current, present), profile, seeds)
            assert [x["state"] for x in upgrade["slots"]] == [x["state"] for x in reinstalled["slots"]]
            reports.append(dict(profile=code[-1], clean=initial, restart=restart, prior=prior, upgraded=upgrade,
                                rollback=rollback, reinstalled=reinstalled, savesPreserved=True))
            if len(reports) == 1:
                first = digests(saves)
        assert digests(stage/"A/profile/Soulwild/saves") == first
    return dict(version=build["version"], engine=build["engine"], archive=build["archive"],
                driver=sha(Path(__file__).read_bytes()), previous=previous, profiles=reports,
                separateRoots=True, sharedWindowsUser=True, cleanMachinesTested=0, engineDesktopMode=True,
                nativeLauncherExercised=False, cloudCalls=0, physicalDisconnect=False, releaseApproved=False)


if __name__ == "__main__":
    result = run()
    (ROOT/"target/single-pc-desktop.json").write_text(json.dumps(result,indent=2)+"\n", encoding="utf8")
    print("PASS two desktop roots, 3 slots each, pipe closure, restart, upgrades, rollback, uninstall and re-install")
