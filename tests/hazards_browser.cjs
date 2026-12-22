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
    await panel.locator(".socTabs").first().locator("button").nth(7).click();
    await panel.locator(".openWarnings").click();
    const history=process.argv[3]==="history";
    const row=panel.locator(history?'.riskReceipt[data-day="18"][data-k="4"]':'.riskCard[data-due="18"][data-k="4"]');
    await row.waitFor();
    const text=await panel.innerText();
    if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
    assert.doesNotMatch(text,/undefined|NaN|\[object Object\]/);
    assert.match(await row.innerText(),lang==="zh"?/林火/:/Wildfire/);
    assert.match(await row.innerText(),lang==="zh"?/冷藏药材/:/Chilled herbs/);
    for(const size of [2,1,0]){
      await page.evaluate(n=>{keep("font",String(n));appearance()},size);
      assert.ok(await panel.evaluate(el=>[el,...el.querySelectorAll(".riskReceipt,.riskHeading,.riskCard,button")].every(c=>c.scrollWidth<=c.clientWidth+1)));
    }
    if(!history){
      const buy=row.locator(".riskProtect");
      page.once("dialog",d=>d.dismiss());
      await buy.click();
      assert.ok(await buy.isEnabled());
      if(lang==="en"){
        page.once("dialog",d=>d.accept());await buy.click();
        await panel.locator(".riskCard.sheltered").waitFor();
        assert.ok(await buy.isDisabled());
      }
    }
    await row.evaluate(el=>el.scrollIntoView({block:"center"}));
    await page.screenshot({path:"target/rc-weather-"+lang+"-"+process.argv[3]+".png"});
    await row.locator(".riskStores").click();
    await panel.locator('[data-depot="2"]').waitFor();
    assert.deepEqual(errors,[]);
    console.log("PASS",lang,process.argv[3],"local response, three font sizes");
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
