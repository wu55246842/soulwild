// Offline handbook navigation, late chapters and return to a search result.
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
const {pathToFileURL}=require("node:url");
const path=require("node:path"),fs=require("node:fs"),assert=require("node:assert/strict");
const root=path.resolve(__dirname,"..");
const version=fs.readFileSync(path.join(root,"desktop/Soulwild.csproj"),"utf8").match(/<Version>([\d.]+)<\/Version>/)[1];
async function check(){
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--disable-gpu","--mute-audio","--renderer-process-limit=1"]});
  try{
    for(const [width,height] of [[1280,720],[390,840]]){
      const page=await browser.newPage({viewport:{width,height}});
      const errors=[];
      page.on("pageerror",e=>errors.push(e.message));
      page.on("request",req=>{if(!req.url().startsWith("file:"))errors.push("unexpected request")});
      page.setDefaultTimeout(7000);
      await page.goto(pathToFileURL(path.join(root,"knowledge_base/index.html")).href);
      const locator=s=>page.locator(s);
      const total=await locator("article").count();
      assert.ok(total>=95);
      assert.equal(await locator("nav a").count(),total);
      const checkCount=async()=>assert.equal(await locator("#count").innerText(),(total-1)+" 个专题 · "+version+" 内部试玩");
      await checkCount();
      for(const slug of ["ch94","ch93","ch92","ch91","ch90","ch92","ch93","ch94"]){
        await locator('.jump a[href="#'+slug+'"]').click();
        await page.waitForFunction(id=>document.querySelector("article:not([hidden])").id===id,slug);
        assert.equal(await locator("nav .active").getAttribute("href"),"#"+slug);
        if(width>820)assert.ok(await page.evaluate(()=>{
          const pos=s=>document.querySelector(s).getBoundingClientRect();
          return pos("nav .active").top>=pos("nav").top-1 && pos("nav .active").bottom<=pos("nav").bottom+1;
        }));
        assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
      }
      const screenshot=locator('#ch94 a[href="qa/rc390-landing.png"]');
      const url=await screenshot.evaluate(a=>a.href);
      assert.equal(url,pathToFileURL(path.join(root,"knowledge_base/qa/rc390-landing.png")).href);
      const preview=await browser.newPage();
      await preview.goto(url);
      assert.deepEqual(await preview.locator("img").evaluate(img=>[img.naturalWidth,img.naturalHeight]),[1280,900]);
      await preview.close();
      await locator("#query").fill("SW-0008");
      const link=locator('#results a[href^="#ch91-"]').first();
      await link.click();
      await locator("#ch91").waitFor();
      await checkCount();
      await locator("#query").fill("SW-0008");
      await locator('#results a[href^="#ch91-"]').first().click();
      await locator("#ch91").waitFor();
      await checkCount();
      assert.deepEqual(errors,[]);
      console.log("PASS",version,width,total,"articles, current version, shortcuts, repeat search and local-only links");
      await page.close();
    }
  }finally{await browser.close()}
}
check().catch(err=>{console.error(err);process.exitCode=1});
