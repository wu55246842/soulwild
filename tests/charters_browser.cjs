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
      await page.locator(".socTabs").first().locator("button").nth(5).click();
      const book=page.locator(".realmSeats");
      await book.waitFor();
      assert.equal(await book.locator(".socPanel").count(),3);
      const panel=page.locator(".islandCouncil");
      assert.ok(await panel.evaluate(el=>el.scrollWidth<=el.clientWidth+1));
      const text=await panel.innerText();
      if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
      assert.doesNotMatch(text,/undefined|NaN|\[object Object\]/);
      const accept=async button=>{page.once("dialog",d=>d.accept());await button.click()};
      const initial=await page.evaluate(()=>game.voyage.ledger);
      const compact=panel.locator(".statePact").first();
      assert.ok(await compact.isEnabled());
      page.once("dialog",d=>d.dismiss());
      await compact.click();
      assert.deepEqual(await page.evaluate(()=>game.voyage.ledger),initial);
      await accept(compact);
      await page.waitForFunction(n=>game.voyage.ledger.gold===n-6,initial.gold);
      assert.ok(await compact.isDisabled());
      await accept(panel.locator(".stateMuster").first());
      await page.waitForFunction(n=>game.voyage.ledger.food===n-3,initial.food);
      assert.equal(await panel.locator(".stateMuster:enabled").count(),0);
      assert.equal(await panel.locator(".stateDispatch").count(),2);
      await accept(panel.locator(".eraPeace").nth(1));
      await page.waitForFunction(n=>game.voyage.ledger.gold===n-10,initial.gold);
      assert.equal(await panel.locator(".stateDispatch").count(),3);
      const after=await panel.innerText();
      if(lang==="en")assert.doesNotMatch(after,/\p{Script=Han}/u);
      assert.doesNotMatch(after,/undefined|NaN|\[object Object\]/);
      await panel.locator(".stateDispatch").first().click();
      await panel.locator(".eraDiplomat").first().waitFor({state:"detached"});
      assert.deepEqual(errors,[]);
      await page.close();
      console.log("PASS treaty, mobilization, peace and dispatches",lang,width,height);
    }
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1;});
