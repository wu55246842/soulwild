const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
const lang=process.argv[2];
async function main(){
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  const page=await browser.newPage({viewport:lang==="zh"?{width:1280,height:800}:{width:960,height:640}});
  const errors=[];
  page.setDefaultTimeout(8000);
  page.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
  const click=async sel=>{await page.locator(sel).first().click();await page.waitForFunction(()=>!outerBusy);};
  try{
    await page.addInitScript(l=>localStorage.setItem("sw.lang",l),lang);
    await page.goto("http://127.0.0.1:4388/");
    await page.waitForFunction(()=>game?.outer);
    await page.evaluate(()=>{closeDeck();document.activeElement?.blur()});
    await page.keyboard.press("o");
    await page.locator(".outerMap").waitFor();
    const check=async()=>{
      assert.ok(await page.locator("#journal").evaluate(e=>e.scrollWidth<=e.clientWidth+1));
      const text=await page.locator(".outerBook").innerText();
      assert.doesNotMatch(text,/undefined|NaN|\[object Object\]/);
      if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
    };
    await check();
    assert.equal(await page.locator(".outerForge canvas").count(),3);
    await click(".outerLocate");
    await page.waitForFunction(()=>!journal.open&&!follow);
    const rect=await page.locator("#map").boundingBox();
    await page.waitForFunction(()=>scale===25);
    await page.screenshot({path:"target/outer-world-"+lang+".png"});
    await page.mouse.click(rect.x+rect.width/2,rect.y+rect.height/2);
    await page.locator(".outerMap").waitFor();
    for(let k=0;k<3;k++){
      await click('[data-island="'+k+'"]');
      if(k===2)assert.doesNotMatch(await page.locator(".outerBook").innerText(),/下一航线|next passage/);
      await click(".outerSail");
      await click(".outerResume");
      await page.waitForFunction(()=>game.voyage.frontier.trip.phase==="ashore");
      if(await page.evaluate(()=>game.speed!==0))await click(".outerPause");
      await page.waitForFunction(()=>!game.speed);
      for(const cell of [28,13,34]){
        await click('[data-cell="'+cell+'"]');
        await page.locator(".outerLight").waitFor();
        await check();
        if(cell===28){
          await page.locator("#journal").evaluate(e=>e.scrollTop=0);
          await page.screenshot({path:"target/outer-"+lang+"-"+k+".png"});
        }
        if(lang==="en"&&k===0&&cell===13){
          const stock=await page.evaluate(()=>game.voyage.ledger.ore);
          assert.ok(stock>0);
          await click(".outerDig");
          assert.equal(await page.evaluate(()=>game.voyage.ledger.ore),stock-1);
          assert.ok(await page.evaluate(()=>game.voyage.frontier.trip.hold>=3));
        }else await click(".outerLight");
      }
      await click(".outerReturn");
      await click(".outerResume");
      await page.waitForFunction(()=>!game.voyage.frontier.trip);
      if(await page.evaluate(()=>game.speed!==0))await click(".outerPause");
      await page.waitForFunction(()=>!game.speed);
      await click('.outerMake[data-traveler="'+k+'"]');
      await page.waitForFunction(k=>game.voyage.frontier.gear[k]===k,k);
      await check();
    }
    assert.match(await page.locator(".outerBook").innerText(),/地标已全部记录|All sites charted/);
    await page.locator("#journal").evaluate(e=>e.scrollTop=e.scrollHeight);
    await page.screenshot({path:"target/outer-fit-"+lang+".png"});
    assert.deepEqual(errors,[]);
    console.log("PASS Edge",lang,"map click, all 9 landmarks, three full voyages and forged gear");
  }catch(e){
    await page.screenshot({path:"target/outer-error.png"});
    console.error((await page.locator("#paper").innerText()).slice(0,400));
    throw e;
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1;});
