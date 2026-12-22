const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function main(){
  const [lang,phase,key]=process.argv.slice(2);
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  try{
    const page=await browser.newPage({viewport:{width:960,height:640}});
    const errors=[],choice=Number(key);
    page.setDefaultTimeout(9000);
    page.on("pageerror",e=>errors.push(e.message));
    await page.addInitScript(l=>{localStorage.setItem("sw.lang",l);localStorage.setItem("sw.font","2")},lang);
    await page.goto("http://127.0.0.1:4388/");
    await page.waitForFunction(()=>game?.voyage?.living?.villages?.society?.era.quest);
    await page.evaluate(()=>{closeDeck();return openCouncil(game.voyage,6)});
    const cls=phase==="policy"?".signalPlan":phase==="receipt"?".signalHistory":".bossTell";
    const card=page.locator(cls);
    await card.waitFor();
    if(phase==="receipt")await card.locator("summary").click();
    const text=await card.innerText();
    if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
    assert.doesNotMatch(text,/undefined|NaN|null|\[object Object\]/);
    assert.ok(await card.evaluate(el=>[el,...el.querySelectorAll("button,.signalRow")].every(e=>e.scrollWidth<=e.clientWidth+1)));
    await card.evaluate(el=>el.scrollIntoView({block:"start"}));
    assert.ok(await card.evaluate(el=>el.getBoundingClientRect().top>=document.querySelector("#tabs").getBoundingClientRect().bottom));
    const save=name=>page.screenshot({path:"target/signals-"+lang+"-"+name+".png"});
    await save(phase);
    const buttons=card.locator(".setCounter"),b=buttons.nth(choice);
    if(phase==="receipt"){
      assert.equal(await card.locator(".signalRow").count(),1);
      assert.match(text,/Party harm|全队受伤/);
    }else if(phase==="observe"){
      for(const btn of await buttons.all())assert.ok(await btn.isDisabled());
    }else{
      assert.equal(await buttons.count(),3);
      const before=await page.evaluate(()=>JSON.stringify(game.voyage));
      page.once("dialog",d=>d.dismiss());
      await b.click();
      assert.equal(before,await page.evaluate(()=>JSON.stringify(game.voyage)));
      page.once("dialog",d=>d.accept());
      await b.click();
      await page.waitForFunction(([choice,cls])=>document.querySelectorAll(cls+" .setCounter")[choice]?.dataset.chosen==="true",[choice,cls]);
      if(phase==="respond"){
        await page.locator(".eraLocate").click();
        await page.evaluate(()=>new Promise(ok=>requestAnimationFrame(()=>requestAnimationFrame(()=>ok()))));
        await save("map");
      }
    }
    assert.deepEqual(errors,[]);
    console.log("PASS",lang,phase,choice);
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
