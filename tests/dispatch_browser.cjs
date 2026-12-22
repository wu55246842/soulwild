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
    const stories=await page.evaluate(()=>harborLetters());
    assert.equal(new Set(stories.map(x=>x[0])).size,16);
    for(const l of stories){
      assert.equal(l.length,4);
      for(const phrase of l)assert.equal(/\p{Script=Han}/u.test(phrase),lang==="zh");
    }
    const panel=page.locator(".islandCouncil");
    await panel.locator(".socTabs").first().locator("button").nth(8).click();
    await panel.locator(".readDispatch").click();
    const card=panel.locator(stage==="answer"?".harborLetter":".harborReceipt");
    await card.waitFor();
    for(const size of [2,1,0]){
      await page.evaluate(n=>{keep("font",String(n));appearance()},size);
      assert.ok(await panel.evaluate(el=>[el,...el.querySelectorAll(".harborLetter,.harborReceipt,button")].every(c=>c.scrollWidth<=c.clientWidth+1)));
    }
    const text=await panel.innerText();
    if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
    assert.doesNotMatch(text,/undefined|NaN|\[object Object\]/);
    await card.evaluate(el=>el.scrollIntoView({block:"center"}));
    await page.screenshot({path:"target/rc-letter-"+stage+"-"+lang+".png"});
    if(stage==="answer"){
      const answer=panel.locator(lang==="zh"?".mailGold":".mailGoods");
      assert.match(await answer.innerText(),/当前可用|目前无需求|Useful now|No current need/);
      const initial=await page.evaluate(()=>game.voyage.ledger);
      page.once("dialog",d=>d.dismiss());
      await answer.click();
      assert.deepEqual(await page.evaluate(()=>game.voyage.ledger),initial);
      page.once("dialog",d=>d.accept());
      await answer.click();
      await answer.waitFor({state:"detached"});
      await page.waitForFunction(()=>game.voyage.living.villages.society.mail.pending.reply!=null);
      assert.match(await card.innerText(),/等待回信|Awaiting reply/);
    }else assert.match(text,/\+\d/);
    await panel.locator(".backToWork").click();
    await panel.locator(".readDispatch").waitFor();
    assert.deepEqual(errors,[]);
    console.log("PASS",lang,width,height,stage);
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
