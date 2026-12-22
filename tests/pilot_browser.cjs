const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
const assert=require("node:assert/strict");
async function run(){
  const [lang,phase]=process.argv.slice(2);
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  const page=await browser.newPage({viewport:{width:960,height:640}}),errors=[];
  page.on("pageerror",e=>{console.error(e.message);errors.push(e.message)});
  page.setDefaultTimeout(11000);
  try{
    await page.addInitScript(l=>{localStorage.setItem("sw.lang",l);localStorage.setItem("sw.font","2")},lang);
    await page.goto("http://127.0.0.1:4388/");
    await page.waitForFunction(()=>game?.villageInfo?.pilotage);
    await page.evaluate(()=>{closeDeck();return showDeck(11)});
    await page.locator(".pilotLink").click();
    const title=page.locator(".pilotTitle");
    await title.waitFor();
    const wrap=page.locator(".pilotBook");
    const inspect=async()=>{
      assert.ok(await wrap.evaluate(el=>{
        const p=el.querySelector(".pilotPlay").getBoundingClientRect();
        const j=el.closest("dialog").getBoundingClientRect();
        return p.bottom<=j.bottom && p.top>=document.getElementById("tabs").getBoundingClientRect().bottom;
      }),"play area and controls visible");
      const text=await wrap.innerText();
      if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
      assert.doesNotMatch(text,/undefined|NaN|\[object Object\]/);
      assert.deepEqual(await wrap.evaluate(el=>[el,...el.querySelectorAll("*")].filter(e=>e.clientWidth&&e.scrollWidth>e.clientWidth+1).map(e=>e.className)),[]);
    };
    const image=()=>page.screenshot({path:"target/pilot-"+lang+"-"+phase+".png"});
    await inspect();
    const rev=()=>page.evaluate(()=>game.villageInfo.pilotage.revision);
    const press=async(action)=>{
      const r=await rev();
      if(typeof action==="string")await page.keyboard.press(action);
      else await page.locator(".helm"+action).click();
      await page.waitForFunction(r=>game.villageInfo.pilotage.revision===r+1&&!pilotBusy,r);
    };
    if(phase==="locked"){
      assert.equal(await page.locator(".helm:enabled").count(),0);
      await image();
    }
    if(phase==="sail"){
      assert.ok(await page.locator(".helm0").isDisabled());
      await image();
      await press("w");
      await press("z");
      const area=page.locator(".pilotArea canvas");
      const rect=await area.boundingBox();
      await area.click({position:{x:rect.width*1.5/7,y:rect.height/12}});
      await page.waitForFunction(()=>game.villageInfo.pilotage.revision===3&&!pilotBusy);
      page.once("dialog",d=>d.dismiss());
      await page.locator(".helm6").click();
      assert.equal(await rev(),3);
      for(const a of "122222")await press(["ArrowUp","ArrowRight","ArrowDown","ArrowLeft"][a]);
      assert.ok(await page.evaluate(()=>game.villageInfo.pilotage.charts[0].boat.rescued));
    }
    if(phase==="finish"){
      assert.equal(await page.evaluate(()=>game.villageInfo.pilotage.charts[0].boat.turn),7);
      for(const a of "00011001122222")await press(Number(a));
      assert.equal(await page.evaluate(()=>game.voyage.living.pilotage.medals[0]),3);
      await inspect();await image();
      assert.equal(await page.locator(".helm:enabled").count(),1);
      await press(6);
      for(const a of "112222200011001122222")await press(Number(a));
      assert.equal(await page.locator(".pilotNext").count(),0);
      assert.ok(await page.locator(".pilotNav").last().isDisabled());
      await inspect();
    }
    if(phase==="all"){
      await page.locator(".pilotList button").first().click();
      await page.locator(".pilotNext").click();
      assert.ok((await title.innerText()).includes("2/18"));
      for(let i=0;i<18;i++){
        await page.locator(".pilotList button").nth(i).click();
        await inspect();
        assert.ok((await title.innerText()).includes((i+1)+"/18"));
      }
      await page.locator(".pilotPlay").scrollIntoViewIfNeeded();
      await image();
    }
    await page.locator(".pilotBack").click();
    await page.waitForFunction(()=>tab===0);
    assert.deepEqual(errors,[]);
    console.log("PASS",lang,phase,await rev());
  }catch(e){await page.screenshot({path:"target/pilot-error.png"});throw e}
  finally{await browser.close()}
}
run().catch(e=>{console.error(e);process.exitCode=1});
