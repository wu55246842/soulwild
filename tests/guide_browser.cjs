// Run against an isolated paused full campaign on port 4388.
const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function main(){
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  try{
    for(const [lang,width,height] of [["zh",1280,780],["en",960,640]]){
      const page=await browser.newPage({viewport:{width,height}});
      const errors=[];
      page.on("pageerror",e=>errors.push(e.message));
      await page.addInitScript(l=>localStorage.setItem("sw.lang",l),lang);
      await page.goto("http://127.0.0.1:4388/");
      await page.waitForFunction(()=>game?.voyage?.living?.villages?.society!=null);
      await page.evaluate(()=>{closeDeck();document.activeElement?.blur();});
      await page.keyboard.press("g");
      await page.locator(".guideAwards").waitFor({timeout:5000});
      assert.equal(await page.locator(".guideAwards>div").count(),40);
      const title=await page.locator("#caption").innerText();
      assert.equal(title,lang==="zh"?"航行指南":"Voyage guide");
      assert.ok(await page.locator("#journal").evaluate(e=>e.scrollWidth<=e.clientWidth+1));
      assert.ok(await page.locator(".guideAwards small").evaluateAll(nodes=>nodes.every(e=>e.offsetHeight<30)));
      await page.screenshot({path:"target/guide-"+lang+".png"});
      const track=id=>page.locator('[data-goal="'+id+'"] .goalTrack').click();
      const goal=page.locator(".pinnedGoal");
      for(const id of ["MASTERWORK","HEIR","NINE_BEACONS","REOPEN","FIELD_MEDIC","REFUGE","ALL_CAUSES"]){
        await track(id);
        await goal.waitFor({timeout:2000});
        const text=await goal.innerText();
        assert.doesNotMatch(text,/undefined|NaN|\[object Object\]/);
        if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
        assert.ok(await goal.evaluate(e=>e.scrollWidth<=e.clientWidth+1));
      }
      assert.match(await goal.innerText(),/0\/12/);
      await page.reload();
      await page.waitForFunction(()=>game?.voyage?.living?.villages?.society!=null);
      await page.evaluate(()=>{closeDeck();document.activeElement?.blur()});
      await page.keyboard.press("g");
      await goal.waitFor({timeout:2500});
      assert.match(await goal.innerText(),/0\/12/);
      await page.screenshot({path:"target/guide-pin-"+lang+".png"});
      await goal.locator(".goalGo").click();
      await page.locator(".openForum").waitFor({timeout:3000});
      await page.locator(".guideTab").click();
      await goal.locator(".goalClear").click();
      assert.equal(await goal.count(),0);
      await page.locator(".guideAction").first().click();
      assert.equal(await page.locator(".guideAwards").count(),0);
      assert.deepEqual(errors,[]);
      console.log("PASS Edge",lang,width,height);
      await page.close();
    }
  }finally{await browser.close();}
}
main().catch(e=>{console.error(e);process.exitCode=1;});
