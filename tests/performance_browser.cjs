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
    // Trusted browser keyboard events to the first frame callback after the
    // state and selected controls agree. This is not a display scan-out time.
    await page.evaluate(()=>{
      const read=globalThis.fetch;
      globalThis.fetch=async (...args)=>{
        const result=await read(...args);
        if(args[0]==="/command"&&JSON.parse(args[1].body).action==="Speed"){
          globalThis.commitTime=result.clone().json().then(receipt=>receipt.saveMicros/1000);
        }
        return result;
      };
      globalThis.sampleInput=({type,target})=>{
        globalThis.inputResult=null;
        document.addEventListener("keydown",e=>{
          const start=e.timeStamp,tick=game.tick,speed=game.speed;
          let buttonMs=null;
          globalThis.commitTime=null;
          const frame=()=>{
            if(type==="speed"&&buttonMs===null&&document.querySelector("nav button.on")?.dataset.speed===String(target))
              buttonMs=+(performance.now()-start).toFixed(2);
            const done=type==="traveler"
              ?selected===target&&$("party").children[target].classList.contains("on")
              :game.speed===target&&document.querySelector('nav button.on')?.dataset.speed===String(target);
            if(done){
              globalThis.inputResult={type,target,speed,tick,after:game.tick,trusted:e.isTrusted,
                ...(type==="speed"?{buttonMs}:{}),
                elapsedMs:+(performance.now()-start).toFixed(2)};
            }else requestAnimationFrame(frame);
          };
          requestAnimationFrame(frame);
        },{capture:true,once:true});
      };
    });
    const inputs=[];
    const key=async(type,target,code)=>{
      await page.evaluate(args=>sampleInput(args),{type,target});
      await page.keyboard.press(code);
      await page.waitForFunction(()=>!!globalThis.inputResult);
      const row=await page.evaluate(async()=>{const result=inputResult;if(result.type==="speed")result.saveMs=await commitTime;return result});
      assert.ok(row.trusted&&row.elapsedMs>=0);
      inputs.push(row);
    };
    for(let i=0;i<4;i++){
      await key("speed",8,"8");
      const tick=inputs.at(-1).after;
      await page.waitForFunction(n=>game.tick>n&&game.speed===8,tick);
      for(let j=0;j<3;j++){
        const next=await page.evaluate(()=>(selected+1)%3);
        await key("traveler",next,"ArrowRight");
      }
      await key("speed",0,"Space");
    }
    stats.inputs=inputs;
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
