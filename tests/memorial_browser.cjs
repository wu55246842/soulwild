const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function main(){
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  try{
    for(const [lang,width,height] of [["zh",1280,800],["en",960,640]]){
      const page=await browser.newPage({viewport:{width,height}});
      const errors=[];
      page.setDefaultTimeout(15000);
      page.on("pageerror",e=>errors.push(e.message));
      await page.addInitScript(l=>localStorage.setItem("sw.lang",l),lang);
      await page.goto("http://127.0.0.1:4388/");
      await page.waitForFunction(()=>game?.voyage?.living?.villages?.society?.memorial);
      const [alive,newest,name,count]=await page.evaluate(()=>{
        const v=game.voyage,c=v.living.villages,m=c.society.memorial;
        const id=c.residents.findIndex((r,i)=>!r.dead&&m.ids[i]!==i);
        if(id<0)throw Error("missing reindexed survivor");
        closeDeck();openCouncil(v,2,id);
        return [c.residents.filter(r=>!r.dead).length,registryName(m.recent.at(-1)[0]),registryName(m.ids[id]),m.count];
      });
      assert.equal(await page.locator(".socMetric").nth(1).locator("b").innerText(),String(alive));
      const panel=page.locator(".islandCouncil");
      assert.ok((await panel.innerText()).includes(name));
      const teacher=await page.evaluate(()=>{
        const v=game.voyage,s=v.living.villages.society;
        const i=s.citizens.findIndex(a=>a.book.former_tutor!=null);
        openCouncil(v,2,i);
        return registryName(s.citizens[i].book.former_tutor);
      });
      assert.ok((await panel.innerText()).includes(teacher));
      await page.locator(".openMemorial").click();
      await page.locator(".backFamilies").waitFor();
      const text=await panel.innerText();
      assert.ok(text.includes(newest)&&text.includes(String(count)));
      assert.equal(await panel.locator(".socPanel").count(),32);
      assert.ok(await panel.evaluate(el=>el.scrollWidth<=el.clientWidth+1));
      assert.doesNotMatch(text,/undefined|NaN|\[object Object\]/);
      if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
      await page.screenshot({path:"target/rc-memorial-"+lang+".png"});
      await page.locator(".backFamilies").click();
      await page.locator(".nextCitizen").waitFor();
      assert.deepEqual(errors,[]);
      console.log("PASS memorials",lang,count,alive);
      await page.close();
    }
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
