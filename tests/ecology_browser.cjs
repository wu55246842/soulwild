const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function main(){
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  try{
    for(const [lang,width,height,k] of [["zh",1280,800,0],["en",960,640,1]]){
      const page=await browser.newPage({viewport:{width,height}});
      const errors=[];
      page.setDefaultTimeout(9000);
      page.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
      await page.addInitScript(l=>localStorage.setItem("sw.lang",l),lang);
      await page.goto("http://127.0.0.1:4388/");
      await page.waitForFunction(()=>game?.voyage?.living?.habitats);
      await page.evaluate(()=>{closeDeck();document.activeElement?.blur()});
      await page.keyboard.press("c");
      const book=page.locator(".ecoPanel");
      await book.waitFor();
      assert.equal(await book.locator("progress").count(),25);
      const text=await book.innerText();
      if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
      assert.doesNotMatch(text,/undefined|NaN|\[object Object\]/);
      assert.ok(await page.locator("#almanac").evaluate(el=>el.scrollWidth<=el.clientWidth+1));
      const b=book.locator(".ecoProtect").nth(k);
      const initial=await page.evaluate(()=>game.voyage.ledger.gold);
      page.once("dialog",d=>d.dismiss());
      await b.click();
      assert.equal(await page.evaluate(()=>game.voyage.ledger.gold),initial);
      page.once("dialog",d=>d.accept());
      await b.click();
      await page.waitForFunction(n=>game.voyage.ledger.gold===n-3,initial);
      assert.ok(await b.isDisabled());
      await book.evaluate(el=>el.scrollIntoView({block:"start"}));
      await page.screenshot({path:"target/rc-eco-"+lang+".png"});
      assert.deepEqual(errors,[]);
      await page.close();
      console.log("PASS habitats and protection",lang,width,height);
    }
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1;});
