// Render the supplied engine's embedded UI with a simulated DOM, never a real user profile.
const fs=require("node:fs"), path=require("node:path"), crypto=require("node:crypto"),
  vm=require("node:vm"),assert=require("node:assert/strict");
const {createCanvas}=require(process.env.SW_CANVAS||"../target/shore-art/node_modules/@napi-rs/canvas");
const src=process.argv[2], dest=process.argv[3];
const read=n=>fs.readFileSync(path.join(src,n),"utf8");
const html=read("index.html"), states=JSON.parse(read("samples.json")), map=JSON.parse(read("map.json"));
const code=html.split("<script>")[1].split("</script>")[0];
const sha=b=>crypto.createHash("sha256").update(b).digest("hex");
const names=["春","夏","秋","冬"], english=["Spring","Summer","Autumn","Winter"];
const result={images:{},captures:[],drafts:[],reduced:true,comparison:"same position, same hour, weather off, initial crew"};
const sheet=createCanvas(1280,816), pen=sheet.getContext("2d");
function store(file,canvas){
  const b=canvas.toBuffer("image/png");fs.writeFileSync(path.join(dest,file),b);
  result.images[file]=sha(b);
}
const text=e=>[e.textContent,...(e.children||[]).map(text)].join(" ");
async function play(lang){
  const {doc,events,els,noop}=require("./dom.cjs")(html);
  const make=doc.createElement;
  doc.createElement=t=>t==="canvas"?createCanvas(32,32):make(t);
  const canvas=els.map=createCanvas(640,360);
  Object.assign(canvas,{clientWidth:640,clientHeight:360,style:{}});
  els.mini=createCanvas(224,160);
  const errors=[],key=k=>events.keydown({key:k,target:{closest:()=>null},preventDefault:noop});
  let sample=states[0];
  const ctx=vm.createContext({document:doc,performance,requestAnimationFrame:noop,setTimeout,clearTimeout,
    setInterval:noop,clearInterval:noop,localStorage:{getItem:k=>k==="sw.lang"?lang:null},
    console:{error:e=>errors.push(String(e))},fetch:async (url,opts)=>{
      assert.ok(!opts && ["/map","/state"].includes(url));
      return {ok:true,json:async()=>structuredClone(url==="/map"?map:sample)};
    }});
  const run=s=>vm.runInContext(s,ctx);
  run(code);await run("poll()");
  run("closeDeck();setFollow(false);cx=56;cy=39;scale=22;reduced=true");
  key("c");assert.ok(els.almanac.open);
  const seen=[];
  for(const [j,s] of states.entries()){
    sample=s;await run("poll()");const i=j%4;
    assert.ok(els.weather.textContent.includes((lang==="en"?english:names)[i]));
    assert.equal(els.calendarBody.children[1].children.length,4);
    assert.ok(els.calendarBody.children[4].children[i].className.includes("cropNow"));
    if(lang==="en"){
      // Custom names travel with the save, including across a UI language switch.
      assert.ok(text(els.calendarBody).includes(s.agents[0].persona.name));
      assert.doesNotMatch(text(els.calendarBody).replace(s.agents[0].persona.name,""),/[\u4e00-\u9fff]|undefined/);
      for(const str of ["秋果丰收，采果换钱","冬季鱼少，改采铜矿","夏季鱼群靠岸，捕鱼换钱",
          "采到 2 份浆果","采到 3 份浆果","采到 6 份浆果","采到 3 株月光草","采到 1 株月光草","捕到 4 条鱼，获得 1 金","捕到 2 条鱼，获得 2 金"]){
        ctx.reason=str;assert.doesNotMatch(run("tr(reason)"),/[\u4e00-\u9fff]/);
      }
    }
    assert.match(run("harvestLabel('fish')"),new RegExp("\\+"+s.climate.cycle[i].fish+"$"));
    run("render(1300)");
    const still=sha(canvas.toBuffer("image/png"));run("render(4180)");
    assert.equal(still,sha(canvas.toBuffer("image/png")));
    const terrain=sha(run("terrain").toBuffer("image/png"));
    seen.push(terrain);
    if(lang==="zh" && j<4){
      store("live-"+i+".png",canvas);
      result.captures.push({tick:s.tick,storm:s.storm,terrain});
      // Same hour and party on all four images. Retain the actual seasonal terrain.
      ctx.fixture=structuredClone(states[0]);
      ctx.fixture.climate=structuredClone(s.climate);
      ctx.fixture.tick=0;ctx.fixture.speed=0;ctx.fixture.storm=false;
      run("game=fixture;render(0)");
      const x=i%2*640,y=Math.floor(i/2)*408;
      pen.fillStyle="#132e31";pen.fillRect(x,y,640,408);
      pen.drawImage(canvas,x,y+48);
      pen.fillStyle=["#ffbfbf","#bbdf86","#ffc276","#d9f3ff"][i];
      pen.font='bold 20px "Microsoft YaHei UI"';pen.fillText(names[i]+"　"+english[i].toUpperCase(),x+16,y+31);
      const season=s.climate.cycle[i];
      pen.fillStyle="#e0e7d9";pen.font='15px "Microsoft YaHei UI"';
      pen.fillText("浆果 "+season.berries+"     鱼 "+season.fish+"     月光草 "+season.herbs+"     风浪 "+season.storm_percent+"%",x+346,y+30);
      if(i===3){
        run("game.storm=true;game.speed=1;reduced=false;render(1400)");
        store("snow.png",canvas);
        run("reduced=true");
      }
    }
  }
  assert.equal(new Set(seen).size,4);assert.equal(seen.at(-1),seen[0]);
  els.calendarClose.onclick();
  assert.ok(!els.almanac.open);
  assert.deepEqual(errors,[]);
}
async function draft(lang){
  const {doc,events,els,noop}=require("./dom.cjs")(html);
  const origin="http://127.0.0.1:4388";
  const send=async data=>{
    const response=await fetch(origin+"/command",{method:"POST",headers:{Origin:origin,"Content-Type":"application/json"},body:JSON.stringify(data)});
    assert.ok(response.ok);return response.json();
  };
  const state=async()=>(await fetch(origin+"/state")).json();
  const initial=await state(),zh=lang==="zh";
  const person={name:zh?"海风":"Gale",soul:zh?"谨慎，绝不钓鱼":"Cautious, no fishing",prompt:zh?"赚钱":"Trade"};
  const setup=await send({action:"Edit",index:0,generation:initial.generation,revision:initial.agents[0].revision,persona:person});
  assert.ok(setup.saved);
  const errors=[],commands=[];
  const ctx=vm.createContext({document:doc,performance,confirm:()=>true,setTimeout,clearTimeout,requestAnimationFrame:noop,
    setInterval:noop,clearInterval:noop,localStorage:{getItem:k=>k==="sw.lang"?lang:null},
    console:{error:e=>errors.push(String(e))},fetch:async(url,opts)=>{
      if(opts)commands.push(JSON.parse(opts.body).action);
      return fetch(origin+url,{...opts,headers:{...opts?.headers,Origin:origin},signal:AbortSignal.timeout(5000)});
    }});
  const run=s=>vm.runInContext(s,ctx);
  run(code);await run("poll()");
  const jobs=()=>els.calendarBody.children.find(e=>e.className==="cropJobs").children;
  const open=()=>events.keydown({key:"C",target:{closest:()=>null},preventDefault:noop});
  open();
  assert.equal(jobs()[1].disabled,true);
  jobs()[1].onclick();assert.ok(!els.editor.open);
  const stale=jobs()[0];
  run("game.onDuty[0]=true;updateCalendar(game)");
  assert.ok(jobs().every(b=>b.disabled));stale.onclick();assert.ok(!els.editor.open);
  await run("poll()");
  const before=await state();
  jobs()[2].onclick();
  assert.equal(els.prompt.value,zh?"采药再赚钱":"Gather herbs then Trade");
  els.close.onclick();els.editor.onclose();
  assert.deepEqual((await state()).agents,before.agents);
  open();jobs()[0].onclick();
  const draft=zh?"采果再赚钱":"Pick berries then Trade";
  assert.equal(els.prompt.value,draft);
  for(let i=0;i<60 && !els.wishPlan.children.length;i++)await new Promise(res=>setTimeout(res,25));
  assert.ok(els.wishPlan.children.length);
  if(!zh)assert.doesNotMatch(text(els.wishPlan),/[\u4e00-\u9fff]/);
  assert.deepEqual((await state()).agents,before.agents);
  await els.form.onsubmit({preventDefault:noop});
  const after=await state();
  assert.equal(after.agents[0].persona.prompt,draft);
  assert.equal(after.agents[0].mind.aim,"采果");
  assert.equal(after.agents[0].revision,before.agents[0].revision+1);
  assert.deepEqual(after.agents.slice(1),before.agents.slice(1));
  assert.equal(after.cloud.stats.calls,0);
  assert.deepEqual(commands,["PreviewWish","Edit"]);
  assert.deepEqual(errors,[]);
  result.drafts.push({lang,commands,goal:after.agents[0].mind.aim,cancelledUnchanged:true,blockedFishing:true});
}
(async()=>{
  await play("zh");await play("en");
  await draft("zh");await draft("en");
  store("year.png",sheet);
  console.log(JSON.stringify(result));
})().catch(e=>{console.error(e);process.exitCode=1;});
