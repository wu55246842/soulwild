const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function main(){
 const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
 try{
  for(const [lang,width,height,k] of [["en",960,640,0],["zh",1280,800,1]]){
   const page=await browser.newPage({viewport:{width,height}});
   const errors=[];
   page.setDefaultTimeout(12000);
   page.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
   await page.addInitScript(l=>localStorage.setItem("sw.lang",l),lang);
   await page.goto("http://127.0.0.1:4388/");
   await page.waitForFunction(()=>game?.villageInfo?.guild?.length===24);
   await page.evaluate(port=>{closeDeck();openCouncil(game.voyage,0,port)},k);
   const panel=page.locator(".islandCouncil");
   await panel.locator(".openShops").click();
   const current=()=>page.evaluate(port=>game.voyage.living.villages.society.guild?.find(b=>b.k===port),k);
   async function confirm(button,ok){
     page.once("dialog",d=>ok?d.accept():d.dismiss());
     await button.click();
   }
   const ready=revision=>page.waitForFunction(([k,revision])=>game.voyage.living.villages.society.guild?.some(b=>b.k===k&&b.revision===revision),[k,revision]);
   if(process.argv.includes("--build")){
     const art=await page.evaluate(()=>{
       const sheet=document.createElement("canvas");sheet.width=48*6*3;sheet.height=36*4*3;
       const ctx=sheet.getContext("2d");ctx.imageSmoothingEnabled=false;
       ctx.fillStyle="#0e3236";ctx.fillRect(0,0,sheet.width,sheet.height);
       const all=tradeNames.map((_,i)=>shopPicture(i,5));
       all.forEach((tile,i)=>ctx.drawImage(tile,(i%6)*144,Math.floor(i/6)*108,144,108));
       const stages=[0,5,6].map(t=>shopPicture(0,t).toDataURL());
       return [new Set(all.map(tile=>tile.toDataURL())).size,new Set(stages).size,sheet.toDataURL()];
     });
     assert.deepEqual(art.slice(0,2),[24,3]);
     require("node:fs").writeFileSync("target/rc-shops.png",Buffer.from(art[2].split(",")[1],"base64"));
     for(const g of [1,2,0,3]){
       await panel.locator(".tradeGroup").nth(g).click();
       const cards=panel.locator(".shopPlans .craftCard");
       await cards.first().waitFor();
       assert.equal(await cards.count(),6);
       assert.equal(await cards.first().getAttribute("data-craft"),String(6*g));
       const text=await panel.innerText();
       if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
       assert.doesNotMatch(text,/undefined|NaN|\[object Object\]/);
       for(const size of [2,1,0]){
         await page.evaluate(n=>{keep("font",String(n));appearance()},size);
         assert.ok(await panel.evaluate(el=>[el,...el.querySelectorAll(".craftCard,.shopTitle")].every(c=>c.scrollWidth<=c.clientWidth+1)));
       }
     }
     const build=panel.locator('[data-craft="20"] .buildShop');
     await build.evaluate(el=>el.scrollIntoView({block:"center"}));
     await page.screenshot({path:"target/rc-shop-"+lang+".png"});
     await confirm(build,false);
     assert.equal(await current(),undefined);
     await confirm(build,true);
     await ready(1);
     assert.equal((await current()).status,0);
     assert.equal(await panel.locator(".buildShop:enabled").count(),0);
   }else{
     const card=panel.locator(".builtShops .craftCard");
     await card.waitFor();
     assert.ok((await current()).shifts>=1);
     const pay=await card.locator(".paySplit").innerText();
     assert.doesNotMatch(pay,/undefined|NaN/);
     assert.match(pay,lang==="en"?/Last payer/:/上班次付款方/);
     const toggle=card.locator(".toggleShop");
     await confirm(toggle,true);
     await ready(2);
     assert.equal((await current()).status,6);
     await confirm(toggle,true);
     await ready(3);
     assert.equal((await current()).status,7);
     await card.evaluate(el=>el.scrollIntoView({block:"center"}));
     await page.screenshot({path:"target/rc-pay-"+lang+".png"});
     await card.locator(".tradeWorker").click();
     await panel.locator(".jobShop").first().click();
     await panel.locator(".builtShops").waitFor();
   }
   assert.deepEqual(errors,[]);
   console.log("PASS",lang,await current());
   await page.close();
  }
 }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
