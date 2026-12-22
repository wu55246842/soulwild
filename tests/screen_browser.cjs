const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function main(){
  const [lang="en",w="960",h="640",font="2",route="0"]=process.argv.slice(2);
  const n=Number(route),width=Number(w),height=Number(h);
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--mute-audio","--disable-gpu","--renderer-process-limit=1"]});
  const page=await browser.newPage({viewport:{width,height}});
  const errors=[],shots=[];
  const scenario=[lang,width+"x"+height,font].join("-");
  page.setDefaultTimeout(9000);
  page.on("pageerror",e=>errors.push(e.message));
  const loc=s=>page.locator(s);
  // Only the temporary game page. Never capture the desktop or user profiles.
  const film=process.argv[7],timeline=[];
  let running=false,chain=Promise.resolve(),pump;
  const frame=label=>{
    if(!film)return;
    chain=chain.then(async()=>{
      if(!running&&!label)return;
      const index=timeline.length;
      const tick=await page.evaluate(()=>game?.tick??0);
      await page.screenshot({path:film+"/"+String(index).padStart(5,"0")+".jpg",type:"jpeg",quality:88,timeout:9000});
      timeline.push({label,index,tick,ms:Date.now()});
    });
    return chain;
  };
  const check=async label=>{
    const [text,overflow,clipped]=await loc("#journal").evaluate(el=>[
      el.innerText,el.scrollWidth-el.clientWidth,
      [...el.querySelectorAll("#paper>.choice,.watchAccept,.endingProgress")]
        .filter(e=>e.offsetWidth&&(e.scrollWidth>e.clientWidth+2||e.scrollHeight>e.clientHeight+2))
        .map(e=>e.innerText)
    ]);
    assert.deepEqual(clipped,[],label+" clipped controls "+clipped.join(" "));
    assert.ok(overflow<=1,label+" overflow "+overflow);
    assert.doesNotMatch(text,/undefined|NaN|\[object Object\]/);
    if(lang==="en")assert.doesNotMatch(text,/[\u4e00-\u9fff]/);
    assert.deepEqual(errors,[]);
  };
  try{
    await page.addInitScript(([l,f])=>{localStorage.setItem("sw.lang",l);localStorage.setItem("sw.font",f)},[lang,font]);
    await page.goto([720,1080].includes(height)?"http://127.0.0.1:4396/":"http://127.0.0.1:4393/");
    await loc("#dock .primary").click();
    await loc(".titlePlay").last().waitFor();
    assert.equal(await page.evaluate(()=>getComputedStyle(document.body).getPropertyValue("--reading").trim()),["14px","17.5px","21px"][+font]);
    const format=await page.evaluate(()=>game.saveFormat);
    assert.ok(Number.isInteger(format));
    assert.ok((await loc("#paper").innerText()).includes((lang==="zh"?"格式 ":"format ")+format));
    await check("menu");
    if(film){
      running=true;
      await frame("menu");
      pump=(async()=>{
        while(running){
          await new Promise(done=>setTimeout(done,140));
          if(running)await frame("");
        }
      })().catch(err=>{errors.push(err.message);running=false});
    }
    await loc(".titlePlay").last().click();
    await loc(".startPlan").nth(n%2?3:1).click();
    await loc("#crew-seed").fill(["741","0","49283","4294967295"][n]);
    await loc(".reviewCrew").click();
    await check("embark");
    const capture=async code=>{const name=scenario+"-"+code+".png";await page.screenshot({path:"target/screen-"+name});shots.push(name)};
    await capture("start");
    await frame("embark");
    await loc(".departure .primary").click();
    let prior="",steps=0;
    const decisions=[];
    while(++steps<90){
      // Waiting for simulated travel is not a click timeout. Fail if the
      // game stops making progress, with a separate upper bound per journey.
      const untilNext=last=>{
        const v=game?.voyage;
        if(!v||game.speed||!document.querySelector("#journal[open]"))return;
        const m=game.field?.mission,c=v.encounters.at(-1);
        const kind=v.event===25?"end":game.watch?"watch":game.rescue?"rescue":m?m.agent==null?"scout":"report":
          c?.event===v.event&&!c.retreat&&!c.cleared?"play":"pick";
        const key=[v.event,kind,m?.id,v.rescues.at(-1)?.stage,c?.plays.length,v.alerts.at(-1)?.moves.length].join("/");
        if(key!==last)return {key,kind,e:v.event,id:m?.id,play:c?.pattern[c?.plays.length]};
      };
      let state;
      const started=Date.now();
      for(;;){
        const tick=await page.evaluate(()=>game?.tick);
        try {
          state=await page.waitForFunction(untilNext,prior);
          break;
        } catch(err){
          const now=await page.evaluate(()=>({tick:game?.tick,speed:game?.speed}));
          if(err.name!=="TimeoutError"||!now.speed||!(now.tick>tick)||Date.now()-started>=25000)throw err;
          console.error("Still traveling",scenario,prior,tick,now.tick);
        }
      }
      const {key,kind,e,id,play}=await state.jsonValue();
      await state.dispose();
      prior=key;
      if(e===24||kind==="end"){
        const locks=await loc(".endingProgress").evaluateAll(rows=>rows.map(r=>r.dataset.available==="true"));
        const available=await page.evaluate(()=>game.council.available);
        assert.deepEqual(locks,available);
        if(e===24)assert.deepEqual(locks,await page.evaluate(()=>game.options.map(o=>o.enabled)));
        assert.ok(locks[[0,2,1,2][n]]);
        await loc(".endingProgress").first().scrollIntoViewIfNeeded();
        await capture(kind);
      }
      if(kind==="rescue"&&e===9&&key.includes("Signal"))await capture("rescue");
      await check(key);
      await frame(key);
      if(kind==="end")break;
      const choices=loc("#paper>.choice");
      if(kind==="watch")await loc(".watchAccept").nth(n%3).click();
      else if(kind==="rescue")await loc("#paper>.choice:enabled").first().click();
      else if(kind==="scout")await loc("#paper>.goods").nth((id+n)%3).locator("button").nth(n%2).click();
      else if(kind==="report")await choices.nth(n%2).click();
      else if(kind==="play")await choices.nth(play).click();
      else{
        const i=e===24?[0,2,1,2][n]:e===7?n:n%2;
        const idx=await choices.nth(i).isEnabled()?i:await choices.evaluateAll(xs=>xs.findIndex(x=>!x.disabled));
        assert.ok(idx>=0);
        if(e===24)assert.equal(idx,i);
        await choices.nth(idx).click();
        decisions.push(idx);
        if(e===1)await loc("button[data-speed='8']").click();
      }
    }
    assert.equal(decisions.length,24);
    assert.deepEqual(await page.evaluate(()=>game.voyage.history.map(x=>x.choice)),decisions);
    await loc(".guideTab").click();
    await loc(".briefOpen").click();
    await loc(".briefBody").waitFor();
    await check("recap");
    assert.equal(await loc(".briefTrack").count(),3);
    assert.match(await loc(".briefLast").innerText(),/E24/);
    await capture("recap");
    await frame("recap");
    running=false;
    await pump;
    await loc(".briefLetter").click();
    await loc(".endingProgress").first().waitFor();
    assert.equal(shots.length,5);
    assert.equal(await page.evaluate(()=>game.voyage.event),25);
    assert.deepEqual(errors,[]);
    console.log(JSON.stringify({lang,width,height,font:Number(font),route:n,steps,decisions,format,shots,timeline,edge:browser.version()}));
  }catch(e){
    console.error(await page.evaluate(()=>[game?.tick,game?.speed,game?.voyage?.event,document.getElementById("journal").open,document.getElementById("paper").innerText.slice(-320)]));
    await page.screenshot({path:"target/sail-error.png"});
    throw e;
  }finally{running=false;await pump;await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
