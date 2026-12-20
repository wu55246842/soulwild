"""In-memory synthetic form checks. Never write simulated observations to a results file."""
from pathlib import Path
import csv,io,json,subprocess
from playtest import score
root=Path(__file__).resolve().parents[1]
script=r"""
const vm=require("node:vm"),fs=require("node:fs"),assert=require("node:assert/strict");
const src=fs.readFileSync("knowledge_base/playtest.html","utf8").split("<script>")[1].split("</script>")[0];
const mock=()=>({value:"",append(){},replaceChildren(){}});
const elements={};
let now=1;
const ctx=vm.createContext({document:{getElementById:id=>elements[id]??=mock(),createElement:mock},window:{addEventListener(){}},performance:{now:()=>now},Option:class{},setInterval(){}});
const run=s=>vm.runInContext(s,ctx);
run(src);
assert.deepEqual(Array.from(run("counts(rows)")),[0,0,0,0]);
elements.start.onclick();now+=300000;elements.stop.onclick();
assert.equal(+run("control.seconds.value"),300);
for(let i=0;i<10;i++){
    run("select("+i+")");
    const control=run("control");
    const values={independent:"1",seconds:i<8?"300":"301",guided:"1",helped:"0",route:"light",explained:"1",alternative:i<7?"1":"0",continued:i<6?"1":"0",evidence:"fixture"+i,notes:'=1+2,"test"\nnext'};
    for(const [k,v] of Object.entries(values))control[k].value=v;
    elements.save.onclick();
}
console.log(JSON.stringify([run("counts(rows)"),run("csv(rows)")]));
"""
totals,raw=json.loads(subprocess.check_output(["node","-e",script],cwd=root))
assert totals==[10,8,7,6]
rows=list(csv.DictReader(io.StringIO(raw.lstrip("\ufeff"))))
assert rows[0]["notes"].startswith("'=")
assert score(rows)["thresholdsReached"]
rows[0]["helped"]="1"
assert not score(rows)["thresholdsReached"]
rows[1]["evidence"]=rows[0]["evidence"]
try:
    score(rows)
except AssertionError as exc:
    assert "unique evidence" in str(exc)
else:
    raise AssertionError("Duplicate evidence accepted")
print("PASS synthetic observer timing, CSV, thresholds and duplicate detection. No human results generated.")

