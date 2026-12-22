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
    const img=()=>page.screenshot({path:"target/stations-"+lang+"-"+phase+".png"});
    if(phase==="inherit"){
      await page.evaluate(()=>{closeDeck();return openCouncil(game.voyage,7)});
      await page.locator(".openStations").click();
    }else{
      await page.evaluate(()=>{closeDeck();return showDeck(0)});
      await page.locator(".planAfter").waitFor();
      assert.ok(await page.locator(".readAfter").isVisible());
      if(phase==="summary"){
        await page.locator(".afterChapter").scrollIntoViewIfNeeded();
        assert.match(await page.locator(".planAfter").innerText(),/留给下一季/);
        await img();
        return;
      }
      await page.locator(".planAfter").click();
    }
    const card=page.locator('.stationPort[data-port="'+choice+'"]');
    await card.waitFor();
    const panel=page.locator(".islandCouncil");
    const text=await panel.innerText();
    if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
    assert.doesNotMatch(text,/undefined|NaN|\[object Object\]/);
    assert.deepEqual(await panel.evaluate(el=>[...el.querySelectorAll(".stationChoice,.stationPort,.stationPort button")].filter(e=>e.scrollWidth>e.clientWidth+1).map(e=>e.className)),[]);
    await card.evaluate(el=>el.scrollIntoView({block:"start"}));
    await img();
    if(phase==="observe")assert.equal(await panel.locator(".startStation:enabled").count(),0);
    else if(phase==="inherit")assert.match(await card.innerText(),/Inherited/);
    else{
      const button=card.locator(phase==="choose"?".keepStation":'.startStation[data-kind="1"]');
      assert.ok(await button.isEnabled());
      page.once("dialog",d=>d.dismiss());
      await button.click();
      assert.ok(await button.isEnabled());
      page.once("dialog",d=>d.accept());
      await button.click();
      await page.waitForFunction(([k,n])=>{const b=game.voyage.living.network;return n==="choose"?b?.heir===k:b?.sites[k]?.kind===1},[choice,phase]);
    }
    assert.deepEqual(errors,[]);
    console.log("PASS",lang,phase,choice);
  }catch(e){
    console.error(errors);
    throw e;
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
