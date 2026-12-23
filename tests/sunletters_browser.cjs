const {chromium}=require(process.env.SW_PLAYWRIGHT||process.cwd()+"/target/guide-browser/node_modules/playwright-core");
const assert=require("node:assert/strict");
async function run(){
  const [lang,choices]=process.argv.slice(2);
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  try{
    const page=await browser.newPage({viewport:lang==="zh"?{width:1280,height:900}:{width:960,height:640}}),errors=[];
    page.on("pageerror",e=>{console.error(e.message);errors.push(e.message)});
    page.setDefaultTimeout(10000);
    await page.addInitScript(l=>{
      localStorage.setItem("sw.lang",l);
      if(l==="en"){localStorage.setItem("sw.font","2");localStorage.setItem("sw.motion","off")}
    },lang);
    await page.goto("http://127.0.0.1:4388/");
    await page.waitForFunction(()=>game?.villageInfo?.sunletters);
    await page.evaluate(()=>{closeDeck();return showDeck(11)});
    await page.locator(".sunLink").click();
    if(lang==="en"){
      const art=page.locator(".sunArt");
      const frame=await art.evaluate(el=>el.toDataURL());
      await page.waitForTimeout(320);
      assert.equal(await art.evaluate(el=>el.toDataURL())===frame,true,"reduced motion must remain still");
    }
    const inspect=async()=>{
      const album=page.locator(".sunAlbum");
      const text=await album.innerText();
      if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
      assert.doesNotMatch(text,/undefined|NaN|\[object Object\]/);
      assert.deepEqual(await album.evaluate(el=>[el,...el.querySelectorAll("*")].filter(e=>e.clientWidth&&e.scrollWidth>e.clientWidth+2).map(e=>e.className)),[]);
      assert.equal(await album.locator(".sunVote").count(),3);
      assert.deepEqual(errors,[]);
    };
    const revision=()=>page.evaluate(()=>game.villageInfo.sunletters.revision);
    for(const choice of choices){
      const rev=await revision();
      await page.locator(".sunSend").first().waitFor();
      await inspect();
      await page.screenshot({path:"target/sun-"+lang+"-"+rev+".png"});
      const before=await page.evaluate(()=>({
        tick:game.tick,preview:game.villageInfo.sunletters.next,
        ports:game.voyage.ports.map(p=>p.trust),bonds:game.voyage.people.map(p=>p.trust)
      }));
      const votes=before.preview.voices.map(q=>q.vote);
      const result=+choice===2?+(votes.reduce((a,b)=>a+b)>=2):+choice;
      const btn=page.locator(".sunSend").nth(+choice);
      await btn.focus();
      await page.keyboard.press("Enter");
      await page.waitForFunction(r=>game.villageInfo.sunletters.revision===r+1&&!sunBusy,rev);
      await page.locator(".sunReceipt").waitFor();
      const data=await page.evaluate(()=>game.voyage.living.sunletters.entries.at(-1));
      assert.deepEqual(data.votes,votes);
      assert.equal(data.result,result);
      assert.equal(data.choice,+choice);
      const benefit=before.preview.options[result];
      const after=await page.evaluate(()=>({
        tick:game.tick,seal:game.villageInfo.sunletters.stamp,
        ports:game.voyage.ports.map(p=>p.trust),bonds:game.voyage.people.map(p=>p.trust)
      }));
      assert.equal(before.tick,after.tick);
      before.ports[benefit.port]+=benefit.gain;
      if(rev===4)before.ports=before.ports.map((x,i)=>x>=100?x:
        Math.min(100,x+(after.seal===2?1:[1,0][after.seal]===i?5:0)));
      assert.deepEqual(after.ports,before.ports);
      benefit.bonds.forEach(([target,diff],i)=>before.bonds[i][target]+=diff);
      assert.deepEqual(after.bonds,before.bonds);
      await inspect();
      if(rev===4){
        await page.locator(".sunFinal").waitFor();
        await page.screenshot({path:"target/sun-"+lang+"-end.png"});
      }else{
        await page.locator(".sunNext").click();
        if(choices.length===1){
          assert.equal(await page.locator(".sunSend").count(),0);
          await page.locator(".sunNav button").nth(1).click();
          await page.locator(".sunReceipt").waitFor();
        }
      }
    }
    assert.deepEqual(errors,[]);
  }finally{await browser.close()}
}
run().catch(e=>{console.error(e);process.exitCode=1});
