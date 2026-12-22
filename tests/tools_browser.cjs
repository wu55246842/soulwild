const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function main(){
 const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
 try{
  for(const [lang,width,height,k] of [["en",960,640,0],["zh",1280,800,1]]){
   const page=await browser.newPage({viewport:{width,height}});
   const errors=[],fit=process.argv[2]==="fit";
   page.setDefaultTimeout(8000);
   page.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
   await page.addInitScript(l=>localStorage.setItem("sw.lang",l),lang);
   await page.goto("http://127.0.0.1:4388/");
   await page.waitForFunction(()=>game?.villageInfo?.toolPlans?.length===24);
   await page.evaluate(port=>{closeDeck();openCouncil(game.voyage,11,port)},k);
   const card=page.locator('.builtShops [data-craft="20"]');
   const count=()=>page.evaluate(port=>stockRows(game.voyage,port).find(r=>r.id==="kit20").qty,k);
   const button=card.locator(".fitKit");
   if(fit){
     assert.equal(await count(),0);
     assert.ok(await button.isEnabled());
     for(const accept of [false,true]){
       page.once("dialog",d=>accept?d.accept():d.dismiss());
       await button.click();
       if(!accept)assert.equal(await count(),0);
     }
     await button.waitFor({state:"detached"});
   }
   assert.equal(await count(),1);
   const text=await card.innerText();
   assert.match(text,fit?/6\/6/:/5\/6/);
   if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
   assert.doesNotMatch(text,/undefined|NaN/);
   for(const size of [2,1,0]){
     await page.evaluate(n=>{keep("font",String(n));appearance()},size);
     assert.ok(await card.evaluate(el=>[el,...el.querySelectorAll(".shopKit,.shopTitle,button")].every(c=>c.scrollWidth<=c.clientWidth+1)));
   }
   await card.evaluate(el=>el.scrollIntoView({block:"center"}));
   await page.screenshot({path:"target/kit-"+lang+"-"+process.argv[2]+".png"});
   assert.deepEqual(errors,[]);
   console.log("PASS",lang,process.argv[2]);
   await page.close();
  }
 }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
