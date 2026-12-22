// Exercise the host stopwatch offline with a deterministic monotonic clock.
const fs=require("node:fs"),vm=require("node:vm"),assert=require("node:assert/strict");
const script=fs.readFileSync("clock.html","utf8").match(/<script>([\s\S]+?)<\/script>/)[1];
const build=JSON.parse(fs.readFileSync("BUILD.json","utf8"));
async function trial(exit,repeat=false){
  const nodes={},el=id=>nodes[id]??={value:"",append(){},setAttribute(){}};
  let now=0,blob,accept=true,anchor={click(){}};
  const state=vm.createContext({
    document:{getElementById:el,createElement:type=>type==="a"?anchor:{setAttribute(){}}},
    Option:function(){},setInterval(){},setTimeout(){},window:{addEventListener(){}},
    Blob,URL:{createObjectURL(b){blob=b;return "local";}},
    performance:{now:()=>now},confirm:()=>accept
  });
  vm.runInContext(script,state);
  const pick=i=>vm.runInContext("controls["+i+"].onclick()",state);
  const click=id=>el(id).onclick();
  el("person").value="P01";el("device").value="A";el("ref").value="=leak";
  click("start");assert.equal(el("start").disabled,false);
  if(repeat){
    el("again").checked=true;el("again").onchange();
    el("ref").value="EX0";el("seq").value="0";click("start");assert.equal(el("start").disabled,false);
    el("seq").value="1";click("start");assert.equal(el("start").disabled,true);
    now=240001;pick(1);pick(5);now+=60001;pick(4);now+=70001;pick(3);now+=90001;pick(0);
    now+=120001;click("stop");click("export");assert.equal(blob,undefined);
    el("focus").value="family";el("outcome").value="open";click("stop");click("export");
    assert.equal(anchor.download,"followup-"+build.engine.slice(0,8)+"-P01-1.csv");
    const [header,row]=(await blob.text()).trim().split("\r\n").map(s=>s.split(","));
    assert.deepEqual(header,build.columns["followups.csv"]);
    assert.deepEqual(row.slice(0,4),["P01","1","A","family"]);
    assert.deepEqual(row.slice(4,9).map(Number),[9.66675,6.000033,1.000017,1.500017,1.166683]);
    return row;
  }
  el("ref").value="QA0";click("start");assert.equal(el("start").disabled,true);
  now=60_000;pick(2);el("result").value="0";click("stop");click("export");
  assert.equal(blob,undefined);
  if(exit){
    el("result").value="technical";click("stop");click("export");
  }else{
    now=1800_000;pick(3);now+=60_000;pick(4);now+=120_000;pick(5);now+=300_000;pick(0);
    now+=1200_000;accept=false;pick(1);accept=true;pick(1);
    now+=5400_000;pick(0);pick(2);now+=6000_000;click("stop");
    now+=90_000;click("export");
  }
  assert.equal(anchor.download,"session-"+build.engine.slice(0,8)+"-P01.csv");
  const [header,row]=(await blob.text()).trim().split("\r\n").map(s=>s.split(","));
  assert.deepEqual(header,build.columns["sessions.csv"]);
  assert.deepEqual(row.slice(0,4),["P01","A",build.version,"741"]);
  assert.deepEqual(row.slice(4,9).map(Number),exit?[1,0,0,0,0]:[50,90,100,1,2]);
  assert.deepEqual(row.slice(9),[exit?"":"0","QA0",exit?"technical":"",exit?"0.000000":"5.000000",build.engine,build.archive]);
  return row;
}
Promise.all([trial(false),trial(true),trial(false,true)]).then(rows=>console.log(JSON.stringify(rows))).catch(e=>{console.error(e);process.exitCode=1});
