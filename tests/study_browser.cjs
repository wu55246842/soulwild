const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||process.cwd()+"/target/guide-browser/node_modules/playwright-core");
async function exercise(lang,origin){
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  const errors=[];
  try{
    const page=await browser.newPage({viewport:{width:960,height:640}});
    page.setDefaultTimeout(10000);
    page.on("pageerror",e=>errors.push(e.message));
    await page.addInitScript(lang=>{
      localStorage.setItem("sw.font","2");
      localStorage.setItem("sw.lang",lang);
    },lang);
    await page.goto(origin);
    await page.waitForFunction(()=>game?.voyage?.event===8);
    const loc=s=>page.locator(s),click=s=>loc(s).click();
    const check=async(n,kept)=>{
      const text=await loc(".studySummary").innerText();
      assert.ok(text.includes(n+"/2"),text);
      assert.match(text,kept?/守约|Promise kept/:/失约|Promise broken/);
      assert.equal(await loc(".studyLane.delayed").count(),2-n);
      assert.ok(await loc(".studyBody").evaluate(e=>e.scrollWidth<=e.clientWidth+1));
    };
    for(const t of [0,3,2]){
      await page.evaluate(t=>showDeck(t),t);
      await click(".studyOpen");
      await check(1,false);
      for(let i=0;i<4;i++){
        await loc(".studyPlan").nth(i).click();
        const times=await page.evaluate(i=>game.stormReview[i],i);
        const labels=await loc(".studyLane b").allTextContents();
        assert.ok(times.every((time,k)=>labels[k].includes("#"+time)));
      }
      await check(2,true);
      const slider=loc(".studyBody input");
      await slider.focus();
      for(let i=0;i<25;i++)await slider.press("ArrowRight");
      await check(2,true);
      assert.match(await loc(".studyLane b").last().innerText(),/压线抵达|At cutoff/);
      if(t===3){
        const chart=loc(".studyBody");
        assert.ok(await chart.locator("b").evaluateAll(list=>list.length===3&&list.every(e=>parseFloat(getComputedStyle(e).fontSize)>=20)));
        await page.evaluate(()=>document.querySelector(".studyOpen").scrollIntoView({block:"start"}));
        assert.ok(await loc(".studyPlan").first().evaluate(e=>{
          const r=e.getBoundingClientRect();
          return document.elementFromPoint(r.x+6,r.y+6)===e;
        }));
        await page.screenshot({path:"target/study-"+lang+".png"});
        await loc(".studyChart").evaluate(e=>e.scrollIntoView({block:"center"}));
        await page.screenshot({path:"target/study-chart-"+lang+".png"});
      }
      await slider.press("ArrowRight");
      await check(1,false);
      await slider.press("End");
      await check(0,false);
      await click(".studyReset");
      await check(1,false);
      await click(".studyOpen");
      assert.ok(await loc(".studyBody").isHidden());
    }
    assert.deepEqual(errors,[]);
    console.log("PASS storm",lang,"3 panels, 4 plans, cutoff, +1, end, reset");
  }finally{await browser.close()}
}
exercise(...process.argv.slice(2)).catch(e=>{console.error(e);process.exitCode=1});
