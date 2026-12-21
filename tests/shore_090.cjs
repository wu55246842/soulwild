// Node Canvas reference rendering of actual game code. No browser or desktop UI.
const fs = require("node:fs"), vm = require("node:vm"), path = require("node:path");
const assert = require("node:assert/strict"), crypto = require("node:crypto");
const {createCanvas} = require(process.env.SW_CANVAS || "../target/shore-art/node_modules/@napi-rs/canvas");
const dir = process.argv[2];
const html = fs.readFileSync("ui/index.html","utf8");
const js = ["story","locale","voyage"].reduce((s,n)=>s.replace("/* "+n.toUpperCase()+" */",()=>fs.readFileSync("ui/"+n+".js","utf8")),
  html.split("<script>")[1].split("</script>")[0]);
const read = n=>JSON.parse(fs.readFileSync(path.join(dir,n+".json")));
const sha = b=>crypto.createHash("sha256").update(b).digest("hex");
const map = read("map"), original = read("state");
const png = {};
async function check(lang) {
  const {noop,els,doc,events} = require("./dom.cjs")(html);
  const element = doc.createElement;
  doc.createElement = tag=>tag==="canvas"?createCanvas(32,32):element(tag);
  const canvas = els.map = createCanvas(960,560);
  Object.assign(canvas,{clientWidth:960,clientHeight:560,style:{},setPointerCapture:noop});
  els.mini=createCanvas(224,160);
  const errors=[];
  let snapshot = structuredClone(original);
  const sandbox=vm.createContext({
    document:doc, performance, setTimeout, clearTimeout, setInterval:noop, clearInterval:noop,
    requestAnimationFrame:noop, confirm:()=>true,localStorage:{getItem:k=>k==="sw.lang"?lang:null},
    console:{error:e=>errors.push(String(e))},
    fetch:async(url,options)=>{
      assert.ok(!options && ["/map","/state"].includes(url));
      return {ok:true,json:async()=>url==="/map"?map:snapshot};
    }
  });
  const run=s=>vm.runInContext(s,sandbox);
  const key=key=>events.keydown({key,target:{closest:()=>null},preventDefault:noop});
  const render=(t=2500)=>run("render("+t+")");
  const shot=name=>{
    const data=canvas.toBuffer("image/png");
    png[name]=sha(data);
    fs.writeFileSync(path.join(dir,name+".png"),data);
  };
  function tap(x,y,delta=0,cancel=false) {
    const e={target:canvas,clientX:x,clientY:y,offsetX:x,offsetY:y,button:0,pointerId:1};
    canvas.onpointerdown(e);
    e.clientX+=delta;
    canvas.onpointermove(e);
    if(cancel) canvas.onpointercancel(e);
    canvas.onpointerup(e);
  }
  run(js);
  await new Promise(r=>setImmediate(r));
  assert.deepEqual(errors,[]);
  run("closeDeck()");
  render();
  assert.ok(run("shores.length>100 && groves.length>20"));
  if(lang==="zh") shot("start");
  key("m");render();
  if(lang==="zh") shot("islands");
  assert.equal(run("portHits.length"),5);
  const dot=run("actorHits.find(a=>a.i===1)");
  tap(dot.x,dot.y);
  assert.equal(run("scale"),28);
  assert.equal(run("selected"),1);
  for(let i=0;i<5;i++){
    key("m");render();
    const p=run("portHits.find(p=>p.i==="+i+")");
    tap(p.x,p.y+14);
    assert.equal(run("inspected"),i);
    assert.equal(els.portCard.hidden,false);
    assert.ok(els.portStock.textContent.includes(lang==="zh"?"药草":"Herbs"));
    assert.ok(els.portStock.textContent.includes(String(original.voyage.ports[i].stock[2])));
    await els.portMarket.onclick();
    assert.equal(run("port"),i);
    assert.equal(run("tab"),1);
    run("closeDeck()");
  }
  key("p");key("ArrowLeft");assert.equal(run("inspected"),4);
  els.portNext.onclick();assert.equal(run("inspected"),0);
  key("Escape");assert.equal(els.portCard.hidden,true);
  run("scale=26; setFollow(false); cx=68;cy=31");
  render();
  if(lang==="zh") shot("coast");
  key("t");
  assert.equal(els.trailInfo.hidden,false);
  assert.ok(els.trailInfo.textContent.includes(lang==="zh"?"实线":"Solid"));
  key("t");
  assert.equal(els.trailInfo.hidden,true);
  const anchor=run("cx+(303-480)/scale");
  canvas.onwheel({offsetX:303,offsetY:134,deltaY:-1,preventDefault:noop});
  assert.ok(Math.abs(anchor-run("cx+(303-480)/scale"))<1e-9);
  snapshot=structuredClone(original);
  snapshot.agents.forEach(a=>a.pos=snapshot.sites[0].pos);
  snapshot.tick=210;snapshot.storm=false;
  snapshot.sites[1].ready=300;
  await run("poll()");
  run("closeDeck(); reduced=true; scale=32; setFollow(true); selected=0");
  render();
  if(lang==="en") shot("night");
  const frozen=sha(canvas.toBuffer("image/png"));
  render(4000);assert.equal(frozen,sha(canvas.toBuffer("image/png")));
  for(let i=0;i<3;i++){
    const p=run("actorHits.find(a=>a.i==="+i+")");
    tap(p.x,p.y-4*p.k,2);
    assert.equal(run("selected"),i);
    assert.equal(run("follow"),true);
    render();
  }
  const first=run("actorHits.find(a=>a.i===0)");
  tap(first.x,first.y,0,true);
  assert.equal(run("selected"),2);
  tap(first.x,first.y,30);
  assert.equal(run("selected"),2);
  assert.equal(run("follow"),false);
  snapshot.storm=true;
  await run("poll()");
  run("closeDeck()");
  run("reduced=false;inspectPort(0);closePort()");
  render(3600);
  if(lang==="en") shot("storm");
  snapshot=read("moving");
  await run("poll()");
  run("closeDeck(); selected=1; setFollow(true); scale=22;reduced=true");
  render();
  const empty=sha(canvas.toBuffer("image/png"));
  key("t");render();
  assert.ok(snapshot.agents[1].history.length>5);
  assert.notEqual(sha(canvas.toBuffer("image/png")),empty);
  if (lang==="zh") shot("trail");
  assert.equal(errors.length,0);
}
(async()=>{
  await check("zh");await check("en");
  assert.equal(new Set(Object.values(png)).size,6);
  console.log(JSON.stringify({seed:map.seed,languages:["zh","en"],marketLinks:10,stackedSelections:6,
    renders:png,synthetic:["night","storm"],desktopWindow:false,modelCalls:0}));
})().catch(e=>{console.error(e);process.exitCode=1});
