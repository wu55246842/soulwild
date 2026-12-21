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
  if(mode==="approve"||mode==="decline"||mode==="relay"){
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
      assert.ok(["/state", "/command", "/slots", "/map"].includes(endpoint));
      if (opts) commands.push(JSON.parse(opts.body).action);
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
  const relief=mode==="approve"||mode==="decline";
  if(relief||mode==="relay"){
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
  if(!relief&&mode!=="relay")assert.match(content(),/早班|Dawn/);
  assert.doesNotMatch(content(),/undefined|NaN/);
  if(lang==="en")assert.doesNotMatch(content(),/\p{Script=Han}/u);
  if(mode==="relay"){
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
  }else if(mode==="dispatch"){
    const btn=flat(board()).find(e=>e.className==="sendHerbs"&&e.dataset.port==="4");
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
