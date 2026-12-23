"""Ten isolated scripted journeys with actual clicks. Never fabricate human scores."""
from concurrent.futures import ThreadPoolExecutor
import io
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time
from urllib import request
import zipfile
from rc_intake import ROOT, QA, master, sha


def route(i, exe, script, folder):
    wide = i % 2
    n = i // 2 % 4
    w, h = ((1920, 1080) if i % 4 == 1 else (1280, 720)) if wide else (
        (960, 640) if i % 4 == 0 else (1280, 800))
    lang = "zh" if i in (0, 3, 4, 7, 9) else "en"
    font = (i // 2) % 3 if not wide else (i // 2 + 2) % 3
    origin = "http://127.0.0.1:" + ("4396" if wide else "4393")
    profile = folder / f"script-{i+1}"
    (profile / "target").mkdir(parents=True)
    env = {k: v for k, v in os.environ.items() if k.upper() in
           ("SYSTEMROOT", "WINDIR", "PATH", "PROGRAMFILES", "PROGRAMFILES(X86)", "USERPROFILE")}
    env.update(TEMP=str(profile), TMP=str(profile), SOULWILD_TEST_DIR=str(profile),
               LOCALAPPDATA=str(profile), TOKIO_WORKER_THREADS="1", RUST_MIN_STACK="33554432",
               SW_PLAYWRIGHT=str(ROOT / "target/guide-browser/node_modules/playwright-core"))
    http = request.build_opener(request.ProxyHandler({}))
    flags = ["--test-world", "--fast", "--soak", "--quest-test" if wide else "--rescue-test"]
    start = time.perf_counter()
    with subprocess.Popen([exe, *flags], cwd=profile, env=env, stdout=subprocess.PIPE,
                          creationflags=subprocess.CREATE_NO_WINDOW) as proc:
        try:
            assert any(line.strip() == f"Soulwild {origin}/".encode() for line in proc.stdout)

            def call(action=None, **kwargs):
                assert proc.poll() is None
                body = json.dumps(dict(action=action, **kwargs)).encode() if action else None
                req = request.Request(origin + ("/command" if body else "/state"), body,
                                      {"Origin": origin, "Content-Type": "application/json"})
                with http.open(req, timeout=10) as res:
                    s = json.load(res)
                assert s["saved"]
                if not action:
                    assert not s["cloud"]["active"] and not s["cloud"]["stats"]["calls"]
                return s

            assert not call()["voyage"]
            cmd = ["node", "--v8-pool-size=1", str(script), lang, str(w), str(h), str(font), str(n)]
            result = json.loads(subprocess.check_output(cmd, cwd=profile, env=env, timeout=180))
            state = call()
            v = state["voyage"]
            decisions = [a["choice"] for a in v["history"]]
            assert v["event"] == 25 and not v["auto"] and len(decisions) == 24
            assert decisions == result["decisions"] and decisions[6] == n and v["ending"] == decisions[-1]
            assert sum(x["stage"] == "Done" for x in v["rescues"]) == 3
            assert sum(x["closed"] is not None for x in v["journal"]["missions"]) == 6
            assert sum(x["closed"] is not None for x in v["alerts"]) == 5
            assert len(v["encounters"]) == 2
            call("Load", slot=1, backup=0, pause=True)
            after = call()
            assert not after["speed"] and after["voyage"] == v
            call("Quit")
            assert proc.wait(timeout=8) == 0
        finally:
            if proc.poll() is None:
                proc.kill()
    print("PASS script", i+1, lang, w, h, font, n, v["ending"], flush=True)
    return dict(script=i+1, language=lang, width=w, height=h, font=font, seed=state["seed"],
                steps=result["steps"], decisions=decisions, ending=v["ending"], reloadMatched=True,
                automatedSeconds=round(time.perf_counter()-start, 2), edge=result["edge"], cloudCalls=0)


def run():
    board, _ = master()
    build = board["blank"]
    version = build["version"]
    stem = f"Soulwild-{version}-playtest"
    bundle = (ROOT / "dist" / (stem+".zip")).read_bytes()
    assert sha(bundle) == build["archive"]
    script = ROOT / "tests/screen_browser.cjs"
    tag = version.replace(".", "").lstrip("0")
    screen = json.loads((QA / f"rc{tag}-screen.json").read_bytes())
    assert sha(script.read_bytes()) == screen["scripts"][script.name]
    with tempfile.TemporaryDirectory(prefix="sw-clicks-") as tmp:
        folder = Path(tmp)
        exe = folder / "Engine.exe"
        with zipfile.ZipFile(io.BytesIO(bundle)) as z:
            blob = z.read(stem + "/Engine.exe")
        assert sha(blob) == build["engine"]
        exe.write_bytes(blob)
        # The generic screenshot tour falls back to the first enabled button.
        # This tour buys repairs in E03 and must actually click the split in E07.
        source = script.read_text("utf8")
        marker = "const i=e===24?[0,2,1,2][n]:e===7?n:n%2;"
        assert source.count(marker) == 1
        script = folder / "route.cjs"
        script.write_text(source.replace(marker, """
        const i=e===24?[0,2,1,2][n]:e===7?n:(n===3&&e===3?0:n%2);
        if(n===3&&e===3&&!await choices.nth(0).isEnabled()){
          await loc("#paper>button").filter({hasText:/Borrow missing goods|赊借差额物资/}).first().click();
          await page.waitForFunction(()=>game.options[0].enabled);
        }
        if(e===7)assert.ok(await choices.nth(i).isEnabled(),"Requested storm option unavailable");
        """), encoding="utf8")
        controller = sha(script.read_bytes())

        def lane(index):
            order = (6, 7, 2, 3, 4, 5, 8, 9, 0, 1)
            return [route(i, exe, script, folder) for i in order[index::2]]

        with ThreadPoolExecutor(max_workers=2) as pool:
            runs = sorted(sum(pool.map(lane, (0, 1)), []), key=lambda r: r["script"])
    assert len(runs) == 10 and {r["ending"] for r in runs} == {0, 1, 2}
    assert {r["decisions"][6] for r in runs} == set(range(4))
    return dict(version=version, engine=build["engine"], archive=build["archive"],
                driver=sha(Path(__file__).read_bytes()), controller=controller,
                mode="scripted-headless-edge", accelerated=True, humanParticipants=0,
                guidanceScore=None, understandingScore=None, continuationScore=None, releaseApproved=False,
                runs=runs)


if __name__ == "__main__":
    report = run()
    (ROOT / "target/single-pc-routes.json").write_text(json.dumps(report, indent=2)+"\n", encoding="utf8")
    print("PASS ten scripted journeys, four E07 choices and three endings")
