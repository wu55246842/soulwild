"""Record comparable offline, real-engine routes. Ffmpeg operates on viewport captures only."""
import argparse,json,os,subprocess,sys,tempfile,zipfile
from pathlib import Path
from package_audit import root,version,save_format,sha
if not __debug__:raise RuntimeError("Enable assertions")
ORIGIN="http://127.0.0.1:4399"
SOURCE=Path(__file__).resolve().parent
def run(args):
    bundle=root/"dist"/f"Soulwild-{version}-playtest.zip"
    archive=sha(bundle.read_bytes())
    with zipfile.ZipFile(bundle) as z:raw=z.read(bundle.stem+"/Engine.exe")
    assert sha(raw)==sha((root/"target/release/soulwild.exe").read_bytes())
    dest=root/"target"/f"paired-{version}"
    dest.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="sw-pair-") as tmp:
        folder=Path(tmp)
        exe=folder/"Engine.exe"
        exe.write_bytes(raw)
        env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
        env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
        with subprocess.Popen([exe,"--test-world","--soak","--promise-test"],cwd=tmp,env=env,
            stdout=subprocess.PIPE,creationflags=subprocess.CREATE_NO_WINDOW) as proc:
            try:
                assert any(line.strip()==("Soulwild "+ORIGIN+"/").encode() for line in proc.stdout)
                traces=json.loads(subprocess.check_output(["node","--v8-pool-size=1",SOURCE/"paired_browser.cjs",ORIGIN,tmp],timeout=120,cwd=root))
                from urllib import request
                op=request.build_opener(request.ProxyHandler({}))
                with op.open(request.Request(ORIGIN+"/command",b'{"action":"Quit"}',{"Origin":ORIGIN,"Content-Type":"application/json"}),timeout=5) as r:
                    assert json.load(r)["saved"]
                assert proc.wait(timeout=7)==0
            finally:
                if proc.poll() is None:proc.kill()
        for trace in traces:
            kind=trace["kind"]
            assert kind in ("fish","wolf")
            clip=dest/(kind+".mp4")
            seq=trace["frames"]
            assert len(list(folder.glob(kind+"-*.png")))==len(seq)
            subprocess.run(["ffmpeg","-v","error","-y","-threads","1","-framerate","6","-i",folder/(kind+"-%04d.png"),
                "-filter_threads","1","-vf","tpad=start_mode=clone:start_duration=1:stop_mode=clone:stop_duration=3",
                "-c:v","libx264","-threads","1","-preset","veryfast","-crf","18","-pix_fmt","yuv420p","-movflags","+faststart",clip],check=True)
            probe=json.loads(subprocess.check_output(["ffprobe","-v","error","-show_streams","-of","json",clip]))
            stream,=probe["streams"]
            assert stream["codec_type"]=="video" and stream["width"]==1280 and stream["height"]==800
            assert int(stream["nb_frames"])==len(seq)+24
            trace["mp4"]=sha(clip.read_bytes())
            trace["preview"]=sha((folder/(kind+"-%04d.png"%(len(seq)-1))).read_bytes())
            (dest/(kind+".png")).write_bytes((folder/(kind+"-%04d.png"%(len(seq)-1))).read_bytes())
            print(kind,trace["first"],trace["receipt"],len(seq))
    assert archive==sha(bundle.read_bytes())
    doc=dict(version=version,saveFormat=save_format,engine=sha(raw),archive=archive,traces=traces,seed=741,
        capture="Headless Edge, sampled frames at 6 fps playback, held first and last frames, silent",humanReview=False,
        scripts={n:sha((SOURCE/n).read_bytes()) for n in ("paired_browser.cjs","rc_paired.py")})
    validate(doc,sha(raw),archive)
    if args.record:
        file=root/f"knowledge_base/qa/rc{version.replace('.','').lstrip('0')}-paired.json"
        file.write_bytes((json.dumps(doc,ensure_ascii=False,indent=2)+"\n").encode())

def validate(doc,engine,archive):
    assert doc["version"]==version and doc["saveFormat"]==save_format and doc["seed"]==741
    assert doc["engine"]==engine and doc["archive"]==archive and not doc["humanReview"]
    assert doc["scripts"]=={n:sha((SOURCE/n).read_bytes()) for n in ("paired_browser.cjs","rc_paired.py")}
    a,b=doc["traces"]
    assert a["startHash"]==b["startHash"] and a["wish"]==b["wish"]=="赚钱"
    assert a["trait"]=="谨慎" and b["trait"]=="勇敢"
    assert a["receipt"]["change"][1]==3 and b["receipt"]["change"][7]<0
    for trace,kind in zip((a,b),("fish","wolf")):
        dest=root/"target"/f"paired-{version}"
        assert trace["calls"]==0 and trace["kind"]==trace["first"]["kind"]==trace["receipt"]["kind"]==kind
        assert trace["mp4"]==sha((dest/(kind+".mp4")).read_bytes())
        assert trace["preview"]==sha((dest/(kind+".png")).read_bytes())
        frames=trace["frames"]
        assert len({f["pos"] for f in frames})>=3 and all(f["speed"] in (0,1) for f in frames)
        assert frames[0]["tick"]==0 and frames[-1]["tick"]>=trace["receipt"]["tick"]
        assert not frames[0]["count"] and frames[-1]["count"] and frames[-1]["speed"]==0

if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("--record",action="store_true")
    run(p.parse_args())
