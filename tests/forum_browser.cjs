const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function main(){
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  try{
    const [lang,stage]=process.argv.slice(2),width=lang==="zh"?1280:960,height=lang==="zh"?800:640;
    const page=await browser.newPage({viewport:{width,height}});
    const errors=[];
    page.setDefaultTimeout(9000);
    page.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
    await page.addInitScript(l=>localStorage.setItem("sw.lang",l),lang);
    await page.goto("http://127.0.0.1:4388/");
    await page.waitForFunction(()=>game?.voyage?.living?.villages?.society);
    await page.evaluate(()=>{closeDeck();showDeck(10)});
    const stories=await page.evaluate(()=>forumStories());
    assert.equal(new Set(stories.map(x=>x[0])).size,24);
    for(const l of stories){
      assert.equal(l.length,4);
      for(const phrase of l)assert.equal(/\p{Script=Han}/u.test(phrase),lang==="zh");
    }
    const panel=page.locator(".islandCouncil");
    await panel.locator(".socTabs").first().locator("button").nth(8).click();
    await panel.locator(".openForum").click();
    const card=panel.locator(stage==="open"?".openMotion":".oldMotion").first();
    await card.waitFor();
    if(lang==="en")assert.doesNotMatch(await panel.innerText(),/\p{Script=Han}/u);
    assert.doesNotMatch(await panel.innerText(),/undefined|NaN|\[object Object\]/);
    for(const size of [2,1,0]){
      await page.evaluate(n=>{keep("font",String(n));appearance()},size);
      assert.ok(await panel.evaluate(el=>[el,...el.querySelectorAll(".oldMotion,.openMotion,.motionChoice,.shiftResult,button")].every(c=>c.scrollWidth<=c.clientWidth+1)));
    }
    await card.evaluate(el=>el.scrollIntoView({block:"center"}));
    await page.screenshot({path:"target/forum-"+lang+"-"+stage+".png"});
    if(stage==="open"){
      const fund=card.locator(".fundMotion").nth(lang==="zh"?0:1);
      page.once("dialog",d=>d.dismiss());
      await fund.click();
      assert.ok(await fund.isEnabled());
      page.once("dialog",d=>d.accept());
      await fund.click();
      await card.locator(".shiftResult").first().waitFor();
    }else assert.equal(await card.locator(".settled").count(),3);
    assert.deepEqual(errors,[]);
    console.log("PASS",lang,stage,"three sizes, 24 topics");
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
