const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function main(){
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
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
      await page.evaluate(()=>{closeDeck();showDeck(10)});
      await page.locator(".socTabs").first().locator("button").nth(7).click();
      const book=page.locator(".worldModes");
      await book.waitFor();
      assert.equal(await book.locator(".worldMode").count(),3);
      const panel=page.locator(".islandCouncil");
      assert.ok(await panel.evaluate(el=>el.scrollWidth<=el.clientWidth+1));
      const text=await panel.innerText();
      if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
      assert.doesNotMatch(text,/undefined|NaN|\[object Object\]/);
      const accept=async b=>{page.once("dialog",d=>d.accept());await b.click()};
      const mode=async n=>{
        await accept(book.locator(".worldMode").nth(n));
        await page.waitForFunction(m=>game.voyage.living.villages.mode===m,n);
      };
      const grow=panel.locator(".worldExpand");
      assert.equal(await panel.locator(".wardLine").count(),5);
      await mode(0);
      assert.ok(await grow.isDisabled());
      await panel.locator(".socTabs").first().locator("button").nth(6).click();
      assert.equal(await panel.locator(".eraStance:enabled").count(),0);
      await panel.locator(".worldShortcut").click();
      await mode(1);
      assert.ok(await grow.isDisabled());
      await panel.locator(".socTabs").first().locator("button").nth(6).click();
      assert.equal(await panel.locator(".eraStance:enabled").count(),2);
      assert.equal(await panel.locator(".raidTrain:enabled").count(),0);
      await panel.locator(".worldShortcut").click();
      await mode(2);
      page.once("dialog",d=>d.dismiss());
      await grow.click();
      assert.ok(!await page.evaluate(()=>game.voyage.living.villages.expansion));
      await accept(grow);
      await page.waitForFunction(()=>game.voyage.living.villages.expansion);
      await page.screenshot({path:"target/rc-world-"+lang+".png"});
      await mode(0);
      assert.deepEqual(errors,[]);
      await page.close();
      console.log("PASS authority, guidance, expansion and observing",lang,width,height);
    }
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1;});
