"""Re-run the offline packaged Windows checks, without operating on real saves or publishing.
Usage after a release build, launcher publish and preview assembly:
    python -B tests/rc_windows.py [--record|--check]
"""
import argparse,hashlib,json,os,subprocess,sys
from pathlib import Path
from package_audit import root,version,save_format,audit
from upgrade_desktop import BASELINES,SCHEMA,PATCH_30

if not __debug__:raise RuntimeError("Enable assertions")

def verify():
    assert SCHEMA==save_format
    stage=root/f"dist/Soulwild-{version}-playtest"
    exe=stage/"content/Engine.exe"
    evidence=audit(stage)
    expected=evidence["zipSha256"]
    env={k:v for k,v in os.environ.items() if not any(word in k.upper() for word in
        ("TOKEN","SECRET","KEY","PASSWORD","SOULWILD","STEAM","OPENROUTER","SW_PROBE"))}
    env.update(TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432",CARGO_BUILD_JOBS="1",RUST_TEST_THREADS="1",
               PYTHONUTF8="1",DOTNET_CLI_TELEMETRY_OPTOUT="1")
    def run(test,*args):
        command=["node"] if test.endswith(".cjs") else [sys.executable,"-B"]
        subprocess.run([*command,"tests/"+test,*args],cwd=root,env=env,check=True,timeout=175)
    run("steam_live.py")
    baselines={**BASELINES,30:PATCH_30}
    for prior in sorted(baselines):run("upgrade_desktop.py","--v"+str(prior))
    run("desktop-engine.cjs",exe)
    run("webview_host.py",exe)
    run("preflight.py")
    run("snapshot_live.py",exe)
    assert audit(stage)==evidence
    print("PASS Windows",version,"sha256",expected)
    return {"version":version,"saveFormat":save_format,"zipSha256":expected,"offlineOnly":True,
            "previewOnly":True,"realPlatformTested":False,"cleanMachinesTested":0,"wallClockSoak":False,
            "checks":["simulated Steam profiles","isolated three-slot upgrade and rollback","desktop restart",
                      "instrumented WebView2 host","borderless restore and opt-in background pause","startup guard","snapshot restore across three interruptions"],
            "baselines":[{"schema":s,"build":v,"engineSha256":h,"slots":3} for s,(v,h) in sorted(baselines.items())],
            "scripts":{n:hashlib.sha256((root/"tests"/n).read_bytes()).hexdigest() for n in (
                "rc_windows.py","package_audit.py","steam_live.py","upgrade_desktop.py","desktop_update.py",
                "desktop-engine.cjs","webview_host.py","preflight.py","snapshot_live.py","inventory.py")}}

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    mode=parser.add_mutually_exclusive_group()
    mode.add_argument("--record",action="store_true")
    mode.add_argument("--check",action="store_true")
    args=parser.parse_args()
    report=verify()
    dst=root/f"knowledge_base/qa/rc{version.replace('.','').lstrip('0')}-windows.json"
    if args.record:dst.write_bytes((json.dumps(report,indent=2)+"\n").encode())
    if args.check:assert json.loads(dst.read_bytes())==report
