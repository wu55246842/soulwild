const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function main(){
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--renderer-process-limit=1"]});
  try{
    const lang=process.argv[2],width=lang==="zh"?1280:960,height=lang==="zh"?800:640;
    {
      const page=await browser.newPage({viewport:{width,height}});
      const errors=[];
      page.setDefaultTimeout(9000);
      page.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
      await page.addInitScript(l=>localStorage.setItem("sw.lang",l),lang);
      await page.goto("http://127.0.0.1:4388/");
      await page.waitForFunction(()=>game?.voyage?.living?.habitats);
      await page.evaluate(()=>{closeDeck();showDeck(9)});
      const vista=page.locator(".villageScene");
      await vista.waitFor();
      const images=new Set();
      for(let i=0;i<5;i++){
        await page.locator(".villagePorts button").nth(i).click();
        await vista.waitFor();
        assert.ok(await page.locator(".villageHero").evaluate(el=>el.scrollWidth<=el.clientWidth+1));
        images.add(await vista.evaluate(el=>el.toDataURL()));
      }
      assert.equal(images.size,5);
      if(lang==="en")assert.doesNotMatch(await page.locator(".villageBook").innerText(),/\p{Script=Han}/u);
      await page.locator(".villageHero").screenshot({path:"target/rc-harbor-"+lang+".png"});
      await page.evaluate(()=>{closeDeck();setFollow(false);const p=game.sites.find(s=>s.kind==="village").pos;cx=X(p);cy=Y(p)-1;reduced=true});
      for(const zoom of [8,16,26,34]){
        const unchanged=await page.evaluate(z=>{
          scale=z;
          const s=game.voyage.living.villages.society;
          s.era.charters.realms[0].seat=0;
          game.voyage.living.villages.districts[0].wards=8;
          s.offices[0].town=true;
          s.era.quest.academy.kits[0]={role:3,grade:3};
          const frame=requestAnimationFrame;
          requestAnimationFrame=()=>{};
          render(1000);
          const a=ctx.canvas.toDataURL();
          render(3700);
          requestAnimationFrame=frame;
          return ctx.canvas.toDataURL()===a;
        },zoom);
        assert.ok(unchanged);
      }
      const capture=await page.evaluate(()=>{
        const c=game.voyage.living.villages;
        const k=0;
        c.society.era.charters.realms[0].seat=k;
        c.districts[k].wards=8;
        c.society.offices[k].town=true;
        c.districts[k].built=[3,1,1,1];
        const frame=requestAnimationFrame;
        requestAnimationFrame=()=>{};
        render(0);
        requestAnimationFrame=frame;
        return ctx.canvas.toDataURL().split(",")[1];
      });
      require("node:fs").writeFileSync("target/rc-capital-"+lang+".png",Buffer.from(capture,"base64"));
      assert.deepEqual(errors,[]);
      await page.close();
      console.log("PASS five harbors, four zoom levels and reduced motion",lang,width,height);
    }
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1;});
