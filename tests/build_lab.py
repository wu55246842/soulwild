"""Soulwild Windows build comparison. Use --run-lab only on a separate disposable build machine."""
import argparse,hashlib,json,os,re,subprocess,tempfile,time
from pathlib import Path
if not __debug__: raise RuntimeError("Enable Python assertions")
HERE=Path(__file__).resolve().parent
def sha(data):return hashlib.sha256(data).hexdigest()
def require(ok,message):
    if not ok:raise ValueError(message)

def copy_project(root,dest,manifest):
    # Copy just the listed, validated compiler inputs into a new directory.
    dest.mkdir(exist_ok=False)
    for rel,digest in manifest["sources"].items():
        require(re.fullmatch(r"(?:Cargo\.(?:lock|toml)|(?:src|tests/internal)/[a-z0-9_]+\.rs|ui/(?:index\.html|voyage\.css|(?:story|voyage|locale)\.js))",rel),rel)
        path=root/rel
        require(path.resolve()==path and path.is_file(),rel)
        data=path.read_bytes()
        require(sha(data)==digest,"Source mismatch "+rel)
        target=dest/rel
        target.parent.mkdir(exist_ok=True,parents=True)
        with target.open("xb") as f:f.write(data)
    require((dest/"Cargo.lock").exists() and (dest/"src/main.rs").exists(),"Missing build inputs")

def isolated(tmp):
    allow="SYSTEMROOT WINDIR PATH SYSTEMDRIVE PROGRAMDATA ALLUSERSPROFILE PROCESSOR_ARCHITECTURE COMMONPROGRAMFILES COMMONPROGRAMFILES(X86) COMMONPROGRAMW6432 COMSPEC PATHEXT PROGRAMFILES PROGRAMFILES(X86) PROGRAMW6432 USERPROFILE APPDATA LOCALAPPDATA RUSTUP_HOME RUSTUP_TOOLCHAIN CARGO_HOME LIB INCLUDE LIBPATH VCTOOLSINSTALLDIR VCINSTALLDIR WINDOWSSDKDIR".split()
    env={k:v for k,v in os.environ.items() if k.upper() in allow}
    env.update(TEMP=str(tmp),TMP=str(tmp),CARGO_NET_OFFLINE="true",CARGO_BUILD_JOBS="1",TOKIO_WORKER_THREADS="1",
               RUST_MIN_STACK="33554432",CARGO_TERM_COLOR="never",SW_MATRIX="long")
    return env

def check_linker(env):
    # Detect a PATH collision with Unix link.exe or absent SDK libraries before a lengthy build.
    with tempfile.TemporaryDirectory(prefix="sw-link-") as scratch:
        folder=Path(scratch)
        (folder/"check.rs").write_text("fn main() {}\n",encoding="ascii")
        p=subprocess.run(["rustc","--edition","2021","--target","x86_64-pc-windows-msvc","check.rs","-o","check.exe"],
            cwd=folder,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=45)
        require(p.returncode==0 and (folder/"check.exe").is_file(),"MSVC link probe failed. Check Visual Studio, SDK, ProgramData and PATH collisions.")

def inspect_log(data,expected):
    text=data.decode("utf8").replace("\r","")
    rows=re.findall(r"^test ([A-Za-z0-9_:]+) \.\.\. (ok|ignored)\b",text,re.M)
    require(sorted(rows)==sorted(expected.items()),"Incomplete or different case results")
    totals=re.findall(r"^test result: ok\. (\d+) passed; 0 failed; (\d+) ignored; 0 measured; 0 filtered out;",text,re.M)
    require(totals==[(str(len(rows)-2),"2")],"Unexpected totals")
    return len(rows)-2

