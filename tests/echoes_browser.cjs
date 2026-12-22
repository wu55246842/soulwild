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
    await page.evaluate(()=>{closeDeck();return openCouncil(game.voyage,7)});
    await page.locator(".openEchoes").click();
    const cls=phase==="receipt"?".echoReceipt":".echoCard";
    const card=page.locator(cls);
    await card.waitFor();

    const text=await card.innerText();
    if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
    assert.doesNotMatch(text,/undefined|NaN|null|\[object Object\]/);
    assert.ok(await card.evaluate(el=>[el,...el.querySelectorAll("button,.signalRow")].every(e=>e.scrollWidth<=e.clientWidth+1)));
    await card.evaluate(el=>el.scrollIntoView({block:"start"}));
    assert.ok(await card.evaluate(el=>el.getBoundingClientRect().top>=document.querySelector("#tabs").getBoundingClientRect().bottom));
    const save=name=>page.screenshot({path:"target/echoes-"+lang+"-"+name+".png"});
    await save(phase);
    assert.match(text,/#1 /);
    if(phase!=="receipt"){
      const b=card.locator(choice?".inviteEcho":".sendEcho");
      assert.match(text,/截止清晨|Due at dawn/);
      const live=await page.evaluate(()=>eventRows(game.voyage).filter(r=>r.group===13&&r.when));
      assert.equal(live.length,1);
      assert.ok(text.includes(live[0].title));
      if(phase==="observe"){
        assert.equal(await card.locator("button:enabled").count(),0);
      }else{
        assert.ok(await b.isEnabled(),text);
        const before=await page.evaluate(()=>JSON.stringify(game.voyage));
        page.once("dialog",d=>d.dismiss());
        await b.click();
        assert.equal(before,await page.evaluate(()=>JSON.stringify(game.voyage)));
        page.once("dialog",d=>d.accept());
        await b.click();
        await page.waitForFunction(c=>game.voyage.living.echoes.entries[0].status===2-c,choice);
      }
    }else assert.match(text,choice?/Fulfilled|已赴约/:/Shipped|已调货/);
    assert.deepEqual(errors,[]);
    console.log("PASS",lang,phase,choice);
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
