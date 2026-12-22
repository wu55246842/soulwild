"""Run 24 click-throughs in real headless Edge using the local Windows ZIP.
No synthetic command shortcuts or real profiles. Inspect the screenshots locally.
"""
from concurrent.futures import ThreadPoolExecutor
import argparse,hashlib,json,os,subprocess,tempfile,zipfile
from pathlib import Path
from urllib import request
from package_audit import root,version,save_format
if not __debug__:raise RuntimeError("Enable assertions")
def sha(b):return hashlib.sha256(b).hexdigest()
def digest(path):return sha(path.read_bytes())
def configs():
    return [(l,w,h,f,(j*2+f)%4) for l in ("zh","en") for j,(w,h) in enumerate(((960,640),(1280,800),(1280,720),(1920,1080))) for f in range(3)]
def record_route(config):
    lang,w,h,f,n=config
    return (w,h)==(1280,720) and ((lang=="zh" and f in (0,1)) or (lang=="en" and f==2))

def verify_timeline(timeline,steps):
    assert all(t["index"]==i and t["tick"]>=0 and 0<t["ms"]<=90000 for i,t in enumerate(timeline))
    assert all(t["ms"]%40==0 and (not t["label"] or t["ms"]>=1200) for t in timeline)
    # A sandbox can be running behind the menu before a new voyage starts.
    progress=[t["tick"] for t in timeline if t["label"] and t["label"] not in ("menu","embark")]
    assert progress==sorted(progress) and progress[-1]>progress[0]
    labels=[t["label"] for t in timeline if t["label"]]
    assert labels[:2]==["menu","embark"] and labels[-1]=="recap"
    assert len(labels)==steps+3 and len(set(labels))==len(labels)
    assert [int(k.split("/")[0]) for k in labels[2:-1] if k.split("/")[1] in ("pick","end")]==list(range(1,26))
    assert len(timeline)>steps+3

def encode(folder,frames,steps,ending):
    # Use frame durations, never absolute timestamps. Hold each decision for reading.
    lines=["ffconcat version 1.0"]
    for i,t in enumerate(frames):
        delay=(frames[i+1]["ms"]-t["ms"]) if i+1<len(frames) else 2000
        t["ms"]=max(1200 if t["label"] else 40,40*round(delay/40))
        lines.extend([f"file {i:05d}.jpg",f"duration {t['ms']/1000:.3f}"])
    verify_timeline(frames,steps)
    (folder/"film.txt").write_text("\n".join(lines+[lines[-2],""]),encoding="ascii")
    dest=movies()/f"ending-{ending}.mp4"
    dest.parent.mkdir(exist_ok=True)
    out=folder/"journey.mp4"
    subprocess.run(["ffmpeg","-v","error","-threads","1","-f","concat","-i","film.txt","-filter_threads","1",
        "-c:v","libx264","-threads","1","-preset","veryfast","-crf","18","-pix_fmt","yuv420p","-bf","0","-fps_mode","vfr",
        "-movflags","+faststart",out],cwd=folder,check=True,timeout=120)
    stream,=json.loads(subprocess.check_output(["ffprobe","-v","error","-show_streams","-of","json",out]))["streams"]
    assert stream["codec_type"]=="video" and stream["width"]==1280 and stream["height"]==720
    assert int(stream["nb_frames"])==len(frames)+1
    expected=sum(t["ms"] for t in frames)/1000
    assert abs(float(stream["duration"])-expected)<.1,(stream["duration"],expected)
    dest.write_bytes(out.read_bytes())
    return dict(sha256=digest(dest),timeline=frames,seconds=float(stream["duration"]),silent=True,heldChoices=True)

def movies():
    return root/"target"/("journeys-"+version)

