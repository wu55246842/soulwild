"""One local Windows playtest build. No publishing, lab stress, private saves or external models."""
import argparse,hashlib,json,os,shutil,socket,subprocess,sys,time,zipfile
from pathlib import Path
from package_audit import root,version
from upgrade_desktop import BASELINES,PATCH_30
if not __debug__:raise RuntimeError("Enable assertions")
tag=version.replace(".","").lstrip("0")
target=root/"target"
qa=root/"knowledge_base/qa"
base="Soulwild-"+version+"-playtest"
work=target/("run-"+version)
logs=("rc12-release","endure12","era1800","distance12")

def clean_env(source):
    allow=set("SYSTEMROOT WINDIR SYSTEMDRIVE PROGRAMDATA ALLUSERSPROFILE PROCESSOR_ARCHITECTURE COMMONPROGRAMFILES COMMONPROGRAMFILES(X86) COMMONPROGRAMW6432 COMSPEC PATHEXT PROGRAMFILES PROGRAMFILES(X86) PROGRAMW6432 USERPROFILE APPDATA LOCALAPPDATA RUSTUP_HOME RUSTUP_TOOLCHAIN CARGO_HOME LIB INCLUDE LIBPATH VCTOOLSINSTALLDIR VCINSTALLDIR WINDOWSSDKDIR TEMP TMP PATH DOTNET_ROOT NUGET_PACKAGES".split())
    env={k:v for k,v in source.items() if k.upper() in allow}
    env.update(TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432",CARGO_NET_OFFLINE="true",CARGO_BUILD_JOBS="1",
        RUST_TEST_THREADS="1",DOTNET_PROCESSOR_COUNT="1",DOTNET_CLI_TELEMETRY_OPTOUT="1",PYTHONUTF8="1",
        CARGO_ENCODED_RUSTFLAGS="\x1f".join([f"--remap-path-prefix={root}=game",
            f"--remap-path-prefix={Path.home()}=user","-C","strip=symbols"]))
    return env

def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()

def check():
    assert os.name=="nt" and sys.version_info>=(3,10)
    import psutil
    from build_lab import check_linker
    check_linker(clean_env(os.environ))
    assert psutil and all(shutil.which(n) for n in ("cargo","rustc","dotnet","ffmpeg","ffprobe","node"))
    assert (target/"guide-browser/node_modules/playwright-core/package.json").is_file()
    from rc_return import previous_blob
    previous_blob()
    assert len(BASELINES)>25
    for name,digest in {**BASELINES,30:PATCH_30}.values():
        f=root/"dist"/("Soulwild-"+name+".zip")
        with zipfile.ZipFile(f) as z:
            assert hashlib.sha256(z.read(f.stem+"/Engine.exe")).hexdigest()==digest,name
    assert not any(k in clean_env({"OPENROUTER_API_KEY":"sample","SOULWILD_TRIAL":"1","SW_TEST_ISLANDS":"1","GITHUB_TOKEN":"sample"}) for k in ("OPENROUTER_API_KEY","SOULWILD_TRIAL","SW_TEST_ISLANDS","GITHUB_TOKEN"))
    print("PASS",version,len(BASELINES),"migration baselines and local prerequisites",flush=True)

def fresh():
    paths=[root/"dist"/(base+ext) for ext in ("",".zip","-field-kit.zip")]
    paths.extend([work,target/("review-"+version),target/("journeys-"+version),target/("paired-"+version)])
    paths.extend(qa.glob(f"rc{tag}-*.json"))
    for path in paths:
        if path.exists():raise FileExistsError("Preserve existing run. Use another clean checkout or version: "+path.name)
    for port in [4388,*range(4390,4397),4399]:
        with socket.socket() as s:
            s.bind(("127.0.0.1",port))

def plan():
    py=[sys.executable,"-B"]
    rust=["--release","--offline","--locked","-j","1"]
    project="desktop/Soulwild.csproj"
    for i,(mode,name) in enumerate(zip(("long","endurance","generations","distance"),logs)):
        yield name,["cargo","test",*rust,*(["policy_matrix"] if i else []),"--","--test-threads=1","--nocapture"],dict(SW_MATRIX=mode,SW_MEMORIAL_FIXTURE="1")
        if i==0:yield "engine",["cargo","build",*rust],{}
    yield "restore",["dotnet","restore",project,"--locked-mode","--disable-parallel","-p:NuGetAudit=false"],{}
    yield "launcher",["dotnet","publish",project,"-c","Release","--no-restore","-m:1","-p:UseSharedCompilation=false",
        "-p:IncludeSourceRevisionInInformationalVersion=false","-o","target/steam-win"],{}
    yield "bundle",[*py,"desktop/steam_package.py","--tag","playtest"],{}
    yield "ui",["node","--v8-pool-size=1","tests/ui.cjs"],{}
    for suite in "brief controls study refresh mixer catalog reflection performance sunletters tidewilds".split():
        yield suite,[*py,"tests/"+suite+"_live.py"],{}
    yield "wild_campaign",[*py,"tests/tidewilds_campaign.py","--record"],{}
    for suite in ("matrix_report event_inventory package_audit rc_windows rc_story rc_return buildings_live rc_paired "
                  "rc_offline rc_budget rc_field rc_assets rc_screen rc_readiness").split():
        yield suite,[*py,"tests/"+suite+".py","--record"],{}
    yield "recheck",[*py,"tests/rc_readiness.py"],{}
    yield "viewer",[*py,"tests/rc_viewer.py","--create"],{}

def run():
    fresh()
    work.mkdir(parents=True)
    # Keep previous matrix logs here. Prior media remain in their own review folders.
    old=work/"previous"
    old.mkdir()
    for filename in [*(name+".log" for name in logs),"rc12-ui.json"]:
        path=target/filename
        if path.exists():shutil.copyfile(path,old/filename)
    env=clean_env(os.environ)
    ledger=work/"steps.jsonl"
    def step(name,cmd,extra):
        log=work/(name+".log")
        print("Starting",name,flush=True)
        start=time.monotonic()
        with log.open("xb") as f:
            p=subprocess.run(cmd,cwd=root,env={**env,**extra},stdout=f,stderr=subprocess.STDOUT)
        elapsed=round(time.monotonic()-start,2)
        row=dict(name=name,exit=p.returncode,seconds=elapsed,log=sha(log))
        with ledger.open("a",encoding="utf8") as f:f.write(json.dumps(row)+"\n")
        if p.returncode:raise SystemExit(f"{name} failed. Inspect {log.name} in {work.name}.")
        if name in logs:shutil.copyfile(log,target/log.name)
        print("PASS",name,elapsed,flush=True)
    for task in plan():step(*task)
    print(version,"Internal playtest complete. Release not approved.")

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--build-playtest",action="store_true")
    args=parser.parse_args()
    check()
    if args.build_playtest:run()
