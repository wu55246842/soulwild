// Disposable profile only. Test the UI against an engine with an unavailable pending file.
const assert=require("node:assert/strict"),fs=require("node:fs"),os=require("node:os"),path=require("node:path");
const {spawn}=require("node:child_process"),{once}=require("node:events");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
const origin="http://127.0.0.1:4399";
async function run(lang,exe,browser){
  const folder=fs.mkdtempSync(path.join(os.tmpdir(),"sw-hold-"));
  const env={TEMP:folder,TMP:folder,SOULWILD_TEST_DIR:folder,LOCALAPPDATA:folder,TOKIO_WORKER_THREADS:"1",RUST_MIN_STACK:"33554432"};
  for(const name of ["SYSTEMROOT","WINDIR","PATH"])env[name]=process.env[name];
  const slot=path.join(folder,"check.slot1.json"),block=slot+".pending";
  const child=spawn(exe,["--test-world","--soak","--promise-test"],{env,cwd:folder,windowsHide:true});
  const exit=once(child,"exit");
  const request=async(action,data={},status=200)=>{
    const reply=await fetch(origin+(action?"/command":"/state"),action?{
      method:"POST",headers:{Origin:origin,"Content-Type":"application/json"},body:JSON.stringify({action,...data})
    }:{});
    assert.equal(reply.status,status,action);
    return status===200?reply.json():reply.text();
  };
  let page;
  try{
    let lines="";
    for await(const line of child.stdout.iterator({destroyOnReturn:false})){
      lines+=line;
      if(lines.includes("Soulwild "+origin+"/"))break;
    }
    child.stdout.resume();
    assert.ok(lines.includes("Soulwild "+origin+"/"),"Engine did not start on the dedicated test port");
    await request("Begin",{slot:1,seed:741,difficulty:1,roles:[0,1,2],auto:false,expeditions:true,livelihoods:true,villages:true,society:true});
    page=await browser.newPage({viewport:{width:960,height:640}});
    page.setDefaultTimeout(8000);
    const errors=[];
    page.on("pageerror",e=>errors.push(e.message));
    await page.addInitScript(x=>localStorage.setItem("sw.lang",x),lang);
    await page.goto(origin);
    await page.waitForFunction(()=>game?.slot===1);
    const offline=await request();
    assert.equal(offline.speed,0);
    // This dummy configuration is removed before any simulation step.
    assert.ok((await request("Connect",{key:"sk-or-"+"qa-unused",limit:1})).saved);
    const before=await request(),v=before.voyage;
    assert.ok(before.cloud.active&&!before.speed);
    const order={instance:v.id,person:0,port:0,order:v.supplies,quote:v.ports[0].quote[0],good:0};
    const initial=fs.readFileSync(slot);
    fs.mkdirSync(block);
    assert.equal((await request("Trade",order)).saved,false);
    const panel=page.locator("#saveHold");
    await panel.waitFor();
    const msg=await panel.innerText();
    assert.match(msg,lang==="zh"?/世界已暂停/:/World paused/);
    if(lang==="en")assert.doesNotMatch(msg,/\p{Script=Han}/u);
    await page.keyboard.press("Escape");
    assert.ok(await panel.isVisible());
    const retry=page.locator("#retrySave");
    await retry.click();
    await page.waitForFunction(()=>!document.querySelector("#retrySave").disabled);
    assert.match(await panel.innerText(),lang==="zh"?/仍无法/:/Could not save/);
    await page.screenshot({path:"target/save-hold-"+lang+".png"});
    assert.deepEqual(fs.readFileSync(slot),initial);
    const failed=await request();
    assert.equal(failed.saved,false);
    assert.ok(!failed.cloud.active&&!failed.cloud.stats.calls);
    assert.equal(failed.speed,0);
    assert.deepEqual(failed.voyage.ledger,v.ledger);
    assert.ok(failed.saveHold);
    await request("Trade",order,400);
    await request("Load",{slot:1,backup:0},400);
    await request("Auto",{instance:v.id,value:true},400);
    await request("RetrySave",{generation:failed.generation+1,slot:1},400);
    await request("RetrySave",{generation:failed.generation,slot:2},400);
    fs.rmdirSync(block);
    await retry.click();
    await panel.waitFor({state:"hidden"});
    const after=await request();
    assert.ok(after.saved&&!after.speed&&!after.cloud.active&&!after.cloud.stats.calls);
    assert.deepEqual(after.voyage.ledger,v.ledger);
    assert.equal(after.voyage.supplies,v.supplies);
    await request("RetrySave",{generation:after.generation,slot:1},400);
    assert.ok((await request("Trade",order)).saved);
    await request("Trade",order,400);
    const actual=JSON.parse(fs.readFileSync(slot)).voyage;
    assert.equal(actual.ledger.gold,v.ledger.gold-order.quote);
    assert.equal(actual.supplies,order.order+1);
    // Start real-time autoplay, then block only the next save.
    assert.ok((await request("Auto",{instance:v.id,value:true})).saved);
    fs.mkdirSync(block);
    await panel.waitFor({timeout:16000});
    const suspended=await request();
    assert.ok(!suspended.saved&&!suspended.speed&&suspended.tick>after.tick);
    const tick=suspended.tick;
    await request("Speed",{value:8},400);
    await page.waitForTimeout(950);
    assert.equal((await request()).tick,tick);
    fs.rmdirSync(block);
    await retry.click();
    await panel.waitFor({state:"hidden"});
    const resumed=await request();
    assert.ok(resumed.saved&&!resumed.speed&&resumed.tick===tick);
    assert.equal(JSON.parse(fs.readFileSync(slot)).tick,tick);
    assert.equal(resumed.cloud.stats.calls,0);
    assert.ok(!resumed.cloud.active);
    assert.deepEqual(errors,[]);
    await page.close();
    assert.ok((await request("Quit")).saved);
    assert.equal((await exit)[0],0);
    for(const filename of fs.readdirSync(folder).filter(x=>x.endsWith(".json"))){
      assert.ok(!fs.readFileSync(path.join(folder,filename),"utf8").includes("qa-unused"));
    }
    console.log(JSON.stringify({lang,tick,cloudCalls:resumed.cloud.stats.calls,goldBefore:v.ledger.gold,
      goldAfter:actual.ledger.gold,price:order.quote,rejectedStaleRetries:2,purchases:actual.supplies,
      rejectedOtherActions:3,initialSaveUnchanged:true,failedPurchaseNotReplayed:true,stayedPaused:true}));
  }finally{
    if(page&&!page.isClosed())await page.close();
    if(child.exitCode===null){child.kill();await exit}
    fs.rmSync(folder,{recursive:true,force:true});
  }
}
(async()=>{
  const exe=path.resolve(process.argv[2]||"target/release/soulwild.exe");
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  try{for(const lang of ["zh","en"])await run(lang,exe,browser)}
  finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
