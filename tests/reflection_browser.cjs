const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function main(){
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  try{
    for(const [lang,width,height] of [["zh",1280,800],["en",960,640]]){
      const page=await browser.newPage({viewport:{width,height}});
      const errors=[];
      page.setDefaultTimeout(9000);
      page.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
      await page.addInitScript(l=>localStorage.setItem("sw.lang",l),lang);
      await page.goto("http://127.0.0.1:4388/");
      await page.waitForFunction(()=>game?.voyage?.living?.journals);
      await page.evaluate(()=>{closeDeck();showDeck(8)});
      const book=page.locator(".routeBook");
      await book.waitFor();
      assert.equal(await book.locator(".routeRecord").count(),3);
      const check=async e=>{
        const text=await e.innerText();
        if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
        assert.doesNotMatch(text,/undefined|NaN|\[object Object\]/);
        assert.ok(await page.locator("#journal").evaluate(el=>el.scrollWidth<=el.clientWidth+1));
      };
      await check(book);
      await book.evaluate(e=>e.scrollIntoView({block:"center"}));
      await page.screenshot({path:"target/rc-journal-"+lang+".png"});
      await page.locator(".councilTab").click();
      await page.locator(".socTabs").first().locator("button").nth(1).click();
      await page.getByText(lang==="zh"?"核验吻合":"Confirmed",{exact:false}).first().waitFor();
      await check(page.locator("#paper"));
      assert.deepEqual(errors,[]);
      await page.close();
      console.log("PASS trade journals and island peer checks",lang,width,height);
    }
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1;});
