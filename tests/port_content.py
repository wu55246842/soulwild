"""Exercise all story options and relationship deliveries against the pinned 0.8.9 archive only."""
import os,sys,json,tempfile
from pathlib import Path
from upgrade import root,sha
import story_options, letters
def execute():
    if not __debug__:raise RuntimeError("Assertions required")
    os.environ["TOKIO_WORKER_THREADS"]="1"
    archive=root/"dist/Soulwild-0.8.9-preview.zip"
    assert sha(archive.read_bytes())=="c048e71e6be4d794aeea5aca60a2615049465b2e903378af8ad338c75ebf2bbd"
    data=dict(archive=sha(archive.read_bytes()),scripts={f:sha((root/"tests"/f).read_bytes()) for f in ["port_content.py","story_options.py","letters.py","upgrade.py"]})
    with tempfile.TemporaryDirectory(prefix="sw-089-options-") as tmp:
        work=Path(tmp)
        (work/"knowledge_base").mkdir()
        for module,name in [(story_options,"options"),(letters,"letters")]:
            module.current=archive
            module.root=work
            module.main()
            result=json.loads((work/f"knowledge_base/preview-{name}.json").read_bytes())
            assert result["engine"]=="d7910decb297c7bc069a31c41b9e63b0c3ea41a8fe01754c0d66fae5b6a88995"
            data[name]=result
            (root/f"target/port-{name}.json").write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
    assert data["options"]["mainOptions"]==51 and len(data["letters"]["letters"])==6
    assert data["letters"]["replayBlocked"] and not data["letters"]["calls"]
    (root/"target/port-content.json").write_text(json.dumps(data,indent=2)+"\n",encoding="utf8")
    print("PASS 51 main choices, 6 private letters, replay rejected")
if __name__=="__main__":execute()
