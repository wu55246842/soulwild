"""Exercise all story options and relationship deliveries against the pinned 0.8.8 archive only."""
import os,sys,json,tempfile
from pathlib import Path
from upgrade import root,sha
import story_options, letters
def execute():
    if not __debug__:raise RuntimeError("Assertions required")
    os.environ["TOKIO_WORKER_THREADS"]="1"
    archive=root/"dist/Soulwild-0.8.8-preview.zip"
    assert sha(archive.read_bytes())=="dcbda821b7c0f8ff37991516f74e39c87c683e8e19ff1426203c96e0c733cfc7"
    data=dict(archive=sha(archive.read_bytes()),scripts={f:sha((root/"tests"/f).read_bytes()) for f in ["fair_content.py","story_options.py","letters.py","upgrade.py"]})
    with tempfile.TemporaryDirectory(prefix="sw-088-options-") as tmp:
        work=Path(tmp)
        (work/"knowledge_base").mkdir()
        for module,name in [(story_options,"options"),(letters,"letters")]:
            module.current=archive
            module.root=work
            module.main()
            result=json.loads((work/f"knowledge_base/preview-{name}.json").read_bytes())
            assert result["engine"]=="e26c95ff938fdae98498fca3350de6b9b6d4b0eeb367dc5b00ecc5541832c1e5"
            data[name]=result
            (root/f"target/fair-{name}.json").write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
    assert data["options"]["mainOptions"]==51 and len(data["letters"]["letters"])==6
    assert data["letters"]["replayBlocked"] and not data["letters"]["calls"]
    (root/"target/fair-content.json").write_text(json.dumps(data,indent=2)+"\n",encoding="utf8")
    print("PASS 51 main choices, 6 private letters, replay rejected")
if __name__=="__main__":execute()
