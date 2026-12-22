const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function main(){
 const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
 const light=process.argv[2]==="light";
 try{
  for(const [lang,width,height] of [["en",960,640],["zh",1280,800]]){
   const page=await browser.newPage({viewport:{width,height}});
   const errors=[];
   page.setDefaultTimeout(7500);
   page.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
   await page.addInitScript(l=>localStorage.setItem("sw.lang",l),lang);
   await page.goto("http://127.0.0.1:4388/");
   await page.waitForFunction(()=>game?.voyage);
   const guide=async()=>page.evaluate(()=>{closeDeck();return showDeck(11)});
   await guide();
   if(light){
     assert.equal(await page.locator(".eventLink").count(),0);
     await page.evaluate(()=>showDeck(14));
     assert.equal(await page.evaluate(()=>tab),11);
     assert.deepEqual(errors,[]);
     await page.close();
     continue;
   }
   await page.locator(".eventLink").click();
   const panel=page.locator(".eventIndex");
   await panel.waitFor();
   const result=await page.evaluate(()=>{
     const v=game.voyage,rows=eventRows(v),s=v.living.villages.society;
     const p=v.frontier.posts[0].petitions.current;
     return {rows,topic:p.topic,deadline:p.posted+3,total:rows.length,
       work:s.requests.open?.posted,mail:s.mail?.pending?.posted};
   });
   assert.equal(result.total,303);
   assert.equal(new Set(result.rows.map(r=>r.title)).size,303);
   const report=result.rows.find(r=>r.id==="4-"+result.topic);
   assert.ok(report.when.endsWith("D"+result.deadline));
   if(result.work)assert.ok(result.rows.some(r=>r.group===1&&r.when.endsWith("D"+(result.work+6))));
   if(result.mail)assert.ok(result.rows.some(r=>r.group===2&&r.when.endsWith("D"+(result.mail+4))));
   const all=[];
   do{
     const text=await panel.innerText();
     assert.doesNotMatch(text,/undefined|NaN|null|\[object Object\]/);
     if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
     for(const size of [2,1,0]){
       const overflow=await panel.evaluate((el,n)=>{
         keep("font",String(n));appearance();
         return [el,...el.querySelectorAll(".inventoryRow,.stockText,button")].filter(x=>x.scrollWidth>x.clientWidth+1).map(x=>x.className);
       },size);
       assert.deepEqual(overflow,[]);
     }
     if(!all.length)await page.screenshot({path:"target/events-"+lang+".png"});
     all.push(...await panel.locator("[data-event]").evaluateAll(els=>els.map(e=>e.dataset.event)));
     if(await panel.locator(".eventNext").isDisabled())break;
     await panel.locator(".eventNext").click();
   }while(all.length<=303);
   assert.equal(new Set(all).size,303);
   await panel.locator(".eventActive").click();
   const live=[];
   do{
     live.push(...await panel.locator(".liveEvent").evaluateAll(els=>els.map(el=>el.dataset.event)));
     if(await panel.locator(".eventNext").isDisabled())break;
     await panel.locator(".eventNext").click();
   }while(live.length<=result.total);
   assert.deepEqual(live.sort(),result.rows.filter(r=>r.when).map(r=>r.id).sort());
   const input=panel.locator("input");
   await input.fill("<none>");
   await panel.locator(".eventClear").click();
   for(const [group,id,section] of [[1,"1-3",8],[2,"2-1",12],[3,"3-15",16],[4,report.id,0],[5,"5-0",15],[6,"6-0",0],[7,"7-24",18],[8,"8-23",19],[9,"9-23",20],[10,"10-23",21],[11,"11-23",22],[12,"12-24",6],[13,"13-50",23]]){
     await panel.locator(".eventGroup").nth(group).click();
     const title=result.rows.find(r=>r.id===id).title;
     await input.fill(title);
     await page.evaluate(()=>draw());
     assert.ok(await input.evaluate(el=>el===document.activeElement));
     await page.locator('[data-event="'+id+'"] .eventGo').click();
     if(group===4)await page.locator(".localNews").waitFor();
     else if(group===6)await page.locator("[data-find=\'0\']").waitFor();
     else assert.equal(await page.evaluate(()=>tab===10&&islandView.section),section);
     await guide();
     await page.locator(".eventLink").click();
     assert.equal(await input.inputValue(),title);
     await input.fill("");
   }
   await panel.locator(".eventBack").click();
   assert.deepEqual(errors,[]);
   console.log("PASS",lang,result.total,report.when,result.work,result.mail);
   await page.close();
  }
 }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
