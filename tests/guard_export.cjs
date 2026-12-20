// Run only the host sheet logic against a plain, in-memory stand-in. No browser or network.
const fs=require("node:fs"),vm=require("node:vm"),assert=require("node:assert/strict");
const script=fs.readFileSync("playtest.html","utf8").match(/<script>([\s\S]+?)<\/script>/)[1];
const el=()=>({value:"",append(){},click(){},replaceChildren(){}});
const nodes={}, anchor=el();
let blob;
const state=vm.createContext({
  document:{getElementById:id=>nodes[id]??=el(),createElement:type=>type==="a"?anchor:el()},
  Option:function(){},setInterval(){},setTimeout(){},window:{addEventListener(){}},
  Blob,URL:{createObjectURL(b){blob=b;return "local";}}
});
vm.runInContext(script,state);
const run=src=>vm.runInContext(src,state);
for(let i=0;i<10;i++){
  run("select("+i+")");
  const entry={independent:"1",seconds:i<8?"300":"301",guided:"1",helped:"0",route:i===9?"exit":"medicine",
    explained:i<7?"1":"0",alternative:i<7?"1":"0",continued:i<6?"1":"0",evidence:"QA"+i,notes:'=sample, "quote"\nline2'};
  const set=e=>run("for(const [k,v] of Object.entries("+JSON.stringify(e)+"))control[k].value=v");
  if(i===1){
    set({...entry,evidence:"qa0"});nodes.save.onclick();assert.equal(run("rows[1].independent"),undefined);
  }
  if(i===9){
    set({...entry,continued:"1"});nodes.save.onclick();assert.equal(run("rows[9].independent"),undefined);
  }
  set(entry);nodes.save.onclick();
}
assert.equal(run("counts(rows).join(',')"),"10,8,7,6");
nodes.download.onclick();
assert.match(anchor.download,/^soulwild-0\.8\.7-r2-10ebbc0c-\d+\.csv$/);
blob.text().then(data=>process.stdout.write(data));
