const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function main(){
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--mute-audio","--disable-gpu","--renderer-process-limit=1"]});
  try{
    const lang=process.argv[2],width=lang==="zh"?1280:960,height=lang==="zh"?800:640;
    {
      const page=await browser.newPage({viewport:{width,height}});
      const errors=[];
      page.setDefaultTimeout(9000);
      page.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
      await page.addInitScript(l=>localStorage.setItem("sw.lang",l),lang);
      await page.goto("http://127.0.0.1:4388/");
      await page.waitForFunction(()=>game?.voyage?.living?.habitats);
      await page.evaluate(()=>closeDeck());
      const open=async()=>{
        await page.locator("#sound").click();
        await page.locator(".muteAll").waitFor();
        await page.waitForFunction(()=>!!ac && !!mix);
      };
      await open();
      const away=page.locator(".pauseAway");
      assert.equal(await page.locator(".displayMode").count(),0);
      assert.equal(await away.getAttribute("aria-pressed"),"false");
      await away.click();
      assert.equal(await away.getAttribute("aria-pressed"),"true");
      const mute=page.locator(".muteAll");
      const values={music:39,master:63,effects:41,sea:25};
      for(const [bus,n] of Object.entries(values)){
        await page.locator('input[data-bus="'+bus+'"]').evaluate((el,num)=>{
          el.value=String(num);
          el.dispatchEvent(new Event("input"));
          el.dispatchEvent(new Event("change"));
        },n);
      }
      await page.waitForFunction(v=>Object.entries(v).every(([k,n])=>Math.abs(mix[k].gain.value-n/100)<.001),values);
      await page.evaluate(()=>tone(420,2));
      await mute.click();
      await page.waitForFunction(()=>mix.master.gain.value<.0001);
      assert.equal(await page.evaluate(()=>localStorage.getItem("sw.quiet")),"1");
      await page.reload();
      await page.waitForFunction(()=>game?.voyage?.living);
      await page.evaluate(()=>closeDeck());
      await open();
      assert.equal(await away.getAttribute("aria-pressed"),"true");
      await away.click();
      assert.equal(await away.getAttribute("aria-pressed"),"false");
      assert.equal(await mute.getAttribute("aria-pressed"),"true");
      assert.equal(await page.evaluate(()=>mix.master.gain.value),0);
      await mute.click();
      await page.waitForFunction(v=>Object.entries(v).every(([k,n])=>Math.abs(mix[k].gain.value-n/100)<.001),values);
      const cues=await page.evaluate(()=>{
        const calls=[],state=structuredClone(game),s=state.voyage.living.villages.society;
        const original=tone;
        tone=(hz)=>calls.push(hz);
        try{
          lastIslandSound=null;
          islandCues(state);
          const actions=[()=>s.births++,()=>s.delivered++,()=>s.era.quest.academy.saves++,
            ()=>s.era.quest.party={round:1},()=>s.era.quest.bosses[0]++,()=>state.voyage.living.villages.districts[0].wards++];
          const receipts=[];
          for(const change of actions){
            change();islandCues(state);
            const count=calls.length;
            islandCues(state);
            receipts.push([count,calls.length]);
          }
          return receipts;
        }finally{tone=original;}
      });
      assert.deepEqual(cues,[[3,3],[5,5],[8,8],[10,10],[14,14],[17,17]]);
      assert.deepEqual(errors,[]);
      await page.close();
      console.log("PASS Web Audio gain, mute and restore, event deduplication",lang,width,height);
    }
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1;});
