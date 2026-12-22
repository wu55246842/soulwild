const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||process.cwd()+"/target/guide-browser/node_modules/playwright-core");
async function exercise(lang,origin,profile){
  const options={channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"],viewport:{width:960,height:640}};
  let browser;
  const errors=[];
  async function start(first=false){
    browser=await chromium.launchPersistentContext(profile,options);
    const page=browser.pages()[0];
    page.setDefaultTimeout(10000);
    if(first)await page.addInitScript(lang=>{
      localStorage.setItem("sw.font","2");
      localStorage.setItem("sw.lang",lang);
      localStorage.setItem("sw.controls",JSON.stringify(Array(17).fill("x")));
    },lang);
    page.on("pageerror",e=>errors.push(e.message));
    await page.goto(origin);
    await page.waitForFunction(()=>game?.voyage?.event===1);
    return page;
  }
  try{
    let p=await start(true);
    const loc=sel=>p.locator(sel),key=k=>p.keyboard.press(k);
    const open=async()=>{await p.evaluate(()=>showDeck(5));await loc(".keyPanel").waitFor()};
    const map=async()=>{
      await p.evaluate(()=>{closeDeck();document.activeElement.blur()});
      await p.waitForFunction(()=>!document.querySelector("dialog[open]"));
    };
    const assign=async(i,k)=>{
      await loc(".keyChoice").nth(i).click();
      await key(k);
    };
    await open();
    assert.equal(await loc(".keyChoice").count(),17);
    assert.deepEqual(await p.evaluate(()=>controls),await p.evaluate(()=>mapKeys));
    await assign(6,"h");
    assert.match(await loc(".keyPanel small").first().innerText(),/已用于|used by/);
    await key("Escape");
    assert.equal(await p.evaluate(()=>journal.open&&controls[6]==="g"),true);
    await assign(6,"q");await assign(14,"r");
    await assign(0,"v");
    await assign(4,"Space");
    assert.equal(await p.evaluate(()=>controls[4])," ");
    assert.equal(await loc(".keyChoice.on").count(),0);
    assert.deepEqual(await p.evaluate(()=>[controls[6],controls[14],controls[0]]),["q","r","v"]);
    await loc(".keyChoice").nth(5).scrollIntoViewIfNeeded();
    const panel=await loc(".keyPanel").innerText();
    assert.doesNotMatch(panel,/undefined|NaN|\[object Object]/);
    if(lang==="en")assert.doesNotMatch(panel,/\p{Script=Han}/u);
    assert.ok(await loc(".keyPanel").evaluate(el=>[el,...el.querySelectorAll("*")].every(x=>!x.clientWidth||x.scrollWidth<=x.clientWidth+1)));
    const top=await loc(".keyPanel small").first().evaluate(el=>el.getBoundingClientRect().top);
    assert.ok(await loc("#tabs").evaluate((el,y)=>el.getBoundingClientRect().bottom<=y+1,top));
    await p.screenshot({path:"target/keys-"+lang+".png"});
    await browser.close();browser=null;
    p=await start();
    await map();
    await key("Space");
    await p.waitForFunction(()=>journal.open&&tab===0);
    await map();
    await key("g");
    assert.equal(await p.evaluate(()=>journal.open),false);
    await key("q");
    await p.waitForFunction(()=>journal.open&&tab===11);
    assert.match(await loc("#tabs").innerText(),/Q/);
    assert.match(await loc("#paper").innerText(),/Q/);
    await map();
    const before=await p.evaluate(()=>selected);
    await key("ArrowRight");
    assert.equal(await p.evaluate(()=>selected),before);
    await key("r");
    assert.equal(await p.evaluate(()=>selected),(before+1)%3);
    await key("p");
    const port=await p.evaluate(()=>inspected);
    assert.ok(port>=0);
    await key("r");
    assert.equal(await p.evaluate(()=>inspected),(port+1)%5);
    await key("Escape");
    assert.equal(await p.evaluate(()=>inspected),-1);
    await key("v");
    assert.equal(await p.evaluate(()=>game.speed),0);
    await open();
    await loc(".keyReset").click();
    assert.deepEqual(await p.evaluate(()=>controls),await p.evaluate(()=>mapKeys));
    await map();await key("g");
    await p.waitForFunction(()=>journal.open&&tab===11);
    assert.deepEqual(errors,[]);
    console.log("PASS",lang,"17 keys, invalid preferences, conflict, cancel, remap, Edge restart, ports, guide, pause guard and reset");
  }finally{await browser?.close()}
}
exercise(...process.argv.slice(2)).catch(e=>{console.error(e);process.exitCode=1});
