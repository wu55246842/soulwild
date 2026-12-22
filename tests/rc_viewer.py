"""Build the spoiler review only from verified local artifacts. Never include a player profile."""
from pathlib import Path
import argparse,hashlib,json,subprocess,tempfile,os,shutil
from package_audit import root,version
from rc_readiness import report,prefix,qa
from rc_screen import validate,movies
from rc_paired import validate as check_pair
if not __debug__:raise RuntimeError("Enable assertions")
source=root/"tests"
dest=root/"target"/("review-"+version)
def sha(path):
    with path.open("rb") as f:
        h=hashlib.sha256()
        for block in iter(lambda:f.read(1048576),b""):h.update(block)
    return h.hexdigest()

def read(name):return json.loads((qa/(prefix+name+".json")).read_bytes())

def route(row,src):
    seq=row["movie"]["timeline"]
    marks=[]
    elapsed=0
    end=None
    for item in seq:
        label=item["label"].split("/")
        at=(elapsed+120)/1000
        if len(label)>1 and label[1]=="pick":
            n=int(label[0])-1
            assert n==len(marks)
            marks.append(dict(at=at,tick=item["tick"],choice=row["decisions"][n]))
        if len(label)>1 and label[1]=="end":end=at
        elapsed+=item["ms"]
    assert len(marks)==24 and end is not None and marks[-1]["at"]<end<elapsed/1000
    return dict(src=src,marks=marks,end=end,seconds=row["movie"]["seconds"],frames=len(seq),
                lang={"zh":"中文","en":"English"}[row["lang"]],font=["100%","125%","150%"][row["font"]])

def collect():
    state=report()
    assert state==read("readiness") and not state["candidate"] and not state["releaseApproved"]
    archive,engine=state["archive"],state["engine"]
    assert sha(root/"dist"/f"Soulwild-{version}-playtest.zip")==archive
    assert sha(root/"dist"/f"Soulwild-{version}-playtest-field-kit.zip")==read("field")["kit"]
    board=read("screen")
    validate(board,engine,archive)
    pair=read("paired")
    check_pair(pair,engine,archive)
    routes=[None]*3
    shots=[]
    media={}
    for row in board["runs"]:
        if row["movie"]:
            outcome=row["ending"]
            name=f"ending-{outcome}.mp4"
            routes[outcome]=route(row,name)
            media[name]=(movies()/name,row["movie"]["sha256"])
        images=[]
        for scene in ("start","rescue","pick","end","recap"):
            name=f'{row["lang"]}-{row["width"]}x{row["height"]}-{row["font"]}-{scene}.png'
            media[name]=(root/"target"/("screen-"+name),row["screenshots"][name])
            images.append(name)
        shots.append(images)
    for run in pair["traces"]:
        name=run["kind"]+".mp4"
        media[name]=(root/"target"/("paired-"+version)/name,run["mp4"])
    assert all(routes) and len(media)==125
    data=dict(version=version,archive=archive,engine=engine,open=state["blockers"],shots=shots,
        routes=routes,gaps={k:v["remaining"] for k,v in state["gates"].items()})
    template=(source/"review_viewer.html").read_text(encoding="utf8")
    assert template.count("__REVIEW__")==1
    html=template.replace("__REVIEW__",json.dumps(data,ensure_ascii=False).replace("<","\\u003c")).encode()
    return media,html

def verify(folder,media,html):
    assert folder.resolve()==folder and set(f.name for f in folder.iterdir())==set(media)|{"index.html"}
    assert (folder/"index.html").read_bytes()==html
    for name,(_,digest) in media.items():
        f=folder/name
        assert f.resolve()==f and f.is_file() and sha(f)==digest,name

def run(create=False):
    media,html=collect()
    if create and not dest.exists():
        with tempfile.TemporaryDirectory(dir=root/"target") as tmp:
            folder=Path(tmp)/"review"
            folder.mkdir()
            (folder/"index.html").write_bytes(html)
            for name,(src,digest) in media.items():
                assert src.resolve()==src and src.is_file() and sha(src)==digest,name
                shutil.copyfile(src,folder/name)
            verify(folder,media,html)
            probe(folder)
            folder.rename(dest)
    else:
        verify(dest,media,html)
        probe(dest)
    print("PASS",version,"120 matching screens, five verified videos, 72 scene links and 11 open gates")

def probe(folder):
    env={k:v for k,v in os.environ.items() if k.upper() in ("SYSTEMROOT","WINDIR","PATH","USERPROFILE",
        "TEMP","TMP","LOCALAPPDATA","PROGRAMFILES","PROGRAMFILES(X86)","SW_PLAYWRIGHT")}
    subprocess.run(["node","--v8-pool-size=1",source/"review_viewer.cjs",(folder/"index.html").as_uri()],
        env=env,cwd=root,check=True,timeout=130)

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--create",action="store_true")
    run(parser.parse_args().create)
