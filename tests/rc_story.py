"""Offline main-story and relationship acceptance using the current Windows ZIP.
Reuse the original player choice scripts with an isolated runner and a pinned current engine.
"""
import argparse,hashlib,json,os,subprocess,tempfile,zipfile
from pathlib import Path
import story_options,letters,interruption,rollback_write
import upgrade
from isolated_port import engine,origin
from upgrade import root
from package_audit import version,save_format

if not __debug__:raise RuntimeError("Enable assertions")
def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()

def run(exe,profile,play):
    env={k:v for k,v in os.environ.items() if k.upper() in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=str(profile),TMP=str(profile),SOULWILD_TEST_DIR=str(profile),LOCALAPPDATA=str(profile),
               TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    with engine(exe,profile,env) as call:
        assert not call()["cloud"]["active"]
        play()
        s=call()
        assert not s["cloud"]["stats"]["calls"] and not s["cloud"]["active"]

def execute():
    upgrade.origin=interruption.origin=rollback_write.origin=origin
    archive=root/f"dist/Soulwild-{version}-playtest.zip"
    expected=sha(root/"target/release/soulwild.exe")
    with zipfile.ZipFile(archive) as z:
        blob=z.read(archive.stem+"/Engine.exe")
    assert hashlib.sha256(blob).hexdigest()==expected
    def unpack(package,dest):
        assert package==archive
        dest.mkdir()
        path=dest/"Engine.exe"
        path.write_bytes(blob)
        return path
    evidence=dict(version=version,saveFormat=save_format,archive=sha(archive),engine=expected,
        scripts={n:sha(root/"tests"/n) for n in ("rc_story.py","story_options.py","letters.py","upgrade.py","isolated_port.py","interruption.py","rollback_write.py","rescue_resume.py","save_hold_browser.cjs")})
    with tempfile.TemporaryDirectory(prefix="sw-main-story-") as tmp:
        work=Path(tmp)
        (work/"knowledge_base").mkdir()
        for module,name in [(story_options,"options"),(letters,"letters"),(interruption,"interruption")]:
            module.current=archive
            module.root=work
            module.unpack=unpack
            module.run=run
            module.main()
            result=json.loads((work/f"knowledge_base/preview-{name}.json").read_bytes())
            assert result["engine"]==expected
            evidence[name]=result
        env={k:v for k,v in os.environ.items() if k.upper() in ("SYSTEMROOT","WINDIR","PATH","PROGRAMFILES","PROGRAMFILES(X86)","USERPROFILE","TEMP","TMP","SW_PLAYWRIGHT")}
        output=subprocess.check_output(["node","--v8-pool-size=1","tests/save_hold_browser.cjs",unpack(archive,work/"save-hold")],
                                       env=env,cwd=root,timeout=110)
        evidence["saveHold"]=[json.loads(line) for line in output.splitlines()]
        assert [r["lang"] for r in evidence["saveHold"]]==["zh","en"]
        rollback_write.run=run
        evidence["rollback"]=rollback_write.exercise(unpack(archive,work/"rollback"),work/"profile",False)
    assert evidence["rollback"]["recovered"] and evidence["rollback"]["attempts"]==3
    assert evidence["rollback"]["engine"]==expected and evidence["rollback"]["replayRejected"]
    assert evidence["interruption"]["herbsAdded"]==4 and not evidence["interruption"]["calls"]
    routes=evidence["options"]["routes"]
    assert story_options.audit(routes)==evidence["options"]["mainOptions"]==51
    assert {r["decisions"][-1] for r in routes}=={0,1,2}
    rel=evidence["letters"]
    assert sorted(row["thread"] for row in rel["letters"])==list(range(6))
    assert rel["replayBlocked"] and not rel["calls"]
    return evidence

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--record",action="store_true")
    args=parser.parse_args()
    data=execute()
    if args.record:
        dst=root/f"knowledge_base/qa/rc{version.replace('.','').lstrip('0')}-story.json"
        dst.write_bytes((json.dumps(data,indent=2)+"\n").encode())
    print("PASS",version,"24 episodes, 51 options, 3 endings, six hired and six delivered stories, replay rejected, interruption and backup restore")
