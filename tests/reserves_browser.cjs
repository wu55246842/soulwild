const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function main(){
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  try{
    const lang=process.argv[2],width=lang==="zh"?1280:960,height=lang==="zh"?800:640;
    const page=await browser.newPage({viewport:{width,height}});
    const errors=[];
    page.setDefaultTimeout(9000);
    page.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
    await page.addInitScript(l=>localStorage.setItem("sw.lang",l),lang);
    await page.goto("http://127.0.0.1:4388/");
    await page.waitForFunction(()=>game?.voyage?.living?.villages?.society);
    await page.evaluate(()=>{closeDeck();showDeck(10)});
    const panel=page.locator(".islandCouncil");
    await panel.locator(".socTabs").first().locator("button").nth(3).click();
    await panel.locator(".openDepots").click();
    const card=panel.locator('[data-depot="0"]');
    const apply=async b=>{page.once("dialog",d=>d.accept());await b.click()};
    if(process.argv.includes("--build")){
      const images=new Set();
      for(const j of [1,2,3,4,1]){
        await panel.locator(".depotTabs button").nth(j).click();
        assert.equal(await panel.locator(".depotCard").count(),8);
        const text=await panel.innerText();
        assert.doesNotMatch(text,/undefined|NaN|\[object Object\]/);
        if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
        const arts=await panel.locator("canvas.depotArt").evaluateAll(els=>els.map(el=>el.toDataURL()));
        arts.forEach(x=>images.add(x));
        for(const size of [2,1,0]){
          await page.evaluate(n=>{keep("font",String(n));appearance()},size);
          assert.ok(await panel.evaluate(el=>[el,...el.querySelectorAll(".depotCard,.depotGrid,button")].every(c=>c.scrollWidth<=c.clientWidth+1)));
        }
      }
      assert.equal(images.size,32);
      const build=card.locator(".startDepot");
      await build.evaluate(el=>el.scrollIntoView({block:"center"}));
      await page.screenshot({path:"target/rc-stores-"+lang+".png"});
      page.once("dialog",d=>d.dismiss());
      await build.click();
      assert.ok(await build.isEnabled());
      await apply(build);
      await page.waitForFunction(()=>game.voyage.living.villages.society.stores?.length===1);
      assert.ok(await panel.locator('[data-depot="1"] .startDepot').isDisabled());
      console.log("PASS",lang,width,height,"32 icons, 3 sizes, cancel, construction and lock");
    }else{
      for(const j of [1,3,2,0]){
        await apply(card.locator(".depotMode").nth(j));
        await page.waitForFunction(n=>game.voyage.living.villages.society.stores[0].mode===n,j);
        assert.ok(await card.locator(".depotMode").nth(j).isDisabled());
      }
      console.log("PASS",lang,"fill, seal, release and auto");
    }
    assert.deepEqual(errors,[]);
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
