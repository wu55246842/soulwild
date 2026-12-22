const {chromium}=require(process.env.SW_PLAYWRIGHT||process.cwd()+"/target/guide-browser/node_modules/playwright-core");
const assert=require("node:assert/strict");
async function run(){
  const [lang,phase]=process.argv.slice(2);
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  const page=await browser.newPage({viewport:{width:960,height:640}}),errors=[];
  page.on("pageerror",e=>{console.error(e.message);errors.push(e.message)});
  page.setDefaultTimeout(12000);
  try{
    await page.addInitScript(l=>{localStorage.setItem("sw.lang",l);localStorage.setItem("sw.font","2")},lang);
    await page.goto("http://127.0.0.1:4388/");
    await page.waitForFunction(()=>game?.villageInfo?.lifeboat);
    await page.evaluate(()=>{closeDeck();return showDeck(11)});
    await page.locator(".rescueDesk").click();
    await page.locator(".crewTitle").waitFor();
    const rev=()=>page.evaluate(()=>game.villageInfo.lifeboat.revision);
    const inspect=async()=>{
      const wrap=page.locator(".crewDesk");
      const text=await wrap.innerText();
      if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
      assert.doesNotMatch(text,/undefined|NaN|\[object Object\]/);
      assert.deepEqual(await wrap.evaluate(el=>[el,...el.querySelectorAll("*")].filter(e=>e.clientWidth&&e.scrollWidth>e.clientWidth+1).map(e=>e.className)),[]);
      assert.ok(await wrap.evaluate(el=>el.querySelector(".crewButtons").getBoundingClientRect().bottom<=el.closest("dialog").getBoundingClientRect().bottom));
    };
    await inspect();
    await page.screenshot({path:"target/crew-"+lang+"-"+phase+".png"});
    const press=async a=>{
      const r=await rev();
      await page.locator(".crew"+a).click();
      await page.waitForFunction(r=>game.villageInfo.lifeboat.revision===r+1&&!responseBusy,r);
    };
    if(phase==="start"){
      await press(1);
      await press(18);
      await press(19);
      await press(8);
      page.once("dialog",d=>d.dismiss());
      await page.locator(".crew20").click();
      assert.equal(await rev(),4);
    }else if(phase==="finish"){
      for(const a of [6,16,2])await press(a);
      assert.equal(await page.evaluate(()=>game.villageInfo.lifeboat.sites[0].best),3);
      await press(20);
      for(const a of [1,8,6,16,2])await press(a);
      assert.ok(await page.locator(".crew19").isDisabled());
      assert.ok(await page.locator(".crewNext").isDisabled());
    }else{
      for(let i=8;i>=0;i--){
        assert.ok((await page.locator(".crewTitle").innerText()).includes((i+1)+"/9"));
        await inspect();
        if(i)await page.locator(".crewPrev").click();
      }
    }
    await page.locator(".crewBack").click();
    assert.deepEqual(errors,[]);
    console.log("PASS",lang,phase,await rev());
  }catch(e){await page.screenshot({path:"target/crew-error.png"});throw e}
  finally{await browser.close()}
}
run().catch(e=>{console.error(e);process.exitCode=1});
