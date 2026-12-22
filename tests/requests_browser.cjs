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
      await page.locator(".socTabs").first().locator("button").nth(8).click();
      const book=page.locator(".workAccept");
      await book.waitFor();

      const panel=page.locator(".islandCouncil");
      assert.ok(await panel.evaluate(el=>el.scrollWidth<=el.clientWidth+1));
      const text=await panel.innerText();
      if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
      assert.doesNotMatch(text,/undefined|NaN|\[object Object\]/);
      const b=book;
      const accept=async button=>{page.once("dialog",d=>d.accept());await button.click()};
      const initial=await page.evaluate(()=>game.voyage.ledger);
      page.once("dialog",d=>d.dismiss());
      await b.click();
      assert.ok(await b.isVisible());
      await accept(b);
      await page.locator(".workClaim").waitFor();
      assert.ok(await page.locator(".workClaim").isDisabled());
      assert.deepEqual(await page.evaluate(()=>game.voyage.ledger),initial);
      await page.screenshot({path:"target/rc-requests-"+lang+".png"});
      await accept(page.locator(".workSupply"));
      await page.waitForFunction(n=>game.voyage.ledger.gold===n+5,initial.gold);
      assert.equal(await page.evaluate(()=>game.voyage.ledger.food),1);
      await page.locator(".workSupply").waitFor({state:"detached"});
      assert.deepEqual(errors,[]);
      await page.close();
      console.log("PASS request board",lang,width,height);
    }
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1;});
