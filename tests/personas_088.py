"""Re-record the six comparison traces in private disposable worlds. Keep historical evidence."""
from pathlib import Path
import tempfile,json,os,sys,subprocess,zipfile
import personas,traces
from upgrade import root,sha
kb=root/"knowledge_base"
archive=root/"dist/Soulwild-0.8.8-preview.zip"
pin="dcbda821b7c0f8ff37991516f74e39c87c683e8e19ff1426203c96e0c733cfc7"
exe="e26c95ff938fdae98498fca3350de6b9b6d4b0eeb367dc5b00ecc5541832c1e5"
names=["personas_088.py","personas.py","upgrade.py","traces.py","trace-ui-088.cjs","routes.tpl"]
def render(data):
    assert sha(archive.read_bytes())==data["archive"]==pin
    with zipfile.ZipFile(archive) as z:
        assert sha(z.read(archive.stem+"/Engine.exe"))==data["engine"]==exe
    assert all(sha((root/"tests"/n).read_bytes())==data["scripts"][n] for n in names)
    assert data["ports"]==[4423,2598,2330,6744,6915]
    return traces.render(data).replace("SOULWILD　/","SOULWILD 0.8.8　/")
def main():
    if not __debug__:raise SystemExit("Use assertions")
    out=kb/"qa/personas-088.json"
    page=kb/"routes-088.html"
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
    subprocess.run(["node","tests/trace-ui-088.cjs"],check=True,cwd=root,timeout=20)
    for r in data["runs"]:
        s=r["samples"][-1]
        print(r["kind"],s["gold"],s["hp"],s["hunts"],s["actions"])
if __name__=="__main__": main()
