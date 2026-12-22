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
    const b=page.locator(".outpost");
    await b.waitFor();
    const click=async loc=>{await loc.click();await page.waitForFunction(()=>!outerBusy)};
    const modes=b.locator(".managePost");
    if(stage==="start"){
      const found=b.locator(".foundPost");
      assert.ok(await found.isEnabled(),await b.innerText());
      page.once("dialog",d=>d.dismiss());
      await click(found);
      assert.ok(await found.isEnabled());
      page.once("dialog",d=>d.accept());
      await click(found);
      await modes.first().waitFor();
      await click(modes.nth(3));
    }else if(stage==="hold"){
      assert.ok(await modes.nth(3).isDisabled());
      await click(modes.nth(2));
    }
    for(const n of [2,1,0]){
      await page.evaluate(n=>{keep("font",String(n));appearance()},n);
      assert.ok(await b.evaluate(el=>[el,...el.querySelectorAll("button,.socPanel")].every(c=>c.scrollWidth<=c.clientWidth+1)));
    }
    const text=await b.innerText();
    if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
    assert.doesNotMatch(text,/undefined|NaN|\[object Object\]/);
    if(stage==="sent"){
      await b.evaluate(el=>el.scrollIntoView({block:"center"}));
      await page.screenshot({path:"target/outpost-"+lang+".png"});
    }
    assert.deepEqual(errors,[]);
    console.log("PASS",lang,stage);
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
