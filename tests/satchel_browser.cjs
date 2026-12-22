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
    await panel.locator(".socTabs").first().locator("button").nth(6).click();
    await panel.locator(".openSatchel").click();
    const tile=panel.locator('[data-supply="0"]');
    await tile.waitFor();
    const art=await page.evaluate(()=>{
      const icons=supplyBook.map((x,i)=>supplyArt(i).toDataURL());
      return [supplyBook.length,new Set(icons).size];
    });
    assert.deepEqual(art,[30,30]);
    if(process.argv[3]==="pack"){
      const tabs=panel.locator(".socTabs").last().locator("button");
      assert.equal(await tabs.count(),5);
      for(let i=4;i>=0;i--){
        await tabs.nth(i).click();
        await panel.locator('[data-supply="'+i*6+'"]').waitFor();
        assert.equal(await panel.locator(".supplyCard").count(),6);
        if(lang==="en")assert.doesNotMatch(await panel.innerText(),/\p{Script=Han}/u);
        assert.doesNotMatch(await panel.innerText(),/undefined|NaN|\[object Object\]/);
        for(const size of [2,1,0]){
          await page.evaluate(n=>{keep("font",String(n));appearance()},size);
          assert.ok(await panel.evaluate(el=>[el,...el.querySelectorAll(".supplyCard,button")].every(c=>c.scrollWidth<=c.clientWidth+1)));
        }
      }
      const make=tile.locator(".craftSupply"),wear=tile.locator(".armSupply");
      page.once("dialog",d=>d.dismiss());
      await make.click();
      assert.ok(await make.isEnabled());
      const act=async (target,n)=>{
        page.once("dialog",d=>d.accept());
        await target.click();
        await page.waitForFunction(i=>game.voyage.living.villages.society.era.quest.satchel?.revision===i,n);
      };
      await act(make,1);
      assert.ok(await make.isDisabled());
      await act(wear,2);
      await act(wear,3);
      await tile.evaluate(el=>el.scrollIntoView({block:"center"}));
    }else{
      const receipt=panel.locator(".supplyLog");
      await receipt.waitFor();
      assert.match(await receipt.innerText(),/增伤 \+10|Damage \+10/);
      await receipt.evaluate(el=>el.scrollIntoView({block:"center"}));
    }
    await page.screenshot({path:"target/satchel-"+lang+"-"+process.argv[3]+".png"});
    assert.deepEqual(errors,[]);
    console.log("PASS",lang,process.argv[3],art);
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
