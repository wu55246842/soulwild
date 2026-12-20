"""Use an unmodified R2 ZIP and fresh, independent, temporary story slots. No historical saves."""
import hashlib,json,os,subprocess,sys,tempfile,zipfile
from pathlib import Path
from urllib import request,error
sha=lambda data:hashlib.sha256(data).hexdigest()
root=Path(__file__).resolve().parents[1]
api="http://127.0.0.1:4390"
http=request.build_opener(request.ProxyHandler({}))
def test(archive):
    raw=archive.read_bytes()
    assert sha(raw)=="9ca368d7286e987c424308591b89fe7e931bc3ed71451a8fab45f5e69f7ec312"
    from io import BytesIO
    with zipfile.ZipFile(BytesIO(raw)) as z:
        engine=z.read("Soulwild-0.8.7-preview.r2/Engine.exe")
        assert sha(engine)=="10ebbc0c9372d94fbf8140229fbbf428d5431651dc3e4a02945a929877b845f4"
    result=dict(script=sha(Path(__file__).read_bytes()),archive=sha(raw),engine=sha(engine),cases=[],starts=0,refusals=0,calls=0)
    with tempfile.TemporaryDirectory(prefix="sw-portable-save-") as tmp:
        base=Path(tmp)
        exe=base/"Engine.exe"
        exe.write_bytes(engine)
        def boot(profile,fn):
            env={k:v for k,v in os.environ.items() if not any(w in k.upper() for w in ("TOKEN","SECRET","PASSWORD","KEY","SOULWILD"))}
            env.update(LOCALAPPDATA=str(profile),TOKIO_WORKER_THREADS="1")
            with subprocess.Popen([exe,"--desktop"],cwd=base,env=env,stdout=subprocess.PIPE,stdin=subprocess.PIPE,
                                 creationflags=subprocess.CREATE_NO_WINDOW) as p:
                try:
                    assert any(line.strip()==("Soulwild "+api+"/").encode() for line in p.stdout)
                    result["starts"]+=1
                    def call(action="/state",refuse=False,**kw):
                        assert p.poll() is None
                        is_read=action.startswith("/")
                        req=request.Request(api+(action if is_read else "/command"),
                            None if is_read else json.dumps(dict(action=action,**kw)).encode(),
                            {"Origin":api,"Content-Type":"application/json"})
                        try:
                            with http.open(req,timeout=6) as response:data=json.load(response)
                        except error.HTTPError as e:
                            if not refuse or e.code!=400:raise
                            result["refusals"]+=1
                            return
                        assert not refuse
                        if action!="/slots":assert data["saved"]
                        if action=="/state":assert not data["cloud"]["stats"]["calls"] and not data["speed"]
                        return data
                    fn(call)
                    call("Quit")
                    p.stdin.close()
                    assert p.wait(timeout=6)==0
                finally:
                    if p.poll() is None:p.kill()
        slot="world.slot1.json"
        def saves(profile):return profile/"Soulwild/saves"
        data={}
        def setup(c):
            for index in [1,2]:
                c("Begin",slot=index,seed=741,auto=False,difficulty=1,expeditions=True)
                p=saves(base/"seed")/f"world.slot{index}.json"
                if index==2:
                    data["other"]=p.read_bytes()
                    continue
                data["start"]=p.read_bytes()
                for name in ["Aster","Birch"]:
                    g=c()
                    a=g["agents"][0]
                    c("Edit",index=0,generation=g["generation"],revision=a["revision"],persona=dict(a["persona"],name=name))
                    data[name]=p.read_bytes()
                    assert c()["tick"]==0
        boot(base/"seed",setup)
        future=json.loads(data["Aster"])
        future["schema"]=99
        for case,main,part,offered,accept in [
            ("same-step",data["start"],data["Aster"],True,True),
            ("changed-after-choice",data["start"],data["Aster"],True,True),
            ("explicit-skip",data["start"],data["Aster"],True,False),
            ("missing-primary",None,data["Aster"],True,True),
            ("damaged-primary",b"{",data["Aster"],True,True),
            ("different-voyage-same-seed",data["start"],data["other"],False,False),
            ("partial",data["start"],b'{"unfinished":',False,False),
            ("future",data["start"],json.dumps(future).encode(),False,False),
            ("duplicate",data["start"],data["start"],False,False)]:
            profile=base/case
            folder=saves(profile)
            folder.mkdir(parents=True)
            p=folder/slot
            q=folder/(slot+".pending")
            if main:p.write_bytes(main)
            q.write_bytes(part)
            def check(c):
                entry=c("/slots")[1]
                assert entry["interrupted"] and bool(entry["pending"])==offered
                args=dict(generation=c()["generation"],slot=1,token=entry["pending"]["token"] if offered else "absent")
                if case=="changed-after-choice":
                    q.write_bytes(data["Birch"])
                    c("ResumePending",True,**args)
                    assert p.read_bytes()==main and q.read_bytes()==data["Birch"]
                    args["token"]=c("/slots")[1]["pending"]["token"]
                if accept:
                    c("ResumePending",**args)
                    c("ResumePending",True,**args)
                else:
                    if not offered:c("ResumePending",True,**args)
                    c("Load",slot=1,backup=0)
                g=c()
                assert g["slot"]==1 and not g["tick"] and not c("/slots")[1]["interrupted"]
                expected=data["Birch"] if case=="changed-after-choice" else part
                assert not q.exists()
                kept=[x.read_bytes() for x in folder.glob("world.slot1.preserved-*")]
                assert expected in kept
                if main and accept:assert main in kept
                wanted=json.loads(expected if accept else main)
                assert g["agents"][0]["persona"]==wanted["agents"][0]["persona"]
                assert g["voyage"]==wanted["voyage"]
            boot(profile,check)
            assert json.loads(p.read_bytes())["schema"]==13
            result["cases"].append(case)
        assert result["starts"]==10 and result["refusals"]==9
    return result
if __name__=="__main__":
    if not __debug__:raise RuntimeError("Assertions required")
    default=root/"dist/Soulwild-0.8.7-preview.r2.zip"
    print(json.dumps(test(Path(sys.argv[1]) if len(sys.argv)>1 else default),indent=2))

