const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function main(){
 const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
 try{
  for(const [lang,width,height] of [["en",960,640],["zh",1280,800]]){
   const page=await browser.newPage({viewport:{width,height}});
   const errors=[];
   page.setDefaultTimeout(12000);
   page.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
   await page.addInitScript(l=>localStorage.setItem("sw.lang",l),lang);
   await page.goto("http://127.0.0.1:4388/");
   await page.waitForFunction(()=>game?.voyage?.living?.villages?.society?.circle);
   await page.evaluate(()=>{closeDeck();openCouncil(game.voyage,7,0)});
   const panel=page.locator(".islandCouncil");
   await panel.locator(".openCircle").click();
   await page.locator(".neighborGrid").waitFor();
   const count=await page.locator(".inspectNeighbor").count();
   assert.ok(count>0&&count<=60);
   await page.locator(".neighborGrid").evaluate(el=>el.scrollIntoView({block:"start"}));
   await page.screenshot({path:"target/rc-neighbors-"+lang+".png"});
   const ordinal=await page.evaluate(()=>{
     const c=game.voyage.living.villages,s=c.society;
     return s.circle.filter(m=>c.residents[s.memorial?s.memorial.ids.indexOf(m.id):m.id].home===0).sort((a,b)=>a.id-b.id).findIndex(m=>!m.appeal&&m.diary.length===6);
   });
   assert.ok(ordinal>=0);
   await page.locator(".inspectNeighbor").nth(ordinal).click();
   const detail=page.locator(".volunteer");
   await detail.waitFor();
   const text=await detail.innerText();
   if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
   assert.doesNotMatch(text,/undefined|NaN|\[object Object\]/);
   assert.ok(await panel.evaluate(el=>el.scrollWidth<=el.clientWidth+1));
   assert.equal(await detail.locator(".dutyEntry").count(),6);
   assert.equal(await detail.locator(".suggestDuty").count(),4);
   const advice=detail.locator(".suggestDuty").nth(2);
   page.once("dialog",d=>d.dismiss());
   await advice.click();
   assert.equal(await detail.locator(".suggestDuty").count(),4);
   page.once("dialog",d=>d.accept());
   await advice.click();
   await page.waitForFunction(()=>game.voyage.living.villages.society.circle.filter(m=>m.appeal).length===(localStorage.getItem("sw.lang")==="en"?1:2));
   await detail.locator(".suggestDuty").first().waitFor({state:"detached"});
   await detail.evaluate(el=>el.scrollIntoView({block:"start"}));
   await page.screenshot({path:"target/rc-neighbor-"+lang+".png"});
   await detail.locator(".openCircle").click();
   await page.locator(".neighborGrid").waitFor();
   assert.deepEqual(errors,[]);
   console.log("PASS",lang,count,"neighbors, diary, cancel, suggest, directory");
   await page.close();
  }
 }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
