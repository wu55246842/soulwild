"""Compare post-season spending formulas with the frozen preview engine sources."""
import hashlib,json,subprocess,os,sys
from pathlib import Path
from compare import root,kb,dest

def main():
    os.chdir(root)
    simulation="crews" if "--crews" in sys.argv else "ports" if "--ports" in sys.argv else "rates"
    inventory=json.loads((kb/"preview-inventory.json").read_text())
    for file,signature in inventory["sourceFiles"].items():
        assert hashlib.sha256(Path(file).read_bytes()).hexdigest()==signature
    files=sorted(Path('src').glob('*.rs'))
    # Only use the offline world modules listed in the common replay harness.
    harness=Path('tests/policy/replay.rs').read_text()
    parts=['#![allow(dead_code)]']
    for file in files+[Path('tests/policy')/(simulation+'.rs')]:
        if file.stem==simulation or 'mod '+file.stem+';' in harness:
            parts.append(f'#[path = r"{file.resolve()}"] mod {file.stem};')
    # The standalone harness contains several cloned campaign worlds. Use a
    # bounded worker stack instead of the platform main-thread default.
    parts.append('fn main(){std::thread::Builder::new().stack_size(8*1024*1024).spawn(||println!("{}",'+simulation+'::study())).unwrap().join().unwrap();}')
    source=dest/(simulation+'.rs')
    source.write_text('\n'.join(parts),encoding='utf8')
    deps=Path('target/package/release/deps')
    binary=dest/(simulation+'.exe')
    args=['rustc','--edition=2021','-O','-C','codegen-units=1',str(source),'-L','dependency='+str(deps)]
    for lib in ['serde','serde_json']:
        rlibs=list(deps.glob('lib'+lib+'-*.rlib'))
        assert len(rlibs)==1
        args+=['--extern',lib+'='+str(rlibs[0])]
    subprocess.run(args+['-o',binary],check=True)
    restock=simulation=="crews" and "--restock" in sys.argv
    data=json.loads(subprocess.check_output([binary]+(["--restock"] if restock else [])))
    data["source"]=inventory["source"]
    data["scripts"]={str(f.name):hashlib.sha256(f.read_bytes()).hexdigest() for f in [Path(__file__),Path(__file__).with_name(simulation+".rs")]}
    if simulation=="crews":
        assert len(data["rows"])==1296 and not data["paidCalls"]
        (kb/("preview-restock.json" if restock else "preview-crews.json")).write_text(json.dumps(data,separators=(",",":"))+"\n",encoding="utf8")
        print("Full team permutations",len(data["rows"]))
        return
    if simulation=="ports":
        data["steps"]=sum(v["elapsed"] for r in data["rows"] for v in r["options"])
        for r in data["rows"]:
            print(r["seed"],[(v["choice"],v["jobs"],v["maxGap"],sum(v["empty"]),sum(v["queue"]),v["lowEnergyNoFood"],v["peakAfter100Days"]) for v in r["options"]])
        (kb/'preview-guild-ports.json').write_text(json.dumps(data,indent=2)+'\n',encoding='utf8')
        return
    assert len(data["rows"])==6
    for row in data["rows"]:
        controls=row['variants']
        assert [r['policy'] for r in controls]==[0,1,2]
        assert len({r['jobs'] for r in controls})==1
        assert len({tuple(r['firstFood']) for r in controls})==1
        for r in controls:
            assert [a+b for a,b in zip(r['spent'],r['samples'][-1])]==controls[0]['samples'][-1]
            assert max(r['firstFood'])<=1080 and not any(r['emptyStepsAfterWarmup'])
        print(row['seed'],row['emergency'],[r['samples'][-1] for r in controls],controls[2]['dailyPeakAfter100Days'])
    assert data["steps"]==sum(v["elapsed"] for r in data["rows"] for v in r["variants"])
    (kb/'experiment-guild.json').write_text(json.dumps(data,indent=2)+'\n',encoding='utf8')

if __name__=='__main__':
    main()
