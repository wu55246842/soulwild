const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function main(){
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  try{
    const lang=process.argv[2],full=process.argv[3]==="full";
    const page=await browser.newPage({viewport:lang==="zh"?{width:1280,height:800}:{width:960,height:640}});
    const errors=[];
    page.setDefaultTimeout(5000);
    page.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
    await page.addInitScript(l=>localStorage.setItem("sw.lang",l),lang);
    await page.goto("http://127.0.0.1:4388/");
    await page.waitForFunction(()=>game?.voyage);
    await page.evaluate(()=>{closeDeck();return showDeck(11)});
    await page.locator(".stockLink").click();
    const panel=page.locator(".itemLedger");
    await panel.waitFor();
    const result=await page.evaluate(()=>{
      const v=game.voyage,all=stockRows(v,-1),local=v.ports.map((_,k)=>stockRows(v,k));
      const wrong=all.filter((x,i)=>!Number.isInteger(x.qty)||x.qty<0||!x.title||!x.origin||!x.detail||
        /undefined|NaN|null/.test([x.title,x.origin,x.detail].join(" "))||
        (x.group<=2||x.group===9?local.reduce((n,a)=>n+a[i].qty,0)!==x.qty:!local.every(a=>a[i].qty===x.qty)));
      return {wrong,total:all.length,groups:Array.from({length:11},(_,i)=>all.filter(x=>x.group===i+1).length),
        ids:new Set(all.map(x=>x.id)).size,first:v.ports[2].stock[0],name:all[0].title,outer:!!game.outer};
    });
    assert.deepEqual(result.wrong,[]);
    assert.deepEqual(result.groups,[full?14:4,full?32:0,full?5:0,full?25:0,full?30:0,result.outer?(full?21:14):0,4,3,full?24:0,result.outer?21:0,full?25:0]);
    assert.equal(result.total,result.ids);
    const search=panel.locator("input");
    const cards=panel.locator("[data-entry]");
    const ids=[];
    do{
      for(const size of [2,1,0]){
        const clipped=await panel.evaluate((el,n)=>{
          keep("font",String(n));appearance();
          return [el,...el.querySelectorAll(".inventoryRow,.stockText,button")].filter(c=>c.scrollWidth>c.clientWidth+1).map(c=>c.className+" "+c.innerText.slice(0,18));
        },size);
        assert.deepEqual(clipped,[]);
      }
      ids.push(...await cards.evaluateAll(els=>els.map(e=>e.dataset.entry)));
      if(await panel.locator(".stockNext").isDisabled())break;
      await panel.locator(".stockNext").click();
    }while(ids.length<=result.total);
    assert.equal(new Set(ids).size,result.total);
    await panel.locator("select").selectOption("2");
    assert.equal(Number(await cards.first().getAttribute("data-qty")),result.first);
    await panel.locator(".stockOwned").click();
    assert.ok(await cards.evaluateAll(els=>els.every(e=>Number(e.dataset.qty)>0)));
    await search.fill("<nothing>");
    assert.equal(await cards.count(),0);
    await panel.locator(".stockClear").click();
    await search.fill(result.name);
    await page.evaluate(()=>draw());
    assert.equal(await search.inputValue(),result.name);
    assert.ok(await search.evaluate(el=>document.activeElement===el));
    await search.fill("");
    if(full){
      await panel.locator(".stockGroup").nth(5).click();
      await page.screenshot({path:"target/catalog-"+lang+".png"});
      for(const [id,expected] of [["bill23","bill"],["find20","find"],["kit21","craft"],["dose29","supply"],["trophy24","item"],["store31","depot"],["shard3",17],["semi0",0],["outer3",12],["crate0",12],["plate",7],["gear2",1]]){
        const name=await page.evaluate(id=>stockRows(game.voyage,-1).find(r=>r.id===id).title,id);
        await panel.locator(".stockGroup").first().click();
        await search.fill(name);
        await panel.locator('[data-entry="'+id+'"] .stockOpen').click();
        await panel.waitFor({state:"detached"});
        if(typeof expected==="string"){
          assert.equal(await page.evaluate(key=>document.activeElement.dataset[key],expected),id.match(/\d+/)[0]);
        }else assert.equal(await page.evaluate(()=>tab===10?islandView.section:tab),expected);
        await page.evaluate(()=>showDeck(11));
        await page.locator(".stockLink").click();
        assert.equal(await search.inputValue(),name);
        await search.fill("");
      }
    }
    await panel.locator(".stockBack").click();
    assert.equal(await page.evaluate(()=>tab),11);
    if(full){
      await page.evaluate(()=>openCouncil(game.voyage,6));
      await page.locator(".buyRescueHerbs").click();
      await page.locator("#marketGood2 .rescueReturn").waitFor();
      const ok=await page.evaluate(()=>{
        const best=marketOffers(game.voyage,2,Math.max(1,2-game.voyage.ledger.herb)).find(a=>a.left);
        const row=document.getElementById("marketGood2");
        return best.k===port&&row.querySelector("button").textContent.includes(String(best.price))
          && row.scrollWidth<=row.clientWidth+1;
      });
      assert.ok(ok);
      await page.locator(".rescueReturn").click();
      await page.locator(".buyRescueHerbs").waitFor();
      assert.equal(await page.evaluate(()=>islandView.section),6);
    }
    assert.deepEqual(errors,[]);
    console.log("PASS",lang,full,result.total,result.groups,"items, paging, filters, search and links");
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
