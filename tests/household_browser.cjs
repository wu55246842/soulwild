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
      await page.locator(".socTabs").first().locator("button").nth(2).click();
      await page.locator(".latestBirth").click();
      const book=page.locator(".familyStudy");
      await book.waitFor();
      assert.equal(await book.locator(".enrollChild").count(),4);
      const panel=page.locator(".islandCouncil");
      assert.ok(await panel.evaluate(el=>el.scrollWidth<=el.clientWidth+1));
      const text=await panel.innerText();
      if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
      assert.doesNotMatch(text,/undefined|NaN|\[object Object\]/);
      const accept=async button=>{page.once("dialog",d=>d.accept());await button.click()};
      const initial=await page.evaluate(()=>game.voyage.ledger.gold);
      const child=await page.evaluate(()=>islandView.index);
      const action=book.locator("button:enabled").first();
      page.once("dialog",d=>d.dismiss());
      await action.click();
      assert.equal(await page.evaluate(()=>game.voyage.ledger.gold),initial);
      await accept(action);
      await page.waitForFunction(n=>game.voyage.ledger.gold===n-2,initial);
      assert.equal(await book.locator(".enrollChild").count(),0);
      await panel.locator(".socRelative").first().click();
      const plan=panel.locator(".familyWill");
      await plan.waitFor();
      const parent=await page.evaluate(()=>islandView.index);
      const buttons=plan.locator(".nameHeir");
      assert.equal(await buttons.count(),3);
      await accept(buttons.nth(1));
      await page.waitForFunction(([p,c])=>game.voyage.living.villages.society.citizens[p].book.nominated===c,[parent,child]);
      assert.ok(await buttons.nth(1).isDisabled());
      await accept(buttons.nth(2));
      await page.waitForFunction(p=>game.voyage.living.villages.society.citizens[p].book.nominated==null,parent);
      await accept(buttons.first());
      await page.waitForFunction(p=>game.voyage.living.villages.society.citizens[p].book.nominated!=null,parent);
      assert.equal(await page.evaluate(()=>game.voyage.ledger.gold),initial-2);
      await plan.screenshot({path:"target/rc-will-"+lang+".png"});
      assert.deepEqual(errors,[]);
      await page.close();
      console.log("PASS education, parent, will and reset",lang,width,height);
    }
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1;});