def exercise(folder,exe,config,record=False):
    wide=config[2] in (720,1080)
    origin="http://127.0.0.1:4396" if wide else "http://127.0.0.1:4393"
    env={k:v for k,v in os.environ.items() if k.upper() in ("SYSTEMROOT","WINDIR","PATH","PROGRAMFILES","PROGRAMFILES(X86)","USERPROFILE","SW_PLAYWRIGHT")}
    env.update(TEMP=str(folder),TMP=str(folder),SOULWILD_TEST_DIR=str(folder),LOCALAPPDATA=str(folder),
           TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    http=request.build_opener(request.ProxyHandler({}))
    flags=["--test-world","--fast","--soak","--quest-test" if wide else "--rescue-test"]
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
            if record:cmd.append(str(folder))
            row=json.loads(subprocess.check_output(cmd,cwd=root,env=env,timeout=150))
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
    frames=row.pop("timeline")
    movie=encode(folder,frames,row["steps"],v["ending"]) if record else None
    print("PASS Edge",*config,"steps",row["steps"],"ending",v["ending"],"video",bool(movie),flush=True)
    return dict(**row,ending=v["ending"],screenshots=shots,calls=0,tick=s["tick"],movie=movie)

def validate(doc,engine,archive):
    assert doc["version"]==version and doc["saveFormat"]==save_format
    assert doc["engine"]==engine and doc["archive"]==archive
    assert doc["scripts"]=={n:digest(root/"tests"/n) for n in ("screen_browser.cjs","rc_screen.py")}
    assert doc["headlessEdge"] and doc["accelerated"] and not doc["humanReview"] and not doc["listeningTest"]
    rows=doc["runs"]
    assert [(r["lang"],r["width"],r["height"],r["font"],r["route"]) for r in rows]==configs()
    for lang in ("zh","en"):
        for heights in ((640,800),(720,1080)):
            assert {r["ending"] for r in rows if r["lang"]==lang and r["height"] in heights}=={0,1,2}
    assert len({k for r in rows for k in r["screenshots"]})==120
    for r in rows:
        assert r["format"]==save_format and r["calls"]==0 and r["steps"]>=48
        assert len(r["decisions"])==24 and r["decisions"][-1]==r["ending"]==[0,2,1,2][r["route"]]
        if r["movie"]:
            clip=r["movie"]
            assert clip["silent"] and clip["heldChoices"] and clip["timeline"][-1]["tick"]==r["tick"]
            verify_timeline(clip["timeline"],r["steps"])
            assert clip["sha256"]==digest(movies()/f"ending-{r['ending']}.mp4")
            assert abs(sum(t["ms"] for t in clip["timeline"])/1000-clip["seconds"])<.3
        assert len(set(r["screenshots"].values()))==5 and all(len(h)==64 for h in r["screenshots"].values())
        assert set(r["screenshots"])=={f'{r["lang"]}-{r["width"]}x{r["height"]}-{r["font"]}-{code}.png' for code in ("start","rescue","pick","end","recap")}
    if archive:
        assert {r["ending"] for r in rows if r["movie"]}=={0,1,2}
        assert [bool(r["movie"]) for r in rows]==[record_route(c) for c in configs()]

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("--record",action="store_true")
    parser.add_argument("--debug",action="store_true")
    parser.add_argument("--single",type=int,choices=range(len(configs())))
    args=parser.parse_args()
    if args.record:assert not args.debug and args.single is None
    bundle=root/"dist"/f"Soulwild-{version}-playtest.zip"
    initial_archive=None if args.debug else digest(bundle)
    if args.debug:raw=(root/"target/debug/soulwild.exe").read_bytes()
    else:
        with zipfile.ZipFile(bundle) as z:raw=z.read(bundle.stem+"/Engine.exe")
        assert sha(raw)==digest(root/"target/release/soulwild.exe")
    rows=[]
    with tempfile.TemporaryDirectory(prefix="sw-screen-") as tmp:
        exe=Path(tmp)/"Engine.exe"
        exe.write_bytes(raw)
        # Two isolated loopback ports, never two worlds or Edge sessions on one port.
        def lane(wide):
            result=[]
            for i,config in enumerate(configs()):
                if (config[2] in (720,1080))!=wide:continue
                if args.single is not None and args.single!=i:continue
                with tempfile.TemporaryDirectory(dir=tmp) as scratch:
                    result.append((i,exercise(Path(scratch),exe,config,record_route(config) and not args.debug and args.single is None)))
            return result
        with ThreadPoolExecutor(max_workers=2) as pool:
            rows=[r for _,r in sorted(item for batch in pool.map(lane,[False,True]) for item in batch)]
    if args.single is not None:return
    archive=digest(bundle) if not args.debug else None
    assert archive==initial_archive, "Package changed during screen tests"
    doc=dict(version=version,saveFormat=save_format,engine=sha(raw),archive=archive,
        headlessEdge=True,accelerated=True,humanReview=False,listeningTest=False,runs=rows,
        scripts={n:digest(root/"tests"/n) for n in ("screen_browser.cjs","rc_screen.py")})
    validate(doc,sha(raw),archive)
    if args.record:
        dst=root/f"knowledge_base/qa/rc{version.replace('.','').lstrip('0')}-screen.json"
        dst.write_bytes((json.dumps(doc,indent=2)+"\n").encode())
if __name__=="__main__":main()