def execute(source,manifest,out,lab=False):
    require(os.name=="nt","Windows required")
    require(sha(Path(__file__).read_bytes())==manifest["runner"],"Runner mismatch")
    if lab:
        require(out is not None and not out.exists(),"Use a new output directory")
        out.mkdir()
    with tempfile.TemporaryDirectory(prefix="sw-rust-") as tmp:
        tmp=Path(tmp).resolve()
        env=isolated(tmp)
        project=tmp/"game"
        copy_project(source.resolve(),project,manifest)
        state=dict(version=manifest["version"],archive=manifest["archive"],engine=manifest["engine"],
                   manifest=sha(json.dumps(manifest,sort_keys=True).encode()),runs=[],releaseApproved=False,
                   status="incomplete",mode="build-comparison" if lab else "inputs-only")
        def save():
            if lab:
                (out/"session.tmp").write_bytes((json.dumps(state,indent=2)+"\n").encode())
                (out/"session.tmp").replace(out/"session.json")
        def command(label,args):
            row=dict(step=label)
            state["runs"].append(row)
            save()
            start=time.monotonic()
            p=subprocess.run(args,env=env,cwd=project,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            row.update(seconds=round(time.monotonic()-start,3),code=p.returncode,hex="0x%08X"%(p.returncode & 0xffffffff),digest=sha(p.stdout))
            if lab:(out/(label+".log")).write_bytes(p.stdout)
            save()
            require(not p.returncode,label+" exited with "+row["hex"])
            return p.stdout
        for name in ("rustc","cargo"):
            info=command(name,[name,"-Vv"]).decode()
            require("x86_64-pc-windows-msvc" in info,name+" must target Windows x64 MSVC")
        # With no dependencies bundled, this must fail if the registry cache is incomplete.
        data=command("metadata",["cargo","metadata","--format-version=1","--offline","--locked","--filter-platform","x86_64-pc-windows-msvc"])
        graph=json.loads(data)
        packages=[p for p in graph["packages"] if p["source"]]
        files={}
        for p in packages:
            base=Path(p["manifest_path"]).parent
            key=p["name"]+" "+p["version"]
            file=base.parents[2]/"cache"/base.parent.name/(base.name+".crate")
            require(key not in files,key)
            files[key]=sha(file.read_bytes())
        require(files==manifest["deps"],"Dependency mismatch")
        if lab:
            check_linker(env)
            env["CARGO_ENCODED_RUSTFLAGS"]="\x1f".join(["--remap-path-prefix="+str(project)+"=game",
                "--remap-path-prefix="+str(Path.home())+"=user","-C","strip=symbols"])
            command("compile",["cargo","test","--offline","--locked","--release","-j","1","--no-run"])
            binaries=list((project/"target/release/deps").glob("soulwild-*.exe"))
            require(len(binaries)==1,"Expected one test executable")
            exe=binaries[0]
            state["testBinary"]=sha(exe.read_bytes())
            for mode,n in [("serial",1),("parallel",2),("serial_again",1)]:
                require(sha(exe.read_bytes())==state["testBinary"],"Test executable changed")
                data=command(mode,[str(exe),"--test-threads="+str(n),"--color=never"])
                inspect_log(data,manifest["expected"])
                state["runs"][-1]["casesVerified"]=True
                save()
            state["status"]="needs-independent-review"
        else:state["status"]="inputs-checked"
        save()
        return state

def review(manifest,out):
    state=json.loads((out/"session.json").read_bytes())
    require(state["mode"]=="build-comparison" and state["status"]=="needs-independent-review" and state["releaseApproved"] is False,"Not a completed comparison")
    require(state["manifest"]==sha(json.dumps(manifest,sort_keys=True).encode()),"Different manifest")
    for name in ("version","archive","engine"):require(state[name]==manifest[name],name)
    require(re.fullmatch("[a-f0-9]{64}",state["testBinary"]),"Missing binary fingerprint")
    names=["rustc","cargo","metadata","compile","serial","parallel","serial_again"]
    require([r["step"] for r in state["runs"]]==names,"Missing or reordered runs")
    for r in state["runs"]:
        data=(out/(r["step"]+".log")).read_bytes()
        require(r["digest"]==sha(data) and r["code"]==0 and r["hex"]=="0x00000000",r["step"])
        if r["step"] in names[-3:]:
            require(r["casesVerified"] is True,"Missing result")
            inspect_log(data,manifest["expected"])
    return "Results internally consistent. Independent verification remains required."

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    action=parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--check",type=Path,metavar="SOURCE")
    action.add_argument("--run-lab",type=Path,metavar="SOURCE")
    action.add_argument("--review",type=Path,metavar="LOGS")
    parser.add_argument("--out",type=Path)
    args=parser.parse_args()
    manifest=json.loads((HERE/"build-check.json").read_bytes())
    if args.review:print(review(manifest,args.review))
    else:
        result=execute(args.check or args.run_lab,manifest,args.out,args.run_lab is not None)
        print(result["version"],result["status"])
