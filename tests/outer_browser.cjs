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
    if(process.argv[3]==="supply"){
      const before=await page.evaluate(()=>game.voyage);
      assert.equal(before.ledger.ore,0);
      page.once("dialog",d=>d.dismiss());
      await click(".outerBuy");
      assert.deepEqual(await page.evaluate(()=>game.voyage),before);
      page.once("dialog",d=>d.accept());
      await click(".outerBuy");
      await page.waitForFunction(()=>game.voyage.ledger.ore===1);
      const after=await page.evaluate(()=>game.voyage);
      const h=before.ports.findIndex((p,i)=>p.stock[3]===after.ports[i].stock[3]+1);
      assert.ok(h>=0);
      const price=before.ledger.gold-after.ledger.gold;
      assert.equal(price,Math.min(...before.ports.filter(p=>p.stock[3]).map(p=>p.quote[3]+(p.route?0:3))));
      assert.equal(after.ports[h].cash-before.ports[h].cash,price);
      assert.equal(after.supplies,before.supplies+1);
      assert.equal(await page.locator(".outerBuy").count(),0);
      assert.deepEqual(errors,[]);
      console.log("PASS",lang,"resupply",h,price);
      return;
    }
    assert.equal(await page.locator(".outerForge canvas").count(),3);
    await click(".outerLocate");
    await page.waitForFunction(()=>!journal.open&&!follow);
    const rect=await page.locator("#map").boundingBox();
    await page.waitForFunction(()=>scale===25);
    await page.screenshot({path:"target/outer-world-"+lang+".png"});
    await page.mouse.click(rect.x+rect.width/2,rect.y+rect.height/2);
    await page.locator(".outerMap").waitFor();
    for(let k=0;k<7;k++){
      await click('[data-island="'+k+'"]');
      if(k===6)assert.doesNotMatch(await page.locator(".outerBook").innerText(),/下一航线|next passage/);
      await click(".outerSail");
      await click(".outerResume");
      await page.waitForFunction(()=>game.voyage.frontier.trip.phase==="ashore");
      if(await page.evaluate(()=>game.speed!==0))await click(".outerPause");
      await page.waitForFunction(()=>!game.speed);
      const plan=await page.evaluate(k=>game.outer.islands[k].sequence,k);
      for(const cell of (plan||[0,2,1]).map(n=>[28,34,13][n])){
        await click('[data-cell="'+cell+'"]');
        await page.locator(".outerLight").waitFor();
        await check();
        if(cell===28||k>=3&&cell===34){
          await page.locator("#journal").evaluate(e=>e.scrollTop=0);
          await page.screenshot({path:"target/outer-"+lang+"-"+k+".png"});
        }
        if(lang==="en"&&k===0&&cell===13){
          const stock=await page.evaluate(()=>game.voyage.ledger.ore);
          assert.ok(stock>0);
          await click(".outerDig");
          assert.equal(await page.evaluate(()=>game.voyage.ledger.ore),stock-1);
          assert.ok(await page.evaluate(()=>game.voyage.frontier.trip.hold>=3));
        }else if((k===4&&cell===34)||(k===5&&cell===28)){
          if(await page.locator(".outerDig").isDisabled()){
            const before=await page.evaluate(()=>game.voyage);
            page.once("dialog",d=>d.dismiss());
            await click(".outerBuy");
            assert.equal(await page.evaluate(()=>game.voyage.ledger.gold),before.ledger.gold);
            page.once("dialog",d=>d.accept());
            await click(".outerBuy");
            const after=await page.evaluate(()=>game.voyage);
            const supply=k===4?"ore":"herb",good=k===4?3:2;
            const port=before.ports.findIndex((p,i)=>p.stock[good]===after.ports[i].stock[good]+1);
            assert.ok(port>=0);
            assert.equal(after.ledger[supply],1);
            assert.equal(after.supplies,before.supplies+1);
            assert.equal(before.ledger.gold-after.ledger.gold,after.ports[port].cash-before.ports[port].cash);
            console.log("PASS paid resupply",lang,supply,before.ledger.gold-after.ledger.gold);
          }
          await click(".outerDig");
        }
        else await click(".outerLight");
      }
      if(k>=3)assert.ok(await page.evaluate(k=>game.outer.islands[k].contract,k));
      await click(".outerReturn");
      await click(".outerResume");
      await page.waitForFunction(()=>!game.voyage.frontier.trip);
      if(await page.evaluate(()=>game.speed!==0))await click(".outerPause");
      await page.waitForFunction(()=>!game.speed);
      const slot=k%3;
      if(k>=3){
        assert.equal(await page.evaluate(k=>game.voyage.frontier.projects[k-3],k),1);
        await click('.outerSalvage[data-traveler="'+slot+'"]');
      }
      await click('.outerMake[data-traveler="'+slot+'"]');
      await page.waitForFunction(k=>game.voyage.frontier.gear[k%3]===k,k);
      await check();
    }
    assert.match(await page.locator(".outerBook").innerText(),/地标已全部记录|All sites charted/);
    await page.locator("#journal").evaluate(e=>e.scrollTop=e.scrollHeight);
    await page.screenshot({path:"target/outer-fit-"+lang+".png"});
    assert.deepEqual(errors,[]);
    console.log("PASS Edge",lang,"map click, 21 landmarks, seven voyages, four relief deliveries and seven gear sets");
  }catch(e){
    await page.screenshot({path:"target/outer-error.png"});
    console.error((await page.locator("#paper").innerText()).slice(0,400));
    throw e;
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1;});
