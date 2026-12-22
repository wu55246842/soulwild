const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function main(){
  const [lang,phase,pick]=process.argv.slice(2);
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  try{
    const page=await browser.newPage({viewport:{width:960,height:640}});
    page.setDefaultTimeout(9000);
    const errors=[];
    page.on("pageerror",e=>errors.push(e.message));
    await page.addInitScript(l=>{localStorage.setItem("sw.lang",l);localStorage.setItem("sw.font","2")},lang);
    await page.goto("http://127.0.0.1:4388/");
    await page.waitForFunction(()=>game?.voyage?.living?.villages?.society?.questions);
    await page.evaluate(()=>{closeDeck();return openCouncil(game.voyage,7)});
    await page.locator(".openQuestions").click();
    const cards=page.locator(".questionCard");
    await cards.first().waitFor();
    const panel=page.locator(".islandCouncil");
    const text=await panel.innerText();
    if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
    assert.doesNotMatch(text,/undefined|NaN|null|\[object Object\]/);
    assert.ok(await panel.evaluate(el=>[el,...el.querySelectorAll(".questionCard,button")].every(e=>e.scrollWidth<=e.clientWidth+1)));
    await cards.first().evaluate(el=>el.scrollIntoView({block:"start"}));
    await page.screenshot({path:"target/questions-"+lang+"-"+phase+".png"});
    const buttons=page.locator(".giveCounsel");
    if(phase==="review"){
      assert.equal(await buttons.count(),0);
      assert.match(await cards.first().innerText(),/D7[^]*D8[^]*D9/);
    }else{
      assert.equal(await buttons.count(),2);
      await page.locator(".readVolunteer").click();
      assert.equal(await page.locator(".dutyEntry").count(),6);
      await page.locator(".volunteer .openCircle").click();
      await page.locator(".openQuestions").click();
      const button=buttons.nth(Number(pick));
      if(phase==="observe")assert.ok(await button.isDisabled());
      else{
        page.once("dialog",d=>d.dismiss());
        await button.click();
        assert.equal(await buttons.count(),2);
        page.once("dialog",d=>d.accept());
        await button.click();
        await buttons.first().waitFor({state:"detached"});
        assert.match(await cards.first().innerText(),/D9/);
      }
    }
    assert.deepEqual(errors,[]);
    console.log("PASS",lang,phase,pick);
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
