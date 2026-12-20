"""Re-record the six comparison traces in private disposable worlds. Keep historical evidence."""
from pathlib import Path
import tempfile,json,os,sys,subprocess,zipfile
import personas,traces
from upgrade import root,sha
kb=root/"knowledge_base"
archive=root/"dist/Soulwild-0.8.9-preview.zip"
pin="c048e71e6be4d794aeea5aca60a2615049465b2e903378af8ad338c75ebf2bbd"
exe="d7910decb297c7bc069a31c41b9e63b0c3ea41a8fe01754c0d66fae5b6a88995"
names=["personas_089.py","personas.py","upgrade.py","traces.py","trace-ui-089.cjs","routes.tpl"]
def render(data):
    assert sha(archive.read_bytes())==data["archive"]==pin
    with zipfile.ZipFile(archive) as z:
        assert sha(z.read(archive.stem+"/Engine.exe"))==data["engine"]==exe
    assert all(sha((root/"tests"/n).read_bytes())==data["scripts"][n] for n in names)
    assert data["ports"]==[4423,2598,2330,6744,6915]
    return traces.render(data).replace("SOULWILD　/","SOULWILD 0.8.9　/")
def main():
    if not __debug__:raise SystemExit("Use assertions")
    out=kb/"qa/personas-089.json"
    page=kb/"routes-089.html"
    if "--record" in sys.argv:
        assert not out.exists() and not page.exists() and sha(archive.read_bytes())==pin
        os.environ["TOKIO_WORKER_THREADS"]="1"
        with tempfile.TemporaryDirectory(prefix="sw-route-") as t:
            temp=Path(t)
            (temp/"knowledge_base").mkdir()
            personas.root=temp
            personas.current=archive
            traces.generate=lambda report:None
            orig=personas.get
            ports=[]
            def sample(*args):
                state=orig(*args)
                if "sites" in state and not ports:
                    ports.extend(x["pos"] for x in sorted(state["sites"],key=lambda s:s["island"]) if x["kind"]=="village")
                return state
            personas.get=sample
            personas.main()
            report=json.loads((temp/"knowledge_base/preview-personas.json").read_bytes())
            report.update(archive=pin,ports=ports,scripts={n:sha((root/"tests"/n).read_bytes()) for n in names})
            preview=render(report)
            out.write_text(json.dumps(report,indent=2)+"\n",encoding="utf8")
            page.write_text(preview,encoding="utf8")
    data=json.loads(out.read_bytes())
    assert page.read_text(encoding="utf8")==render(data)
    subprocess.run(["node","tests/trace-ui-089.cjs"],check=True,cwd=root,timeout=20)
    for r in data["runs"]:
        s=r["samples"][-1]
        print(r["kind"],s["gold"],s["hp"],s["hunts"],s["actions"])
if __name__=="__main__": main()
