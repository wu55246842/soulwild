const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function main(){
  const [lang,phase]=process.argv.slice(2),errors=[];
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  try{
    const page=await browser.newPage({viewport:{width:960,height:640}});
    page.setDefaultTimeout(12000);
    page.on("pageerror",e=>errors.push(e.message));
    await page.addInitScript(l=>{localStorage.setItem("sw.lang",l);localStorage.setItem("sw.font","2")},lang);
    await page.goto("http://127.0.0.1:4388/");
    await page.waitForFunction(()=>game?.voyage?.living?.villages?.society?.era.quest);
    await page.evaluate(()=>{closeDeck();return openCouncil(game.voyage,0)});
    await page.locator(".openSlip").click();
    const board=page.locator(".drydock");
    await board.waitFor();
    const revision=()=>page.evaluate(()=>game.voyage.living.villages.society.mutual.dock?.revision||0);
    async function choose(button){
      const before=await revision();
      assert.ok(await button.isEnabled());
      page.once("dialog",d=>d.dismiss());
      await button.click();
      assert.equal(await revision(),before);
      page.once("dialog",d=>d.accept());
      await button.click();
      await page.waitForFunction(r=>game.voyage.living.villages.society.mutual.dock?.revision===r+1,before);
    }
    const first=board.locator(".slip").first();
    if(phase==="watch")assert.equal(await board.locator(".startSlip:enabled").count(),0);
    if(phase==="start"){
      await choose(first.locator(".startSlip"));
      await choose(first.locator(".supplySlip"));
    }
    if(phase==="hire"){
      await choose(board.locator(".slip").nth(1).locator(".hireSlip"));
      assert.equal(await board.locator(".hireSlip:enabled").count(),0);
    }
    if(phase==="review"){
      assert.equal(await board.locator(".clearSlip,.lostSlip").count(),3);
    }
    if(phase==="active")assert.match(await first.innerText(),lang==="en"?/Docked/:/检修中/);
    const content=await board.innerText();
    if(lang==="en")assert.doesNotMatch(content,/\p{Script=Han}/u);
    assert.doesNotMatch(content,/undefined|NaN|\[object Object\]/);
    await first.evaluate(el=>el.scrollIntoView({block:"start"}));
    await page.screenshot({path:"target/dock-"+lang+"-"+phase+".png"});
    assert.deepEqual(await board.evaluate(el=>[el,...el.querySelectorAll("*")].filter(e=>e.clientWidth>0&&e.scrollWidth>e.clientWidth+1).map(e=>e.className)),[]);
    await board.locator(".backTrade").click();
    await page.locator(".openSlip").waitFor();
    assert.deepEqual(errors,[]);
    console.log("PASS",lang,phase);
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
