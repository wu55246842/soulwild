"""Exercise all story options and relationship deliveries against the pinned R2 archive only."""
import os,sys,json,tempfile
from pathlib import Path
from upgrade import root,sha
import story_options, letters
def execute():
    if not __debug__:raise RuntimeError("Assertions required")
    os.environ["TOKIO_WORKER_THREADS"]="1"
    archive=root/"dist/Soulwild-0.8.7-preview.r2.zip"
    assert sha(archive.read_bytes())=="9ca368d7286e987c424308591b89fe7e931bc3ed71451a8fab45f5e69f7ec312"
    data=dict(archive=sha(archive.read_bytes()),scripts={f:sha((root/"tests"/f).read_bytes()) for f in ["guard_content.py","story_options.py","letters.py","upgrade.py"]})
    with tempfile.TemporaryDirectory(prefix="sw-r2-options-") as tmp:
        work=Path(tmp)
        (work/"knowledge_base").mkdir()
        for module,name in [(story_options,"options"),(letters,"letters")]:
            module.current=archive
            module.root=work
            module.main()
            result=json.loads((work/f"knowledge_base/preview-{name}.json").read_bytes())
            assert result["engine"]=="10ebbc0c9372d94fbf8140229fbbf428d5431651dc3e4a02945a929877b845f4"
            data[name]=result
            (root/f"target/guard-{name}.json").write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
    assert data["options"]["mainOptions"]==51 and len(data["letters"]["letters"])==6
    assert data["letters"]["replayBlocked"] and not data["letters"]["calls"]
    (root/"target/guard-content.json").write_text(json.dumps(data,indent=2)+"\n",encoding="utf8")
    print("PASS 51 main choices, 6 private letters, replay rejected")
if __name__=="__main__":execute()
