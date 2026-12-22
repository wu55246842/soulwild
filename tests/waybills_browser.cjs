const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function main(){
  const [lang,phase,id]=process.argv.slice(2),item=Number(id);
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  try{
    const page=await browser.newPage({viewport:{width:960,height:640}});
    const errors=[];
    page.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
    page.setDefaultTimeout(8500);
    await page.addInitScript(l=>localStorage.setItem("sw.lang",l),lang);
    await page.goto("http://127.0.0.1:4388/");
    await page.waitForFunction(()=>game?.voyage);
    await page.evaluate(()=>{closeDeck();return openCouncil(game.voyage,0)});
    await page.locator(".openBills").click();
    const panel=page.locator(".billPanel");
    const entry=page.locator('[data-bill="'+item+'"]');
    const check=async()=>{
      const text=await panel.innerText();
      if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
      assert.doesNotMatch(text,/undefined|NaN|null|\[object Object\]/);
      for(const size of [2,1,0]){
        assert.deepEqual(await panel.evaluate((el,n)=>{
          keep("font",String(n));appearance();
          return [el,...el.querySelectorAll("button,small,.billCard,strong")].filter(x=>x.scrollWidth>x.clientWidth+1).map(x=>x.className);
        },size),[]);
      }
    };
    const qty=()=>page.evaluate(n=>stockRows(game.voyage,-1).find(r=>r.id==="bill"+n).qty,item);
    await check();
    const supply=entry.locator(".billSupply"),fund=entry.locator(".billFund"),cancel=entry.locator(".billCancel");
    const pay=lang==="en"?fund:supply;
    const accept=async(btn,after)=>{
      page.once("dialog",d=>d.accept());
      await btn.click();
      await after.waitFor();
    };
    if(phase==="book"){
      await pay.scrollIntoViewIfNeeded();
      await page.screenshot({path:"target/bills-"+lang+".png"});
      assert.equal(await qty(),0);
      page.once("dialog",d=>d.dismiss());
      await pay.click();
      assert.equal(await qty(),0);
      await accept(pay,cancel);
      assert.equal(await qty(),1);
      await accept(cancel,pay);
      assert.equal(await qty(),0);
      await accept(pay,cancel);
      assert.equal(await qty(),1);
    }else{
      await panel.locator(".billReceipt").first().waitFor();
      assert.equal(await qty(),0);
      assert.equal(await cancel.count(),0);
      await panel.locator(".billReceipt").first().scrollIntoViewIfNeeded();
      await page.screenshot({path:"target/bill-receipt-"+lang+".png"});
    }
    await check();
    await panel.locator(".billBack").click();
    await page.locator(".openBills").waitFor();
    assert.deepEqual(errors,[]);
    console.log("PASS",lang,phase,item);
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
