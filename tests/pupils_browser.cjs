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
    await page.waitForFunction(()=>game?.voyage?.living?.villages?.society?.schoolhouse);
    await page.evaluate(()=>{closeDeck();return openCouncil(game.voyage,2)});
    await page.locator(".openSchool").click();
    const cards=page.locator(".pupilCard");
    await cards.first().waitFor();
    const panel=page.locator(".islandCouncil");
    const text=await panel.innerText();
    if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
    assert.doesNotMatch(text,/undefined|NaN|null|\[object Object\]/);
    assert.ok(await panel.evaluate(el=>[el,...el.querySelectorAll(".pupilCard,button")].every(e=>e.scrollWidth<=e.clientWidth+1)));
    await cards.first().evaluate(el=>el.scrollIntoView({block:"start"}));
    await page.screenshot({path:"target/pupils-"+lang+"-"+phase+".png"});
    const buttons=page.locator(".fundPupil");
    if(phase==="review"){
      const row=page.locator(".pupilRecord").first();
      assert.match(await row.innerText(),/毕业|领薪|Graduated|matching shift/);
      const n=await page.evaluate(()=>{
        const a=game.voyage.living.villages.society.citizens.find(p=>p.book.study).book.study;
        return pupilInfo(a.offer.topic).track[a.choice];
      });
      await row.locator(".pupilShop").click();
      await page.locator('[data-craft="'+n+'"]').first().waitFor();
      assert.equal(await page.evaluate(()=>islandView.tradeGroup),Math.floor(n/6));
      await page.evaluate(()=>openCouncil(game.voyage,21));
      await row.locator(".pupilBio").click();
      assert.match(await page.locator(".familyStudy").innerText(),/毕业经验|Graduation XP/);
    }else{
      assert.equal(await buttons.count(),2);
      const button=buttons.nth(Number(pick));
      if(phase==="observe")assert.ok(await button.isDisabled());
      else{
        const before=await page.evaluate(()=>JSON.stringify(game.voyage));
        page.once("dialog",d=>d.dismiss());
        await button.click();
        assert.equal(await buttons.count(),2);
        assert.equal(before,await page.evaluate(()=>JSON.stringify(game.voyage)));
        page.once("dialog",d=>d.accept());
        await button.click();
        await buttons.first().waitFor({state:"detached"});
        await page.locator(".pupilRecord").first().waitFor();
      }
    }
    assert.deepEqual(errors,[]);
    console.log("PASS",lang,phase,pick);
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
