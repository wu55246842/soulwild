const assert=require("node:assert/strict");
const {chromium}=require(process.env.SW_PLAYWRIGHT||"../target/guide-browser/node_modules/playwright-core");
async function main(){
  const browser=await chromium.launch({channel:"msedge",headless:true,args:["--mute-audio","--disable-gpu","--renderer-process-limit=1"]});
  try{
    for(const lang of ["zh","en"]){
      const page=await browser.newPage();
      const errors=[];
      page.setDefaultTimeout(8000);
      page.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
      await page.addInitScript(l=>localStorage.setItem("sw.lang",l),lang);
      await page.goto("http://127.0.0.1:4388/");
      await page.waitForFunction(()=>game?.voyage?.living?.villages?.society);
      const check=async name=>{
        const panel=page.locator("#journal");
        const overflow=await panel.evaluate(el=>[el.scrollWidth,el.clientWidth]);
        assert.ok(overflow[0]<=overflow[1]+1,[name,lang,...overflow].join(" "));
        const txt=await panel.innerText();
        assert.doesNotMatch(txt,/undefined|NaN|\[object Object\]/);
      };
      for(const [width,height] of [[1280,800],[960,640]]){
        await page.setViewportSize({width,height});
        for(const size of [0,1,2]){
          await page.evaluate(n=>{keep("font",String(n));appearance();closeDeck();document.activeElement?.blur()},size);
          await page.keyboard.press("g");
          await page.locator(".learnSteps").waitFor();
          await check("guide");
          await page.locator(".learnHide").click();
          await page.locator(".learnReset").click();
          await page.locator(".learnLink").nth(2).click();
          await page.locator(".worldModes").waitFor();
          await check("council");
          await page.evaluate(()=>showDeck(4));
          await page.locator(".titleHarbor").waitFor();
          await check("menu");
          if(size===0)await page.screenshot({path:"target/rc-title-"+lang+"-"+width+".png"});
          const schema=await page.evaluate(()=>game.saveFormat);
          assert.ok(Number.isInteger(schema));
          assert.ok((await page.locator("#paper").innerText()).includes((lang==="zh"?"格式 ":"format ")+schema));
          await page.locator(".titlePlay").last().click();
          await page.locator(".startPresets").waitFor();
          const name=page.locator("#crew-name");
          await name.fill("River");
          for(const [n,settings] of [[0,[0,0,0]],[1,[1,1,0]],[2,[1,1,1]],[3,[1,2,0]]]){
            await page.locator(".startPlan").nth(n).click();
            assert.equal(await name.inputValue(),"River");
            const values=await page.locator(".crewOptions select").evaluateAll(nodes=>nodes.map(n=>Number(n.value)));
            assert.deepEqual(values.slice(0,3),settings);
            assert.equal(values[3],0);
            const clipped=await page.locator(".crewOptions select:visible").evaluateAll(fields=>{
              const ctx=document.createElement("canvas").getContext("2d");
              return fields.flatMap(field=>{
                const css=getComputedStyle(field);
                ctx.font=css.fontSize+" "+css.fontFamily;
                const width=field.clientWidth-parseFloat(css.paddingLeft)-parseFloat(css.paddingRight)-22;
                return [...field.options].map(o=>o.text).filter(t=>ctx.measureText(t).width>width);
              });
            });
            assert.deepEqual(clipped,[]);
            if(n===2){
              const rule=page.locator(".startRules"),letters=page.locator(".crewOptions select").nth(3);
              assert.match(await rule.innerText(),/私信仍由你处理|You handle letters/);
              await letters.selectOption("1");
              assert.match(await rule.innerText(),/已授权旅人签约、动用公款雇人|Travelers may pledge, hire with shared gold/);
            }else assert.doesNotMatch(await page.locator(".startRules").innerText(),/已授权旅人|Travelers may pledge/);
            await check("world creation "+n);
          }
          await page.locator(".rollSeed").click();
          assert.ok(Number.isInteger(Number(await page.locator("#crew-seed").inputValue())));
          await page.locator(".reviewCrew").focus();
          await page.keyboard.press("Enter");
          assert.ok(await page.locator(".departure .primary").evaluate(el=>document.activeElement===el));
          await page.locator(".backToSlots").click();
          await page.locator(".titleHarbor").waitFor();
          assert.deepEqual(errors,[]);
          console.log("PASS",lang,width,height,["100%","125%","150%"][size]);
        }
      }
      await page.close();
    }
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
