"""Record paired play traces through the actual release engine. No private worlds or account."""
from pathlib import Path
import tempfile, json, time
from upgrade import root, current, unpack, run, send, get, sha

def shape(g):
    a=g["agents"][0]
    sites=g["sites"]
    def sid(index):
        return sites[index]["id"] if index is not None else None
    return dict(at=g["tick"],pos=a["pos"],path=list(reversed(a["path"])),
                history=a["history"],target=sid(a["dest"]),visited=[sid(i) for i in a["visited"]],
                actions=a["decisions"],gold=a["bag"]["gold"],hp=a["hp"],hunts=a["bag"]["hunts"],
                food=a["bag"]["food"],energy=a["energy"])

def record(first):
    party=[first,dict(name="B",soul="仁慈",prompt="送药"),dict(name="C",soul="谨慎",prompt="修灯塔")]
    send("Begin",slot=1,seed=741,auto=False,expeditions=True,difficulty=1,personas=party)
    initial=get()
    assert initial["speed"]==0 and initial["tick"]==0
    send("Decide",instance=initial["voyage"]["id"],revision=0,choice=1,command="dock")
    samples=[shape(initial)]
    for _ in range(500):
        g=get()
        assert g["saved"] and g["cloud"]["stats"]["calls"]==0
        if g["tick"]>samples[-1]["at"]:
            samples.append(shape(g))
        if g["speed"]==0:break
        time.sleep(.008)
    assert samples[-1]["at"]==95 and g["voyage"]["event"]==2
    first=samples[-1]["visited"][0]
    site=next(s for s in g["sites"] if s["id"]==first)
    assert site["pos"] in samples[-1]["history"]
    return dict(first=first,kind=site["kind"],island=site["island"],samples=samples)

def main():
    with tempfile.TemporaryDirectory(prefix="sw-persona-") as tmp:
        home=Path(tmp)
        exe=unpack(current,home/"bin")
        runs=[]
        tiles=[]
        cases=[("cautious","trade","fish"),("brave","trade","wolf"),("smart","trade","ore"),
               ("brave, never hunt","trade","ore"),("好奇","去松针湾探索遗迹","ruin"),("curious","explore Pine Bay","ruin")]
        for i,(soul,prompt,goal) in enumerate(cases):
            profile=home/str(i)
            profile.mkdir()
            def play():
                r=record(dict(name="A",soul=soul,prompt=prompt))
                grid=get("/map")
                assert grid["seed"]==741
                if not tiles: tiles.extend(grid["tiles"])
                assert tiles==grid["tiles"]
                assert r["kind"]==goal,(i,r["kind"],goal)
                runs.append(r)
            run(exe,profile,play)
        assert runs[1]["samples"][-1]["hunts"]>0 and not runs[3]["samples"][-1]["hunts"]
        assert runs[4]["island"]==runs[5]["island"]==2
        assert runs[4]["samples"][-1]==runs[5]["samples"][-1]
        report=dict(engine=sha(exe.read_bytes()),seed=741,calls=0,stop=95,width=112,height=80,tiles=tiles,runs=runs)
        (root/"knowledge_base/preview-personas.json").write_text(json.dumps(report,indent=2)+"\n",encoding="utf8")
        from traces import generate
        generate(report)
        print("PASS",[(r["kind"],r["island"],len(r["samples"])) for r in runs])
if __name__=="__main__":main()
