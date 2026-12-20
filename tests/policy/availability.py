"""Recompile only the isolated offline study with an experimental availability check."""
import hashlib,json,subprocess,tempfile
from pathlib import Path
from compare import root,kb,dest

def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def main():
    inventory=json.loads((kb/"preview-inventory.json").read_text())
    for file,signature in inventory["sourceFiles"].items():
        assert digest(root/file)==signature
    baseline=json.loads((kb/"preview-crews.json").read_text())
    runner=Path(__file__).with_name("crews.rs")
    assert digest(runner)==baseline["scripts"]["crews.rs"]
    harness=runner.with_name("replay.rs").read_text()
    stamp=(root/"src/pledges.rs").read_text(encoding="utf8")
    if "if id == 2 && self.ledger.herb < 2" in stamp:
        import sys
        sys.path.insert(0,str(root/"tests"))
        from check_pledges import comparison
        print("Availability rule is deployed. Validating against frozen experiment.",comparison())
        return
    marker='if self.ports[k].patients >= 3'
    assert stamp.count(marker)==1
    proposal="if id==2 && self.ledger.herb<2 {return 2;}\n        "
    with tempfile.TemporaryDirectory(dir=dest) as tmp:
        work=Path(tmp)
        adjusted=work/"pledges.rs"
        adjusted.write_text(stamp.replace(marker,proposal+marker),encoding="utf8")
        parts=['#![allow(dead_code)]']
        for file in sorted((root/'src').glob('*.rs'))+[runner]:
            if file.stem=='crews' or 'mod '+file.stem+';' in harness:
                if file.stem=="pledges":file=adjusted
                parts.append(f'#[path = r"{file.resolve()}"] mod {file.stem};')
        parts.append('fn main(){println!("{}",crews::study());}')
        src=work/"main.rs"
        src.write_text('\n'.join(parts),encoding="utf8")
        deps=root/'target/package/release/deps'
        binary=work/"clinic.exe"
        args=['rustc','--edition=2021','-O','-C','codegen-units=1',str(src),'-L','dependency='+str(deps)]
        for lib in ['serde','serde_json']:
            rlibs=list(deps.glob('lib'+lib+'-*.rlib'))
            assert len(rlibs)==1
            args+=['--extern',lib+'='+str(rlibs[0])]
        subprocess.run(args+['-o',binary],check=True)
        data=json.loads(subprocess.check_output([binary]))
        assert len(data["rows"])==1296 and not data["paidCalls"]
        changes=[y for x,y in zip(baseline["rows"],data["rows"]) if x!=y]
        out=dict(base=inventory["source"],script=digest(Path(__file__)),adjusted=digest(adjusted),
                 experiment=proposal.strip(),cases=len(data["rows"]),changed=changes,missed=data["clinic"],paidCalls=0)
        (kb/"preview-availability.json").write_text(json.dumps(out,separators=(",",":"))+"\n",encoding="utf8")
        print("Changed",len(changes),"missed",len(data["clinic"]),"different endings",sum(x[3]!=y[3] for x,y in zip(baseline["rows"],data["rows"])))
if __name__=="__main__":main()
