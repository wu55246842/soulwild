"""Paired, offline nine-arm experiment with real campaign logic."""
from pathlib import Path
import json,hashlib,tempfile,subprocess,sys,itertools
base=Path(__file__).resolve().parent
root=base.parents[1]
kb=root/"knowledge_base"
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def summarize(rows):
    ref=json.loads((kb/"preview-expeditions.json").read_bytes())
    def key(r):return tuple(r[k] for k in ("seed","difficulty","role"))
    reference={key(x):x for x in ref}
    cases={(*key(r),r["arm"]) for r in rows}
    assert len(rows)==len(cases)==648 and cases==set(itertools.product([0,741,49283,4294967295],range(3),range(6),range(9)))
    groups={}
    for r in rows:
        a=r["arm"]
        group=groups.setdefault(str(a),dict(missions=0,late=0,via=0,lit=0,saved=0,exact=0,wrongSide=0,
            lateByDifficulty=[0,0,0],ticks=0,jobs=0,rescues=0,delivered=0,missed=0,endings=[0,0,0]))
        for k in ("ticks","jobs","rescues","delivered","missed"):group[k]+=r[k]
        group["endings"][r["ending"]]+=1
        assert len(r["missions"])==6 and (r["cost"]>0)==(a>=5)
        for i,m in enumerate(r["missions"]):
            s=m["survey"]
            if not a:assert s==reference[key(r)]["surveys"][i]
            d=m["departure"]
            assert d["automatic"] and d["priority"]==(0 if a==0 else 1+(a-1)%2)
            assert (not d["lamp"] or a in (3,4,7,8)) and d["lamp"]==(d["saved"]>0)
            assert m["opened"]<=d["tick"]<=m["arrived"] and s[4]==m["arrived"]-m["opened"]
            assert s[3]==(m["arrived"]<=m["deadline"])
            group["missions"]+=1
            group["late"]+=not s[3]
            group["lateByDifficulty"][r["difficulty"]]+=not s[3]
            group["via"]+=s[1]
            group["lit"]+=d["lamp"]
            group["saved"]+=d["saved"]
            group["exact"]+=d["expected"]==m["arrived"]
            group["wrongSide"]+=(d["expected"]<=m["deadline"])!=s[3]
    return groups
def main():
    inv=json.loads((root/"knowledge_base"/"preview-inventory.json").read_bytes())
    for name,h in inv["sourceFiles"].items():assert digest(root/name)==h
    deps=root/"target/package/release/deps"
    if not deps.exists():deps=root/"target/release/deps"
    with tempfile.TemporaryDirectory(prefix="sw-decisions-") as tmp:
        folder=Path(tmp)
        entry=folder/"main.rs"
        source=["#![allow(dead_code)]"]
        modules="bonds calling challenge contracts field guild harbors pledges rescue sim storage voyage watch works world"
        for mod in modules.split():source.append(f'#[path=r"{root}/src/{mod}.rs"] mod {mod};')
        source.append(f'#[path=r"{base}/survey.rs"] mod cases;fn main(){{cases::main();}}')
        entry.write_text("\n".join(source),encoding="utf8")
        exe=folder/"cases.exe"
        args=["rustc","--edition=2021","-O","-C","codegen-units=1",str(entry),"-L","dependency="+str(deps)]
        for lib in ("serde","serde_json"):
            files=list(deps.glob("lib"+lib+"-*.rlib"))
            assert len(files)==1
            args.extend(["--extern",lib+"="+str(files[0])])
        subprocess.run([*args,"-o",exe],check=True,cwd=folder)
        rows=json.loads(subprocess.check_output([exe],cwd=folder))
    info=summarize(rows)
    data=dict(base=inv["source"],scripts={p.name:digest(p) for p in [Path(__file__),base/"survey.rs"]},
              summary=info,rows=rows)
    out=kb/"preview-dispatch.json"
    if "--compare" in sys.argv:assert data==json.loads(out.read_bytes())
    else:out.write_text(json.dumps(data,separators=(",",":"))+"\n",encoding="utf8")
    print(info)
if __name__=="__main__":main()
