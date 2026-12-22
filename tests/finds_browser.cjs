const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function run(){
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  try{
    const [lang,phase]=process.argv.slice(2),errors=[];
    const page=await browser.newPage({viewport:{width:960,height:640}});
    page.setDefaultTimeout(7200);
    page.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
    await page.addInitScript(l=>localStorage.setItem("sw.lang",l),lang);
    await page.goto("http://127.0.0.1:4388/");
    await page.waitForFunction(()=>game?.voyage);
    await page.evaluate(()=>{closeDeck();return openOuter(0)});
    const locker=page.locator(".findLocker");
    await locker.waitFor();
    assert.equal(await locker.locator("[data-find]").count(),3);
    const check=async()=>{
      const text=await page.locator(".outerBook").innerText();
      if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
      assert.doesNotMatch(text,/undefined|NaN|null|\[object Object\]/);
      assert.deepEqual(await page.evaluate(()=>[...document.querySelectorAll(".outerInfo,.findLocker,.findCard,.findCard button,.findRecover")].filter(e=>e.scrollWidth>e.clientWidth+1).map(e=>e.className)),[]);
    };
    if(phase==="load"){
      await page.locator(".outerWalk[data-point='1']").click();
      await page.locator(".outerLight").click();
    }
    const btn=page.locator(phase==="load"?".findRecover":lang==="zh"?".findUse":".findGift");
    await btn.waitFor();
    await btn.scrollIntoViewIfNeeded();
    await check();
    await page.screenshot({path:"target/finds-"+phase+"-"+lang+".png"});
    const rev=await page.evaluate(()=>game.voyage.frontier.revision);
    page.once("dialog",d=>d.dismiss());
    await btn.click();
    assert.equal(await page.evaluate(()=>game.voyage.frontier.revision),rev);
    page.once("dialog",d=>d.accept());
    await btn.click();
    await page.waitForFunction(n=>game.voyage.frontier.revision===n+1,rev);
    await btn.waitFor({state:"detached"});
    await check();
    assert.deepEqual(errors,[]);
    console.log("PASS",lang,phase,"cancel, confirm and refresh");
  }finally{await browser.close()}
}
run().catch(e=>{console.error(e);process.exitCode=1});
