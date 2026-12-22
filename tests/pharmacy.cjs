// Drive the embedded UI handlers against a paused, isolated test engine.
const fs=require("node:fs"), assert=require("node:assert/strict"), vm=require("node:vm"),
  crypto=require("node:crypto"), origin="http://127.0.0.1:4388";
const html = fs.readFileSync("ui/index.html", "utf8");
const js = ["story", "locale", "voyage"].reduce(
  (s, k) =>
    s.replace("/* " + k.toUpperCase() + " */", () =>
      fs.readFileSync("ui/" + k + ".js", "utf8"),
    ),
  html.split("<script>")[1].split("</script>")[0],
);
async function play(lang, mode) {
  if(["approve","decline","relay","storm","shore","recovery","review","transit","reinforce","launch","queues","cave","living","village","society"].includes(mode)){
    const response=await fetch(origin+"/",{signal:AbortSignal.timeout(5000)});
    assert.ok(response.ok);
    const script=(await response.text()).split("<script>")[1].split("</script>")[0];
    assert.ok(js===script,"Rebuild the engine before checking the embedded interface.");
  }
  const { noop, els, doc, nav, frames } = require("./dom.cjs")(html);
  const errors = [],
    commands = [];
  const ctx = vm.createContext({
    document: doc,
    confirm: () => true,
    crypto,
    performance,
    setTimeout,
    clearTimeout,
    requestAnimationFrame: noop,
    setInterval: noop,
    clearInterval: noop,
    localStorage: { getItem: (k) => (k === "sw.lang" ? lang : null) },
    console: { error: (e) => errors.push(String(e)) },
    async fetch(endpoint, opts) {
      assert.ok(["/state", "/command", "/slots", "/map", "/cave-study"].includes(endpoint));
      if (opts && endpoint==="/command") commands.push(JSON.parse(opts.body).action);
      const response = await fetch(origin + endpoint, {
        ...opts,
        headers: { ...opts?.headers, Origin: origin },
        signal: AbortSignal.timeout(5000),
      });
      if (!response.ok)
        errors.push([endpoint, response.status, commands.at(-1)]);
      return response;
    },
  });
  const run = (s) => vm.runInContext(s, ctx);
  run(js);
  await run("poll()");
  assert.deepEqual(errors, []);
  if(mode==="society"){
    await require("./society.cjs")({lang,branch:process.argv[4],els,run,commands,errors,ctx,frames});
    return;
  }
  if(mode==="village"){
    await require("./village.cjs")({lang,branch:process.argv[4],els,run,commands,errors,ctx,frames});
    return;
  }
  if(mode==="living"){
    await require("./living.cjs")({lang,branch:process.argv[4],els,run,commands,errors,ctx});
    return;
  }
  if(mode==="cave"){
    await require("./cave.cjs")({lang,branch:process.argv[4],els,run,commands,errors,ctx});
    return;
  }
  if(mode==="recovery"||mode==="review"){
    await els.book.click();
    if(mode==="review")await els.tabs.children[2].click();
    const flat=e=>[e,...(e.children||[]).flatMap(flat)];
    const find=cls=>flat(els.paper).filter(e=>e.className===cls);
    const content=()=>{
      const panel=find("recoveryPanel")[0];
      assert.ok(panel);
      const text=flat(panel).map(e=>e.textContent).join(" ");
      assert.match(text,lang==="zh"?/灾后重建/:/Storm recovery/);
      assert.doesNotMatch(text,/undefined|NaN/);
      if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
      return text;
    };
    content();
    if(mode==="review"){
      assert.match(content(),/三次班次已结算|All three shifts settled/);
      for(const d of run("game.voyage.recovery.days")){
        assert.ok(content().includes("#"+d.tick));
        if(d.arrival!=null&&d.amount)assert.ok(content().includes("#"+d.eta));
      }
      assert.deepEqual(commands,[]);
    }else{
      const work=process.argv[4];
      const review=()=>find("reviewRecovery").find(e=>e.dataset.work===work);
      assert.equal(find("reviewRecovery").length,2);
      assert.ok(!review().disabled,content());
      await review().click();
      await find("cancelRecovery")[0].click();
      assert.equal(find("startRecovery").length,0);
      assert.deepEqual(commands,[]);
      await review().click();
      const commit=find("startRecovery")[0];
      await Promise.all([commit.click(),commit.click()]);
      assert.deepEqual(commands,["Recovery"]);
      assert.match(content(),/公账已付|Paid from shared stores/);
      assert.equal(find("reviewRecovery").length,0);
    }
    assert.deepEqual(errors,[]);
    console.log("PASS",mode,lang);
    return;
  }
  if(mode==="storm"||mode==="shore"){
    await els.book.click();
    const flat=e=>[e,...(e.children||[]).flatMap(flat)];
    const all=cls=>flat(els.paper).filter(e=>e.className===cls);
    const content=e=>flat(e).map(n=>n.textContent).join(" ");
    if(mode==="storm"){
      const voices=run("game.crossingTalk.storm.voices");
      assert.equal(all("dockVoice").length,3);
      const previews=[...all("guidePreview"),...all("dockPreview")];
      assert.equal(previews.length,3);
      const routes=flat(els.paper).filter(e=>e.className?.startsWith("routePick"));
      for(const [i,b] of previews.entries()){
        await b.click();
        assert.equal(routes[voices[i].plan].className,"routePick current");
      }
      for(const [i,b] of routes.entries()){
        await b.click();
        const missed=run("game.options["+i+"].crossing.on_time").filter(t=>!t).length;
        assert.equal(all("shorePreview").length,missed);
        for(const row of all("shorePreview")){
          assert.doesNotMatch(content(row),/undefined|NaN/);
          if(lang==="en")assert.doesNotMatch(content(row),/\p{Script=Han}/u);
        }
      }
      assert.deepEqual(commands,[]);
      const choice=all("choice")[Number(process.argv[4])];
      assert.ok(choice&&!choice.disabled);
      await choice.click();
      assert.deepEqual(commands,["Decide"]);
    }else{
      const receipt=all("stormReceipt")[0];
      assert.ok(receipt);
      const text=content(receipt);
      assert.match(text,lang==="zh"?/风暴航次/:/Storm sailing/);
      assert.doesNotMatch(text,/undefined|NaN/);
      if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
      const used=run("game.voyage.storm_log.result.used");
      if(used[0])assert.match(text,/消耗当地草药|Used 1 local herb/);
      if(used[1])assert.match(text,/临时浮标|Marker until/);
      assert.deepEqual(commands,[]);
    }
    assert.deepEqual(errors,[]);
    console.log("PASS",mode,lang);
    return;
  }
  const relief=mode==="approve"||mode==="decline";
  if(mode==="launch"){
    assert.equal(els.clinicLink.hidden,false);
    await els.clinicLink.click();
  }else if(relief||mode==="relay"){
    assert.equal(els.appealLink.hidden,false);
    await els.appealLink.click();
  }else{
    await els.book.click();
    await els.tabs.children[1].click();
  }
  const flat=e=>[e,...(e.children||[]).flatMap(flat)];
  const board=()=>flat(els.paper).find(e=>e.className==="pharmacy");
  const content=()=>flat(board()).map(e=>e.textContent).join(" ");
  assert.match(content(),lang==="zh"?/五港药船/:/Herb ferry/);
  if(!relief&&mode!=="relay"&&mode!=="queues")assert.match(content(),/早班|Dawn/);
  assert.doesNotMatch(content(),/undefined|NaN/);
  if(lang==="en")assert.doesNotMatch(content(),/\p{Script=Han}/u);
  if(mode==="queues"){
    const notes=flat(board()).filter(e=>e.className==="queueNote");
    assert.equal(notes.length,5);
    for(const note of notes)assert.match(note.textContent,lang==="zh"?/仍需照护 1 · 本港药量/:/Uncovered 1 · Stock meets/);
    assert.deepEqual(commands,[]);
  }else if(mode==="launch"){
    const hire=flat(board()).find(e=>e.className==="hireLaunch");
    const quote=run("game.pharmacy.charter");
    assert.ok(hire&&!hire.disabled);
    assert.ok(content().includes("#"+quote.original+" → #"+quote.eta));
    ctx.confirm=()=>false;
    await hire.click();
    assert.deepEqual(commands,[]);
    ctx.confirm=()=>true;
    await Promise.all([hire.click(),hire.click()]);
    assert.deepEqual(commands,["Charter"]);
    assert.ok(content().includes((lang==="zh"?"接诊快艇 ":"Clinic launch ")+quote.fee+(lang==="zh"?" 金":" gold")));
    assert.ok(!flat(board()).find(e=>e.className==="hireLaunch"));
    assert.doesNotMatch(content(),/undefined|NaN/);
  }else if(mode==="transit"){
    const section=flat(board()).find(e=>e.className==="clinicTransit");
    assert.ok(section);
    const text=flat(section).map(e=>e.textContent).join(" ");
    const hint=run("game.pharmacy.coordination");
    assert.ok(text.includes("#"+hint.eta));
    const patients=run("game.voyage.ports[game.pharmacy.coordination.port].patients");
    assert.ok(text.includes((lang==="zh"?"预计救治 ":"Est. treated ")+(patients-hint.queue)));
    assert.ok(text.includes((lang==="zh"?"预计入库 ":"Est. stored ")+(hint.qty-patients+hint.queue)));
    assert.match(text,lang==="zh"?/巡诊在途/:/Clinic en route/);
    assert.ok(text.includes((lang==="zh"?"剩余候诊 ":"Still waiting ")+hint.queue));
    assert.deepEqual(commands,[]);
  }else if(mode==="relay"){
    const section=flat(board()).find(e=>e.className==="relay");
    assert.ok(section);
    const text=flat(section).map(e=>e.textContent).join(" ");
    assert.match(text,lang==="zh"?/港口传闻/:/Harbor messages/);
    assert.match(text,lang==="zh"?/当时信任/:/Trust at the time/);
    assert.match(text,lang==="zh"?/消息延迟/:/Delay/);
    const inbox=run("game.voyage.harbors.relay.inbox");
    for(const m of inbox.filter(Boolean)){
      assert.ok(text.includes("#"+m.read));
      assert.ok(text.includes("#"+m.note.tick));
      if(m.check)assert.match(text,new RegExp((lang==="zh"?"信任":"Trust")+" \\+"+m.check.delta));
    }
    assert.deepEqual(commands,[]);
  }else if(relief){
    assert.match(content(),/亲见|observed/);
    const button=flat(board()).find(e=>e.className===mode+"Relief"&&e.dataset.agent===process.argv[4]);
    assert.ok(button,content());
    await Promise.all([button.click(),button.click()]);
    assert.deepEqual(commands,["Pharmacy"]);
    assert.match(content(),mode==="approve"?/药船已出发|Ferry dispatched/:/暂缓自动派船至|Auto dispatch deferred/);
    if(lang==="en")assert.doesNotMatch(content(),/\p{Script=Han}/u);
  }else if(mode==="dispatch"||mode==="reinforce"){
    const port=mode==="dispatch"?"4":String(run("game.pharmacy.coordination.port"));
    const btn=flat(board()).find(e=>e.className==="sendHerbs"&&e.dataset.port===port);
    assert.ok(btn,content());
    await Promise.all([btn.click(),btn.click()]);
    assert.deepEqual(commands,["Pharmacy"]);
    assert.match(content(),/在途|in transit/);
  }else if(mode==="auto"){
    const toggle=()=>flat(board()).find(e=>e.className==="herbAuto");
    await toggle().click();
    assert.equal(run("game.pharmacy.automatic"),true);
    await toggle().click();
    assert.equal(run("game.pharmacy.automatic"),false);
    assert.deepEqual(commands,["Pharmacy","Pharmacy"]);
    assert.match(content(),/在途|in transit/);
  }else {
    assert.match(content(),/手动到港|Manual delivery/);
    assert.deepEqual(commands,[]);
  }
  assert.deepEqual(errors,[]);
  console.log("PASS",mode,lang);
}
play(process.argv[2],process.argv[3]).catch(e=>{console.error(e);process.exitCode=1;});
