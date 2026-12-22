const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function main(){
  const lang=process.argv[2],stage=process.argv[3];
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  try{
    const page=await browser.newPage({viewport:lang==="zh"?{width:1280,height:800}:{width:960,height:640}});
    const errors=[];
    page.setDefaultTimeout(6500);
    page.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
    await page.addInitScript(l=>localStorage.setItem("sw.lang",l),lang);
    await page.goto("http://127.0.0.1:4388/");
    await page.waitForFunction(()=>game?.outer);
    await page.evaluate(()=>{closeDeck();return openOuter(0)});
    const b=page.locator(".localNews");
    await b.waitFor();
    if(stage==="answer"){
      const initial=await page.evaluate(()=>game.voyage.frontier);
      const buttons=b.locator(".petitionAnswer:enabled");
      assert.ok(await buttons.count());
      const option=lang==="zh"?buttons.first():buttons.last();
      page.once("dialog",d=>d.dismiss());
      await option.click();
      assert.deepEqual(await page.evaluate(()=>game.voyage.frontier),initial);
      await page.evaluate(()=>showDeck(11));
      const guide=page.locator(".guideRow").filter({hasText:await page.evaluate(()=>petitionName(game.voyage.frontier.posts[0].petitions.current))}).first();
      await guide.locator(".guideAction").click();
      await b.waitFor();
      page.once("dialog",d=>d.accept());
      await option.click();
      await page.waitForFunction(()=>!outerBusy&&game.voyage.frontier.posts[0].petitions.current.choice!=null);
    }
    for(const n of [2,1,0]){
      await page.evaluate(n=>{keep("font",String(n));appearance()},n);
      assert.ok(await b.evaluate(el=>[el,...el.querySelectorAll("button,.socPanel")].every(c=>c.scrollWidth<=c.clientWidth+1)));
    }
    const text=await b.innerText();
    if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
    assert.doesNotMatch(text,/undefined|NaN|\[object Object\]/);
    assert.match(text,/实得|Actual/);
    await b.evaluate(el=>el.scrollIntoView({block:"center"}));
    await page.screenshot({path:"target/petition-"+lang+"-"+stage+".png"});
    assert.deepEqual(errors,[]);
    console.log("PASS",lang,stage);
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
