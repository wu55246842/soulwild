const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||process.cwd()+"/target/guide-browser/node_modules/playwright-core");
async function run(lang,url){
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--mute-audio","--disable-gpu","--renderer-process-limit=1"]});
  const page=await browser.newPage({viewport:{width:960,height:640}}),errors=[];
  page.setDefaultTimeout(10000);
  page.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
  try{
    await page.addInitScript(l=>{localStorage.setItem("sw.lang",l);localStorage.setItem("sw.font","2")},lang);
    await page.goto(url);
    await page.waitForFunction(()=>game?.slot===2);
    const loc=x=>page.locator(x);
    async function read(slot){
      await page.evaluate(()=>showDeck(4));
      await loc(".slot").nth(slot).getByRole("button",{name:lang==="zh"?"读取":"Load",exact:true}).click();
      await loc(".briefBody").waitFor();
      const raw=await loc(".briefBody").innerText();
      assert.doesNotMatch(raw,/undefined|NaN|\[object Object\]/);
      if(lang==="en")assert.doesNotMatch(raw,/[\u4e00-\u9fff]/);
      assert.equal(await loc(".briefTrack").count(),3);
      assert.ok(await loc("#journal").evaluate(j=>j.scrollWidth<=j.clientWidth+1));
      assert.equal(await page.evaluate(()=>game.speed),0);
      assert.equal(await page.evaluate(()=>game.slot),slot);
      return raw;
    }
    const text=await read(1);
    assert.match(text,/E08/);
    assert.match(text,/E07/);
    assert.match(text,/药箱先行|Medicine first/);
    assert.match(text,/迟到|late/);
    assert.equal(await loc(".briefResume").count(),0);
    await page.screenshot({path:"target/brief-"+lang+".png"});
    await loc(".briefHistory").click();
    await loc(".studyOpen").waitFor();
    await page.evaluate(()=>showDeck(11));
    await loc(".briefOpen").click();
    await loc(".briefLetter").click();
    assert.equal(await page.evaluate(()=>tab),0);
    await page.evaluate(()=>showDeck(18));
    await loc(".briefTrack").last().click();
    assert.ok(await page.evaluate(()=>selected===2&&!journal.open&&!game.speed));
    await read(2);
    const snapshot=()=>page.evaluate(()=>[game.playSession,game.tick,game.voyage.history.length,game.voyage.debt]);
    const state=await snapshot();
    await loc(".briefGoals").click();
    await loc(".briefOpen").click();
    await page.waitForTimeout(450);
    assert.deepEqual(await snapshot(),state);
    await loc(".briefResume").click();
    await page.waitForFunction(n=>game.speed===1&&game.tick>n&&!journal.open,state[1]);
    assert.deepEqual(errors,[]);
  }catch(e){
    await page.screenshot({path:"target/brief-err.png"});
    throw e;
  }finally{await browser.close()}
}
run(...process.argv.slice(2)).catch(e=>{console.error(e);process.exitCode=1});
