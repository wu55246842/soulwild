// Capture only the isolated game viewport. No screen, microphone, profile or desktop capture.
const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||process.cwd()+"/target/guide-browser/node_modules/playwright-core");
const crypto=require("node:crypto");
const sha=x=>crypto.createHash("sha256").update(JSON.stringify(x)).digest("hex");
async function run(origin,folder){
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  const traces=[],errors=[];
  try{
    const p=await browser.newPage({viewport:{width:1280,height:800}});
    p.setDefaultTimeout(15000);
    p.on("pageerror",e=>errors.push(e.message));
    await p.addInitScript(()=>localStorage.setItem("sw.lang","zh"));
    await p.goto(origin);
    await p.waitForFunction(()=>!!game && !game.voyage);
    const act=async data=>assert.equal(await p.evaluate(args=>command(args),data),true);
    const sample=()=>p.evaluate(()=>({
      world:[game.seed,game.sites,game.agents],slot:game.slot,tick:game.tick,
      calls:game.cloud.stats.calls,active:game.cloud.active,speed:game.speed,
      activity:game.activities[0],position:game.agents[0].pos
    }));
    for(const [slot,trait,kind] of [[1,"谨慎","fish"],[2,"勇敢","wolf"]]){
      await act({action:"Begin",slot,seed:741,auto:false,difficulty:1,expeditions:true});
      await p.waitForFunction(k=>game.slot===k&&game.tick===0,slot);
      const base=await sample();
      assert.equal(base.speed,0);
      assert.deepEqual(base.activity,[]);
      const ref=sha(base.world),first=base.world[2][0];
      if(traces.length)assert.equal(traces[0].startHash,ref);
      const args=await p.evaluate(trait=>({
        generation:game.generation,revision:game.agents[0].revision,index:0,
        persona:{name:game.agents[0].persona.name,soul:trait,prompt:"赚钱"}
      }),trait);
      const preview=await p.evaluate(async args=>{
        const r=await fetch("/command",{method:"POST",headers:{"Content-Type":"application/json"},
          body:JSON.stringify({...args,action:"PreviewWish"})});
        if(!r.ok)throw Error("preview failed");
        return r.json();
      },args);
      assert.equal(preview.first.kind,kind);
      assert.equal(sha((await sample()).world),ref);
      await act({...args,action:"Edit"});
      assert.deepEqual((await sample()).world[2].slice(1),base.world[2].slice(1));
      await p.evaluate(()=>{
        closeDeck();selected=0;setFollow(true);show();
        if(!trailOn)$("trail").click();
        if($("receipts").hidden)$("recent").click();
        $("mind").scrollIntoView({block:"center"});
      });
      const frames=[];
      const grab=async()=>{
        const data=await p.evaluate(()=>({tick:game.tick,pos:game.agents[0].pos,count:game.activities[0].length,speed:game.speed}));
        await p.screenshot({path:folder+"/"+kind+"-"+String(frames.length).padStart(4,"0")+".png"});
        frames.push(data);
        return data.count;
      };
      await grab();
      await act({action:"Auto",instance:await p.evaluate(()=>game.voyage.id),value:true});
      const start=Date.now();
      while(Date.now()-start<30000){
        const taken=Date.now();
        if(await grab())break;
        await p.waitForTimeout(Math.max(0,140-(Date.now()-taken)));
      }
      await act({action:"Speed",value:0});
      const end=await sample(),receipt=end.activity.at(-1);
      assert.equal(end.speed,0);
      assert.equal(receipt.kind,kind);
      assert.equal(end.world[1][receipt.site].id,preview.first.site);
      assert.equal(receipt.pos,end.world[1][receipt.site].pos);
      assert.equal(end.world[2][0].hp-first.hp,receipt.change[7]);
      assert.equal(end.world[2][0].bag.gold-first.bag.gold,receipt.change[0]);
      assert.ok(kind==="fish"?receipt.change[1]===3:receipt.change[7]<0);
      assert.equal(end.calls,0);assert.equal(end.active,false);
      const decision=p.locator("#receipts button").last();
      await decision.waitFor();
      await p.locator("#receipts button").nth(end.activity.length-1).click();
      await p.locator("#receipts").evaluate(e=>e.scrollIntoView({block:"center"}));
      await p.waitForTimeout(450);
      await grab();
      assert.ok(new Set(frames.map(f=>f.pos)).size>=3);
      assert.ok(frames.every(f=>f.speed<=1));
      traces.push({kind,trait,wish:args.persona.prompt,startHash:ref,first:preview.first,receipt,
        calls:end.calls,frames,elapsedMs:Date.now()-start});
    }
    assert.deepEqual(errors,[]);
    console.log(JSON.stringify(traces));
  }finally{await browser.close()}
}
run(...process.argv.slice(2)).catch(e=>{console.error(e);process.exitCode=1});
