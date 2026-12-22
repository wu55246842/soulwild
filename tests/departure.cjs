// Only the game's DOM is simulated. All maps, plans and saves use the supplied engine.
const fs=require("node:fs"),path=require("node:path"),assert=require("node:assert/strict"),
  crypto=require("node:crypto"),vm=require("node:vm");
const {createCanvas}=require(process.env.SW_CANVAS||"../target/shore-art/node_modules/@napi-rs/canvas");
const origin="http://127.0.0.1:4388", dest=process.argv[2], images={};
const delay=ms=>new Promise(resolve=>setTimeout(resolve,ms));
async function until(predicate){
  for(let i=0;i<100;i++){if(predicate())return;await delay(25);}
  assert.fail("timed out: "+predicate);
}
const request=(suffix,init)=>fetch(origin+suffix,{...init,headers:{Origin:origin,...init?.headers},signal:AbortSignal.timeout(4000)});
async function post(data){
  const r=await request("/command",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(data)});
  assert.ok(r.ok,data.action);return r.json();
}
async function get(s){return (await request(s)).json();}
function save(name,canvas){
  const b=canvas.toBuffer("image/png");fs.writeFileSync(path.join(dest,name),b);
  images[name]=crypto.createHash("sha256").update(b).digest("hex");
}
async function run(lang,slot){
  const html=process.argv[3]==="--local" ? ["story","locale","voyage"].reduce((s,n)=>
    s.replace("/* "+n.toUpperCase()+" */",()=>fs.readFileSync("ui/"+n+".js","utf8")),
    fs.readFileSync("ui/index.html","utf8")) : await (await request("/")).text();
  const {doc,els,noop}=require("./dom.cjs")(html),create=doc.createElement;
  doc.createElement=t=>t==="canvas"?createCanvas(32,32):create(t);
  const errors=[], store=new Map([["sw.lang",lang]]), previews=[];
  let hold=false,release,reject=false,attempts=0,denyBegin=false,begin;
  const ctx=vm.createContext({document:doc,performance,setTimeout,clearTimeout,requestAnimationFrame:noop,
    setInterval:noop,clearInterval:noop,confirm:()=>true,console:{error:e=>errors.push(String(e))},
    localStorage:{getItem:k=>store.get(k)??null,setItem:(k,v)=>store.set(k,v)},
    async fetch(endpoint,opts){
      const d=opts?JSON.parse(opts.body):null;
      if(d?.action==="PreviewCrew"){
        if(reject)return {ok:false};
        const res=await request(endpoint,opts);
        assert.ok(res.ok);const data=await res.json();
        previews.push(data);
        if(hold){hold=false;await new Promise(r=>release=r);}
        return {ok:true,json:async()=>data};
      }
      if(d?.action==="Begin"){begin=d;attempts++;if(denyBegin)return {ok:false};}
      return request(endpoint,opts);
    }});
  const exec=s=>vm.runInContext(s,ctx), flatten=e=>[e,...Array.from(e.children||[]).flatMap(flatten)];
  const all=()=>flatten(els.paper);
  const find=c=>all().find(e=>e.className===c);
  const input=(id,value)=>{const el=doc.getElementById("crew-"+id);el.value=value;el.oninput();};
  const select=(sel,v)=>{sel.value=String(v);sel.onchange();};
  const card=i=>find("crewChoices").children[i];
  const start=async()=>{
    await exec("showDeck(4)");
    const b=all().find(x=>x.tag==="button" && /^(新旅程|New voyage)$/.test(x.textContent));assert.ok(b);b.onclick();
  };
  const chart=()=>find("crewRoute").children[1], status=()=>find("crewRoute").lastChild;
  const plan=()=>find("crewPlan").children.map(e=>e.textContent).join(" ");
  const look=()=>find("crewDetails").lastChild.children[3].lastChild;
  const embark=()=>all().find(x=>x.tag==="button" && /^(登船|Embark)$/.test(x.textContent));
  exec(html.split("<script>")[1].split("</script>")[0]);
  await exec("poll()");
  await start();
  const before=await get("/slots"), state=await get("/state");
  select(look(),4);
  input("name","Discarded");
  exec("closeDeck()");
  assert.equal(store.size,1);
  await start();
  assert.equal(+look().value,0);assert.notEqual(doc.getElementById("crew-name").value,"Discarded");
  for(const v of ["",-1,1.2,4294967296]){input("seed",v);assert.ok(embark().disabled);}
  input("seed",741);
  input("name","  ");assert.ok(embark().disabled);
  const zh=lang==="zh";
  input("name",zh?"云帆":"Skye");
  input("soul",zh?"谨慎":"Cautious");input("prompt",zh?"赚钱":"Trade");
  select(find("crewDetails").children[0].children[1].lastChild,3);
  assert.equal(doc.getElementById("crew-soul").value,zh?"谨慎":"Cautious");
  select(look(),4);
  hold=true;
  await until(()=>release);
  assert.equal(previews.at(-1).plans[0].first.kind,"fish");
  input("seed",0);
  input("soul",zh?"勇敢":"Brave");
  await until(()=>!chart().hidden);
  assert.equal(previews.at(-1).seed,0);
  assert.equal(previews.at(-1).plans[0].first.kind,"wolf");
  const latest=plan();release();await delay(30);
  assert.equal(plan(),latest);
  assert.match(latest,zh?/荒原狼/:/Wolves/);
  reject=true;input("seed",741);
  await until(()=>/暂不可用|unavailable/.test(status().textContent));
  assert.ok(!embark().disabled && chart().hidden);
  reject=false;
  find("crewSeed").lastChild.onclick();
  await until(()=>!chart().hidden);
  find("crewCompare").children[0].onclick();
  input("soul",zh?"谨慎":"Cautious");
  select(look(),2);
  await until(()=>!chart().hidden);
  assert.equal(previews.at(-1).plans[0].first.kind,"fish");
  assert.match(find("crewCompare").lastChild.textContent,zh?/多走 11 格/:/adds 11 tiles/);
  if(zh)save("compare.png",chart());
  card(2).onclick();
  assert.ok(!find("crewCompare").children[0].hidden);
  card(0).onclick();find("crewCompare").children[1].onclick();
  await until(()=>!chart().hidden);
  assert.equal(+look().value,4);
  assert.equal(previews.at(-1).plans[0].first.kind,"wolf");
  card(1).onclick();
  input("soul",zh?"勇敢":"Brave");input("prompt",zh?"赚钱":"Trade");
  await until(()=>!chart().hidden);
  assert.ok(find("crewConflict").textContent.length>0);
  input("soul",zh?"勇敢，绝不狩猎":"Brave, no hunting");
  input("prompt",zh?"先狩猎再去松针湾送药":"Hunt then help Pine Bay");
  card(2).onclick();
  input("prompt",zh?"探索失落花园":"Explore Lost Garden");
  const options=find("crewOptions").children;
  select(options[2].lastChild,1);select(options[3].lastChild,1);
  select(options[2].lastChild,0);
  assert.ok(options[3].hidden && +options[3].lastChild.value===0);
  card(0).onclick();
  assert.ok(find("crewCompare").children[1].hidden);
  await until(()=>!chart().hidden);
  const active=previews.at(-1);
  assert.equal(active.plans[1].stages[0].state,"blocked");
  assert.equal(active.plans[2].first.name,"失落花园");
  const labels=[];
  for(let i=0;i<3;i++){
    card(i).onclick();
    if(!zh)assert.doesNotMatch(plan(),/[\u4e00-\u9fff]|undefined/);
    labels.push(plan());
    if(zh)save("route-"+i+".png",chart());
  }
  assert.equal(store.size,1);
  assert.deepEqual(await get("/slots"),before);
  const next=await get("/state");
  assert.equal(next.tick,state.tick);assert.deepEqual(next.agents,state.agents);
  assert.equal(next.generation,state.generation);
  const button=embark();
  denyBegin=true;await button.onclick();
  assert.equal(store.size,1);assert.ok(!button.disabled);
  denyBegin=false;
  await Promise.all([button.onclick(),button.onclick()]);
  assert.equal(attempts,2);
  assert.equal(begin.delegate_letters,false);
  assert.ok(begin.livelihoods && begin.villages && begin.society);
  assert.equal(begin.personas[0].name,zh?"云帆":"Skye");
  assert.deepEqual(begin.roles,[3,1,2]);
  assert.equal(store.get("sw.look."+slot+".0"),"3,0,0,4");
  assert.equal(exec("travelerLook(0)[3]"),4);
  assert.equal(exec("game.slot"),slot);
  const saved=await get("/state");
  assert.deepEqual(saved.agents.map(a=>a.persona),begin.personas);
  assert.deepEqual((await get("/map")).tiles,active.tiles);
  assert.equal(saved.voyage.callings[0].role,3);
  assert.equal(saved.voyage.living.villages.residents.length,60);
  assert.equal(saved.voyage.living.villages.society.heroes.length,3);
  assert.equal(saved.tick,0);
  await post({action:"Auto",instance:saved.voyage.id,value:true});
  let moved;
  for(let i=0;i<100;i++){
    moved=await get("/state");
    if(moved.tick>=2)break;
    await delay(10);
  }
  assert.ok(moved.tick>=2);
  for(let i=0;i<3;i++){
    const a=moved.agents[i], first=active.plans[i].first;
    assert.equal(moved.sites[a.dest]?.id,first.site,JSON.stringify([lang,i,moved.tick,a.mind,a.history,a.reason,first.kind]));
    assert.deepEqual(a.history.slice(1).concat(a.path.slice().reverse()),first.path);
  }
  await post({action:"Speed",value:8});
  let arrival;
  for(let i=0;i<50;i++){
    arrival=await get("/state");
    if(arrival.activities[0].length)break;
    await delay(85);
  }
  await post({action:"Speed",value:0});
  const receipt=arrival.activities[0].at(-1);
  assert.equal(receipt.kind,"wolf");
  assert.equal(arrival.sites[receipt.site].id,active.plans[0].first.site);
  await post({action:"Load",slot,backup:0});
  assert.deepEqual((await get("/state")).agents.map(a=>a.persona),begin.personas);
  assert.deepEqual(errors,[]);
  return {lang,slot,labels,first:active.plans.map(p=>p.first),receipt,apiCalls:arrival.cloud.stats.calls,previews:previews.length};
}
(async()=>{
  await post({action:"Speed",value:0});
  const results=[await run("zh",1),await run("en",2)];
  assert.deepEqual(results[0].first,results[1].first);
  assert.ok(results.every(r=>r.apiCalls===0));
  assert.equal(new Set(Object.values(images)).size,4);
  assert.ok((await post({action:"Quit"})).saved);
  console.log(JSON.stringify({results,images}));
})().catch(e=>{console.error(e);process.exitCode=1});
