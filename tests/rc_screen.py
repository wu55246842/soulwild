"""Run twelve click-throughs in real headless Edge using the local Windows ZIP.
No synthetic command shortcuts or real profiles. Inspect the screenshots locally.
"""
import argparse,hashlib,json,os,subprocess,tempfile,zipfile
from pathlib import Path
from urllib import request
from package_audit import root,version,save_format
if not __debug__:raise RuntimeError("Enable assertions")
def sha(b):return hashlib.sha256(b).hexdigest()
def digest(path):return sha(path.read_bytes())
def configs():
    return [(l,w,h,f,(j*2+f)%4) for l in ("zh","en") for j,(w,h) in enumerate(((960,640),(1280,800))) for f in range(3)]
def exercise(folder,exe,config):
    origin="http://127.0.0.1:4393"
    env={k:v for k,v in os.environ.items() if k.upper() in ("SYSTEMROOT","WINDIR","PATH","PROGRAMFILES","PROGRAMFILES(X86)","USERPROFILE","SW_PLAYWRIGHT")}
    env.update(TEMP=str(folder),TMP=str(folder),SOULWILD_TEST_DIR=str(folder),LOCALAPPDATA=str(folder),
           TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    http=request.build_opener(request.ProxyHandler({}))
    flags=["--test-world","--fast","--soak","--rescue-test"]
    with subprocess.Popen([exe,*flags],cwd=folder,env=env,stdout=subprocess.PIPE,creationflags=subprocess.CREATE_NO_WINDOW) as proc:
        try:
            assert any(line.strip()==f"Soulwild {origin}/".encode() for line in proc.stdout)
            def call(action=None):
                assert proc.poll() is None
                req=request.Request(origin+("/command" if action else "/state"),b'{"action":"Quit"}' if action else None,
                  {"Origin":origin,"Content-Type":"application/json"})
                with http.open(req,timeout=8) as res:r=json.load(res)
                assert r["saved"]
                return r
            assert not call()["voyage"]
            cmd=["node","--v8-pool-size=1","tests/screen_browser.cjs",*map(str,config)]
            row=json.loads(subprocess.check_output(cmd,cwd=root,env=env,timeout=125))
            s=call()
            assert not s["cloud"]["active"] and s["cloud"]["stats"]["calls"]==0
            v=s["voyage"]
            assert v["event"]==25 and v["living"]["villages"]["society"] and not v["auto"]
            assert len(v["alerts"])==5 and all(a["closed"] is not None for a in v["alerts"])
            assert len(v["rescues"])==3 and all(a["stage"]=="Done" for a in v["rescues"])
            assert len(v["journal"]["missions"])==6 and all(m["closed"] for m in v["journal"]["missions"])
            assert len(v["encounters"])==2
            call("Quit")
            assert proc.wait(timeout=7)==0
        finally:
            if proc.poll() is None:proc.kill()
    saved=json.loads((folder/"check.slot1.json").read_bytes())
    assert saved["schema"]==s["saveFormat"]==row["format"]==save_format
    assert row["decisions"]==[a["choice"] for a in saved["voyage"]["history"]]==[a["choice"] for a in v["history"]]
    assert row["decisions"][-1]==v["ending"]==saved["voyage"]["ending"]
    shots={name:digest(root/"target"/("screen-"+name)) for name in row.pop("shots")}
    print("PASS Edge",*config,"steps",row["steps"],"ending",v["ending"],flush=True)
    return dict(**row,ending=v["ending"],screenshots=shots,calls=0,tick=s["tick"])

def validate(doc,engine,archive):
    assert doc["version"]==version and doc["saveFormat"]==save_format
    assert doc["engine"]==engine and doc["archive"]==archive
    assert doc["scripts"]=={n:digest(root/"tests"/n) for n in ("screen_browser.cjs","rc_screen.py")}
    assert doc["headlessEdge"] and doc["accelerated"] and not doc["humanReview"] and not doc["listeningTest"]
    rows=doc["runs"]
    assert [(r["lang"],r["width"],r["height"],r["font"],r["route"]) for r in rows]==configs()
    for lang in ("zh","en"):
        assert {r["ending"] for r in rows if r["lang"]==lang}=={0,1,2}
    for r in rows:
        assert r["format"]==save_format and r["calls"]==0 and r["steps"]>=48
        assert len(r["decisions"])==24 and r["decisions"][-1]==r["ending"]==[0,2,1,2][r["route"]]
        assert len(set(r["screenshots"].values()))==4 and all(len(h)==64 for h in r["screenshots"].values())
        assert set(r["screenshots"])=={f'{r["lang"]}-{r["width"]}-{r["font"]}-{code}.png' for code in ("start","rescue","pick","end")}

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("--record",action="store_true")
    parser.add_argument("--debug",action="store_true")
    parser.add_argument("--single",type=int,choices=range(12))
    args=parser.parse_args()
    if args.record:assert not args.debug and args.single is None
    bundle=root/"dist"/f"Soulwild-{version}-playtest.zip"
    if args.debug:raw=(root/"target/debug/soulwild.exe").read_bytes()
    else:
        with zipfile.ZipFile(bundle) as z:raw=z.read(bundle.stem+"/Engine.exe")
        assert sha(raw)==digest(root/"target/release/soulwild.exe")
    rows=[]
    with tempfile.TemporaryDirectory(prefix="sw-screen-") as tmp:
        exe=Path(tmp)/"Engine.exe"
        exe.write_bytes(raw)
        for i,config in enumerate(configs()):
            if args.single is not None and args.single!=i:continue
            with tempfile.TemporaryDirectory(dir=tmp) as scratch:
                rows.append(exercise(Path(scratch),exe,config))
    if args.single is not None:return
    archive=digest(bundle) if not args.debug else None
    doc=dict(version=version,saveFormat=save_format,engine=sha(raw),archive=archive,
        headlessEdge=True,accelerated=True,humanReview=False,listeningTest=False,runs=rows,
        scripts={n:digest(root/"tests"/n) for n in ("screen_browser.cjs","rc_screen.py")})
    validate(doc,sha(raw),archive)
    if args.record:
        dst=root/f"knowledge_base/qa/rc{version.replace('.','').lstrip('0')}-screen.json"
        dst.write_bytes((json.dumps(doc,indent=2)+"\n").encode())
if __name__=="__main__":main()
