const {chromium}=require(process.env.SW_PLAYWRIGHT||process.cwd()+"/target/guide-browser/node_modules/playwright-core");
const assert=require("node:assert/strict");

async function run(){
  const lang=process.argv[2],zh=lang==="zh";
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  try{
    const page=await browser.newPage({viewport:zh?{width:1280,height:900}:{width:960,height:640}});
    const errors=[],find=sel=>page.locator(sel);
    page.setDefaultTimeout(11000);
    page.on("pageerror",e=>{console.error(e.message);errors.push(e.message)});
    await page.addInitScript(l=>{
      localStorage.setItem("sw.lang",l);
      if(l==="en")localStorage.setItem("sw.font","2");
    },lang);
    await page.goto("http://127.0.0.1:4388/");
    await page.waitForFunction(()=>game?.villageInfo?.wilds);
    await page.evaluate(()=>{closeDeck();return showDeck(11)});
    await find(".wildLink").click();
    const check=async(name)=>{
      const book=find(".wildBook"),t=await book.innerText();
      assert.doesNotMatch(t,/undefined|NaN|\[object Object\]/);
      if(!zh)assert.doesNotMatch(t,/\p{Script=Han}/u);
      assert.deepEqual(await book.evaluate(el=>[el,...el.querySelectorAll("*")].filter(n=>n.clientWidth&&n.scrollWidth>n.clientWidth+2).map(n=>n.className)),[]);
      assert.deepEqual(errors,[]);
      await page.screenshot({path:"target/wild-"+lang+"-"+name+".png"});
    };
    const info=()=>page.evaluate(()=>game.villageInfo.wilds);
    const wait=rev=>page.waitForFunction(r=>game?.villageInfo?.wilds?.revision===r+1&&!wildBusy,rev);
    if(process.argv[3]==="auto"){
      await find(".wildAuto").click();
      await find(".wildLiveTile").first().waitFor();
      await page.waitForFunction(()=>game.voyage.living.tidewilds.logs.at(-1).moves.some(m=>m.auto));
      await check("live");
      assert.deepEqual((await info()).options,[]);
      await find(".wildPause").click();
      await find(".wildCommit").waitFor();
      return;
    }
    if(zh){
      await find(".wildStart").first().waitFor();
      assert.equal(await find(".wildStart").count(),5);
      await check("map");
      await find(".wildStart").first().click();
      await wait(0);
      assert.equal(await find(".wildSite.fog").count(),9);
      await check("land");
      const choice=(await info()).choice;
      await find(".wildSite").nth(choice[0]).click();
      await find(".wildLead").nth((choice[1]+1)%3).click();
      await find(".wildSuggest").click();
      await find(".wildCommit").press("Enter");
      await wait(1);
      assert.equal(await find(".wildSite.visited").count(),1);
      await check("scout");
    }else{
      await find(".wildCommit").waitFor();
      const start=await info();
      assert.equal(start.revision,2);
      await check("active");
      await find(".wildGuide summary").click();
      await check("forecast");
      for(let i=0;i<11;i++){
        const b=await info();
        if(!b.active)break;
        const [action,leader]=b.choice,p=b.options.find(x=>x.leader===leader&&x.action===action);
        await find(".wildSuggest").click();
        await find(".wildCommit").press("Enter");
        await wait(b.revision);
        const c=(await info()).state.camp;
        assert.deepEqual(c.stock,p.stock);
        assert.equal(c.hp,p.hp);
        if(c.round===4||c.round===8)await check("watch"+c.round);
      }
      await find(".wildResult").waitFor();
      await check("end");
      assert.equal((await info()).active,false);
    }
    assert.deepEqual(errors,[]);
  }finally{await browser.close()}
}
run().catch(e=>{console.error(e);process.exitCode=1});
