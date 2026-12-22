// Measure headless browser frame intervals, not minimum-spec hardware FPS.
const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function main(){
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  try{
    const page=await browser.newPage({viewport:{width:1920,height:1080}});
    const errors=[];
    page.setDefaultTimeout(10000);
    page.on("pageerror",e=>errors.push(e.message));
    await page.goto("http://127.0.0.1:4388/");
    await page.waitForFunction(()=>game?.voyage?.living?.villages?.society?.era?.day>=80);
    await page.evaluate(()=>{closeDeck();closePort();document.activeElement?.blur();});
    const idle=[];
    const record=r=>{if(new URL(r.url()).pathname==="/state")idle.push(r.status())};
    page.on("response",record);
    await page.waitForFunction(()=>!game.speed && !!worldToken && !refreshing);
    await page.waitForTimeout(1250);
    page.off("response",record);
    assert.ok(idle.filter(x=>x===204).length>=3,JSON.stringify(idle));
    const stats=await page.evaluate(async()=>{
      const before=game.tick;
      if(!game.speed)await command({action:"Speed",value:1});
      const samples=[];
      await new Promise(resolve=>{
        function frame(t){
          samples.push(t);
          if(samples.length<=150)requestAnimationFrame(frame);
          else resolve();
        }
        requestAnimationFrame(frame);
      });
      await command({action:"Speed",value:0});
      const gaps=samples.slice(1).map((x,i)=>x-samples[i]).sort((a,b)=>a-b);
      const fps=1000*gaps.length/(samples.at(-1)-samples[0]);
      return {fps:+fps.toFixed(2),p95Ms:+gaps[Math.ceil(gaps.length*.95)-1].toFixed(2),maxMs:+gaps.at(-1).toFixed(2),
        frames:gaps.length,over34ms:gaps.filter(v=>v>34).length,steps:game.tick-before};
    });
    assert.ok(stats.steps>0);
    await page.evaluate(()=>openCouncil(game.voyage,2));
    await page.locator(".nextCitizen").click();
    await page.locator(".socTabs").first().locator("button").nth(8).click();
    await page.locator(".islandCouncil").waitFor();
    assert.doesNotMatch(await page.locator(".islandCouncil").innerText(),/undefined|NaN|\[object Object\]/);
    assert.equal(await page.evaluate(()=>game.speed),0);
    assert.deepEqual(errors,[]);
    stats.unchanged=idle.filter(x=>x===204).length;
    console.log(JSON.stringify(stats));
  } finally {await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
