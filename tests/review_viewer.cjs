const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function check(url){
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--mute-audio","--disable-gpu","--renderer-process-limit=1"]});
  const page=await browser.newPage({viewport:{width:1280,height:800}}),failures=[];
  page.on("pageerror",err=>failures.push(err.message));
  page.on("request",r=>{if(!r.url().startsWith("file:"))failures.push("unexpected request")});
  page.setDefaultTimeout(9000);
  const loc=s=>page.locator(s);
  try{
    await page.goto(url);
    const tab=n=>loc("nav button").nth(n).click();
    const health=async()=>{
      assert.equal(await loc("#error").innerText(),"");
      assert.deepEqual(failures,[]);
      assert.equal(await page.evaluate(()=>document.body.scrollWidth>innerWidth),false);
    };
    for(let n=0;n<3;n++){
      await tab(n);
      await page.waitForFunction(()=>document.querySelector("video")?.duration>0);
      assert.equal(await loc("aside div button").count(),24);
      await page.evaluate(n=>{
        const video=document.querySelector("video");
        if(Math.abs(video.duration-data.routes[n].seconds)>.2)throw Error("duration");
        document.querySelectorAll("aside div button").forEach((b,i)=>{
          b.click();
          if(Math.abs(video.currentTime-data.routes[n].marks[i].at)>.05)throw Error("bookmark");
        });
      },n);
      await loc("aside>button").click();
      await page.waitForFunction(()=>!document.querySelector("video").seeking&&document.querySelector("section p").textContent.includes("结局"));
      await health();
    }
    await tab(3);
    await page.waitForFunction(()=>[...document.querySelectorAll("video")].filter(v=>v.duration>0).length===2);
    await health();
    await tab(4);
    await page.evaluate(async()=>{
      const lists=[...document.querySelectorAll("select")];
      for(let i=0;i<24;i++){
        lists[0].selectedIndex=Math.floor(i/12);
        lists[1].selectedIndex=Math.floor(i%12/3);
        lists[2].selectedIndex=i%3;
        for(let n=0;n<5;n++){
          lists[3].selectedIndex=n;lists[3].dispatchEvent(new Event("change"));
          const img=document.querySelector("main img");
          await img.decode();
          if(!img.src.endsWith(data.shots[i][n])||img.naturalWidth+"×"+img.naturalHeight!==lists[1].value)throw Error("image dimensions");
        }
      }
    });
    await loc("main img").click();
    assert.equal(await loc("dialog[open]").count(),1);
    await page.keyboard.press("Escape");
    await health();
    await tab(5);
    assert.equal(await loc("main b").count(),11);
    await page.setViewportSize({width:390,height:844});
    for(const i of [0,3,4,5]){await tab(i);await health()}
  }finally{await browser.close()}
}
check(process.argv[2]).catch(e=>{console.error(e);process.exitCode=1});
