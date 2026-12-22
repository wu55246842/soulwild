const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function main(){
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  try{
    const lang=process.argv[2],width=lang==="zh"?1280:960,height=lang==="zh"?800:640;
    const page=await browser.newPage({viewport:{width,height}});
    const errors=[];
    page.setDefaultTimeout(9000);
    page.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
    await page.addInitScript(l=>localStorage.setItem("sw.lang",l),lang);
    await page.goto("http://127.0.0.1:4388/");
    await page.waitForFunction(()=>game?.voyage?.living?.villages?.society);
    await page.evaluate(()=>{closeDeck();showDeck(10)});
    const panel=page.locator(".islandCouncil");
    await panel.locator(".socTabs").first().locator("button").nth(6).click();
    await panel.locator(".openTrophies").click();
    const item=panel.locator('[data-item="0"] .useTrophy');
    await item.waitFor();
    const art=await page.evaluate(()=>{
      const all=[...document.querySelectorAll(".trophyArt")];
      const sheet=document.createElement("canvas");
      sheet.width=sheet.height=480;
      const c=sheet.getContext("2d");c.imageSmoothingEnabled=false;
      all.forEach((tile,i)=>c.drawImage(tile,i%5*96,Math.floor(i/5)*96,96,96));
      return [new Set(all.map(el=>el.toDataURL())).size,sheet.toDataURL()];
    });
    assert.equal(art[0],25);
    require("node:fs").writeFileSync("target/rc-armory.png",Buffer.from(art[1].split(",")[1],"base64"));
    assert.equal(await panel.locator(".trophyCard").count(),25);
    const text=await panel.innerText();
    if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
    assert.doesNotMatch(text,/undefined|NaN|\[object Object\]/);
    for(const size of [2,1,0]){
      await page.evaluate(n=>{keep("font",String(n));appearance()},size);
      assert.ok(await panel.evaluate(el=>[el,...el.querySelectorAll(".trophyCard,.trophyGrid,button")].every(c=>c.scrollWidth<=c.clientWidth+1)));
    }
    const stock=()=>page.evaluate(()=>game.villageInfo.armory.stock[0]);
    const before=await stock();
    assert.ok(before>=1);
    const change=async b=>{page.once("dialog",d=>d.accept());await b.click()};
    const revision=async n=>page.waitForFunction(r=>game.voyage.living.villages.society.era.quest.armory?.revision===r,n);
    page.once("dialog",d=>d.dismiss());
    await item.click();
    assert.equal(await stock(),before);
    await change(item);await revision(1);
    assert.equal(await stock(),before-1);
    assert.ok(await item.isDisabled());
    await item.evaluate(el=>el.scrollIntoView({block:"center"}));
    await page.screenshot({path:"target/rc-armory-"+lang+".png"});
    const other=panel.locator(".socTabs").nth(1).locator("button").nth(1);
    await other.click();
    const owner=panel.locator(".ownerLink");
    await owner.waitFor();
    assert.ok(await item.isDisabled());
    await owner.click();
    await change(panel.locator(".removeTrophy"));await revision(2);
    await other.click();
    await change(item);await revision(3);
    assert.equal(await stock(),before-1);
    await panel.locator(".backToRaids").click();
    await panel.locator(".raidKit").waitFor();
    assert.deepEqual(errors,[]);
    console.log("PASS",lang,width,height,"25 icons, 3 sizes, cancel, craft, owner, unequip and transfer");
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
