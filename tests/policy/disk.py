"""Compile a private copy replacing the one storage write with a partial-write failure."""
import hashlib,json,subprocess,tempfile
from pathlib import Path
from compare import root,kb,dest

def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def main():
    inventory=json.loads((kb/"preview-inventory.json").read_text())
    for file,signature in inventory["sourceFiles"].items():
        assert digest(root/file)==signature
    runner=Path(__file__).with_name("disk.rs")
    harness=(root/"tests/policy/replay.rs").read_text()
    stamp=(Path(__file__).resolve().parents[2]/"src/storage.rs").read_text(encoding="utf8")
    marker="out.write_all(bytes)?;"
    assert stamp.count(marker)==1
    with tempfile.TemporaryDirectory(dir=dest) as tmp:
        work=Path(tmp)
        adjusted=work/"storage.rs"
        adjusted.write_text(stamp.replace(marker,"crate::disk::write(&mut out,bytes,p)?;"),encoding="utf8")
        parts=['#![allow(dead_code,unused_imports)]']
        for file in sorted((root/'src').glob('*.rs'))+[runner]:
            if file.stem=='disk' or 'mod '+file.stem+';' in harness:
                if file.stem=="storage":file=adjusted
                parts.append(f'#[path = r"{file.resolve()}"] mod {file.stem};')
        parts.append('fn main(){disk::run()}')
        src=work/"main.rs"
        src.write_text('\n'.join(parts),encoding="utf8")
        deps=root/'target/package/release/deps'
        binary=work/"disk.exe"
        args=['rustc','--edition=2021','-O','-C','codegen-units=1',str(src),'-L','dependency='+str(deps)]
        for lib in ['serde','serde_json']:
            rlibs=list(deps.glob('lib'+lib+'-*.rlib'))
            assert len(rlibs)==1
            args+=['--extern',lib+'='+str(rlibs[0])]
        subprocess.run(args+['-o',binary],check=True)
        rows=json.loads(subprocess.check_output([binary],cwd=work))
        assert len(rows)==12
        report=dict(base=inventory["source"],fault="simulated Windows ERROR_DISK_FULL on isolated file",hardware=False,
                    scripts={x.name:digest(x) for x in (runner,Path(__file__))},rows=rows)
        report["failuresPerCase"]=3
        (kb/"preview-disk.json").write_text(json.dumps(report,indent=2)+"\n",encoding="utf8")
        print("Twelve cases, three failed saves each",[(r["slot"],r["failed"],r["retry"]) for r in rows if r["phase"]==2])
if __name__=="__main__":main()
