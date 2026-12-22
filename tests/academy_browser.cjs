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
      await page.locator(".socTabs").first().locator("button").nth(6).click();
      const book=page.locator(".raidKit");
      await book.waitFor();
      assert.equal(await book.locator(".raidTrain").count(),4);
      const panel=page.locator(".islandCouncil");
      assert.ok(await panel.evaluate(el=>el.scrollWidth<=el.clientWidth+1));
      const text=await panel.innerText();
      if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
      assert.doesNotMatch(text,/undefined|NaN|\[object Object\]/);
      const b=book.locator(".raidTrain").nth(2);
      const accept=async button=>{page.once("dialog",d=>d.accept());await button.click()};
      const initial=await page.evaluate(()=>game.voyage.ledger);
      page.once("dialog",d=>d.dismiss());
      await b.click();
      assert.deepEqual(await page.evaluate(()=>game.voyage.ledger),initial);
      await accept(b);
      await page.waitForFunction(n=>game.voyage.ledger.gold===n-3,initial.gold);
      assert.ok(await b.isDisabled());
      const upgrade=book.locator(".raidTemper");
      await accept(upgrade);
      await page.waitForFunction(n=>game.voyage.ledger.ore===n-1,initial.ore);
      assert.ok(await upgrade.isDisabled());
      await accept(page.locator(".raidPlan"));
      await page.waitForFunction(()=>game.voyage.living.villages.society.era.quest.academy.rest);
      await book.screenshot({path:"target/rc-raid-"+lang+".png"});
      assert.deepEqual(errors,[]);
      await page.close();
      console.log("PASS training, smithing and production focus",lang,width,height);
    }
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1;});
