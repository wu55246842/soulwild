"""Use both desktop engines, isolated local-app-data directories and all three story slots."""
import json, os, subprocess, tempfile, zipfile, shutil
from pathlib import Path
from urllib import request
from upgrade import root,current,sha

old=root/"dist/Soulwild-0.8.6-preview.zip"
current=root/"dist/Soulwild-0.8.7-preview.r2.zip"
origin="http://127.0.0.1:4390"
http=request.build_opener(request.ProxyHandler({}))
def extract(archive,dest):
    with zipfile.ZipFile(archive) as z:
        assert z.testzip() is None and len(set(z.namelist()))==len(z.namelist())==6
        files=json.loads(z.read(archive.stem+"/manifest.json"))["files"]
        assert set(files)=={"Soulwild.exe","Engine.exe","PLAY.txt","ThirdParty.txt","LICENSE.txt"}
        dest.mkdir()
        for name,h in files.items():
            data=z.read(archive.stem+"/"+name)
            assert sha(data)==h
            (dest/name).write_bytes(data)
        return files["Engine.exe"]

def run(folder,data,fn):
    env=dict(os.environ,LOCALAPPDATA=str(data))
    env.pop("OPENROUTER_API_KEY",None)
    with subprocess.Popen([folder/"Engine.exe","--desktop"],env=env,cwd=folder,
            stdin=subprocess.PIPE,stdout=subprocess.PIPE,creationflags=subprocess.CREATE_NO_WINDOW) as proc:
        try:
            assert any(line.strip()==("Soulwild "+origin+"/").encode() for line in proc.stdout)
            assert (data/"Soulwild/saves/world.json").exists()
            def call(action=None,**kwargs):
                assert proc.poll() is None
                body=json.dumps(dict(action=action,**kwargs)).encode() if action else None
                req=request.Request(origin+("/command" if action else "/state"),body,
                    {"Content-Type":"application/json","Origin":origin})
                with http.open(req,timeout=5) as resp:
                    res=json.load(resp)
                assert res["saved"]
                if not action:assert res["desktop"] and res["cloud"]["stats"]["calls"]==0
                return res
            fn(call)
            call("Quit")
            proc.stdin.close()
            assert proc.wait(timeout=5)==0
        finally:
            if proc.poll() is None:proc.kill()

def digest_saves(data):
    return {p.name:sha(p.read_bytes()) for p in (data/"Soulwild/saves").iterdir() if p.is_file()}

def main():
    previous=sha(old.read_bytes())
    assert previous=="5a71b5cb1eafe52ee3948a7778ab5f20b5ed2e1a9a21b76ae94775cd05b179e0"
    with tempfile.TemporaryDirectory(prefix="sw-update-") as d:
        base=Path(d)
        a,b,data,safe,rollback=[base/k for k in ("v86","v87","live","safecopy","restored")]
        result=dict(previous=previous,bundle=sha(current.read_bytes()),oldEngine=extract(old,a),
                    engine=extract(current,b),script=sha(Path(__file__).read_bytes()),webview=False)
        assert result["bundle"]=="9ca368d7286e987c424308591b89fe7e931bc3ed71451a8fab45f5e69f7ec312"
        slots=(1,2,3)
        def begin(call):
            for i in slots:
                call("Begin",slot=i,seed=740+i,auto=False,difficulty=i-1,expeditions=True)
                s=call()
                call("Trade",instance=s["voyage"]["id"],person=0,port=0,order=0,
                    quote=s["voyage"]["ports"][0]["quote"][0],good=0)
                assert call()["voyage"]["supplies"]==1
        run(a,data,begin)
        shutil.copytree(data,safe)
        before=digest_saves(safe)
        def saved(i):
            return json.loads((safe/f"Soulwild/saves/world.slot{i}.json").read_bytes())
        def validate(call,change=False,new=False):
            for i in slots:
                call("Load",slot=i,backup=0)
                s=call()
                ref=saved(i)
                assert s["slot"]==i and s["tick"]==0 and s["voyage"]==ref["voyage"]
                assert ref["schema"]==12 and s["seed"]==740+i
                agent=s["agents"][0]
                expected=ref["agents"][0]
                if new:
                    assert agent["revision"]==expected["revision"]+1 and agent["persona"]["name"]==f"Test{i}"
                    assert s["agents"][1:]==ref["agents"][1:]
                else:
                    assert s["agents"]==ref["agents"]
                if change:
                    call("Edit",index=0,generation=s["generation"],revision=agent["revision"],
                        persona=dict(agent["persona"],name=f"Test{i}"))
                    call()
        run(b,data,lambda c:validate(c,change=True))
        run(b,data,lambda c:validate(c,new=True))
        upgraded=digest_saves(data)
        for i in slots:
            assert json.loads((data/f"Soulwild/saves/world.slot{i}.json").read_bytes())["schema"]==13
        shutil.copytree(safe,rollback)
        run(a,rollback,validate)
        assert digest_saves(data)==upgraded and digest_saves(safe)==before
        run(b,data,lambda c:validate(c,new=True))
        assert all(before[f"world.slot{i}.json"]!=upgraded[f"world.slot{i}.json"] for i in slots)
        result.update(before=before,after=upgraded,slots=list(slots),purchases=3,revisions=3,
                      restored=True,retained=True,desktopStarts=5,calls=0)
        report=root/"knowledge_base/qa/desktop-update-087-r2.json"
        if report.exists():report=root/"target/desktop-update-repeat-087-r2.json"
        report.write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
        print("PASS three-slot desktop update, rollback copy and return")
if __name__=="__main__":
    if not __debug__:raise RuntimeError("Assertions required")
    os.environ["TOKIO_WORKER_THREADS"]="1"
    main()
