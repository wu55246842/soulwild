"""Compile the frozen world modules with a read-only campaign journal. No API client."""
from pathlib import Path
from collections import Counter
import hashlib, json, itertools, subprocess, sys
root=Path(__file__).resolve().parents[2]
kb=root/"knowledge_base"
dest=root/"target"/"decision-qa"

def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def check(cases):
    tags=Counter()
    steps=0
    keys=set()
    outcomes=set()
    for r in cases:
        key=(r["seed"],r["difficulty"],(tuple(r["roles"]),r["plan"]))
        assert key not in keys
        keys.add(key)
        assert len(r["events"])==24
        rows=r["rows"]
        balance=[8,6,2,2,15,0]
        last=0
        idx=0
        active={}
        for order,(tick,event,choice,wanted) in enumerate(r["events"],1):
            assert event==order and tick>last and tick<8000
            last=tick
            outcomes.add((event,choice))
            while idx<len(rows) and rows[idx][0]<=tick:
                t,tag,n,change=rows[idx]
                if idx:assert rows[idx-1][0]<=t
                if tag=="send":
                    assert not active
                    active[n]=change
                if tag in ("recall","order"):
                    departure=active.pop(n)
                    if tag=="recall":
                        assert [a+b for a,b in zip(departure,change)]==[0]*6
                    else:
                        assert change[4]+departure[4]>0
                assert len(change)==6
                balance=[a+b for a,b in zip(balance,change)]
                assert min(balance)>=0
                tags[tag]+=1
                idx+=1
            assert balance==wanted
        assert idx==len(rows) and not active
        steps+=last
    teams={(0,1,2),(3,3,3),(5,4,0),(1,1,1),(2,0,1),(4,5,3)}
    plans={(team,0) for team in teams}|{((0,0,0),1)}|{((0,1,2),i) for i in (2,3,4)}
    assert keys==set(itertools.product([741,49283,0,4294967295],range(3),plans))
    assert outcomes=={(e,c) for e in range(1,25) for c in range({7:4,24:3}.get(e,2))}
    assert tags["credit"] and tags["recall"] and tags["send"]==tags["order"]+tags["recall"]
    return dict(cases=len(keys),steps=steps,receipts=len(keys)*24,options=len(outcomes),
                transactions=sum(tags.values()),counts=dict(tags))

def run(verify=True):
    policy=Path(__file__).parent
    inv=json.loads((kb/"preview-inventory.json").read_bytes())
    for name,sha in inv["sourceFiles"].items():
        assert digest(root/name)==sha,name
    scripts={p.name:digest(p) for p in (Path(__file__),policy/"campaign.rs")}
    out=kb/"campaign-audit.json"
    if verify:
        data=json.loads(out.read_bytes())
        assert data["source"]==inv["source"] and data["scripts"]==scripts
        assert data["summary"]==check(data["cases"])
        return data["summary"]
    deps=root/"target/package/release/deps"
    if not deps.exists():
        deps=root/"target/release/deps"
    assert deps.exists(),"Build offline with cargo test --release --locked first"
    dest.mkdir(exist_ok=True,parents=True)
    source=dest/"audit-main.rs"
    source.write_text('#![allow(dead_code)]\n'+'\n'.join(
        f'#[path=r"{p}"] mod {p.stem};' for p in sorted((root/"src").glob("*.rs"))
        if "mod "+p.stem+";" in (policy/"replay.rs").read_text()
    )+f'\n#[path=r"{policy/"campaign.rs"}"] mod campaign;\nfn main(){{std::thread::Builder::new().stack_size(8*1024*1024).spawn(campaign::main).unwrap().join().unwrap();}}\n')
    exe=dest/"audit-main.exe"
    args=["rustc","--edition=2021","-O",str(source),"-L","dependency="+str(deps)]
    for lib in ("serde","serde_json"):
        files=list(deps.glob("lib"+lib+"-*.rlib"))
        assert len(files)==1
        args.extend(["--extern",lib+"="+str(files[0])])
    subprocess.run([*args,"-o",exe],check=True)
    cases=json.loads(subprocess.check_output([exe]))
    summary=check(cases)
    out.write_text(json.dumps(dict(source=inv["source"],scripts=scripts,summary=summary,cases=cases),
                              separators=(",",":"))+"\n",encoding="utf8")
    return summary
if __name__=="__main__":print(run("--check" in sys.argv))

