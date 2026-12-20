// Use the game's own handlers and a DOM stub. No window, fonts, WebView or rendering.
const vm=require("node:vm"),assert=require("node:assert/strict"),crypto=require("node:crypto");
const origin="http://127.0.0.1:4388";
async function play(lang, html) {
  const js = html.split("<script>")[1].split("</script>")[0];
  let yes=false;
  const confirms=[];
  const { noop, els, doc, nav, frames } = require("./dom.cjs")(html);
  const errors = [],
    commands = [];
  const ctx = vm.createContext({
    document: doc,
    confirm: message => { confirms.push(message);return yes; },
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
  const flatten = (el) =>
    el?.children ? [el, ...el.children.flatMap(flatten)] : [];
  const buttons = () => flatten(els.paper).filter((x) => x.tag === "button");
  const choices = () => buttons().filter((b) => b.className === "choice");
  const tap = async (b) => {
    assert.ok(
      b && !b.disabled && b.onclick,
      "No enabled button at " +
        run("game?.voyage?.event") +
        " / " +
        buttons()
          .map((x) => x.textContent)
          .join(","),
    );
    await b.onclick();
    assert.deepEqual(errors, []);
  };
  run(js);
  await run("poll()");
  await tap(els.book);

  await tap(buttons().find(b=>b.className==="serviceToggle"));
  const root=flatten(els.paper).find(x=>x.className==="serviceBoard");
  const rows=flatten(root).filter(x=>x.className==="serviceRow");
  assert.equal(rows.length,3);
  const receipt=run("game.voyage.surplus.recent[0]");
  let line=flatten(rows[2]).map(n=>n.textContent||"").join(" ");
  assert.ok(line.includes("#"+receipt.tick));
  assert.match(line,lang==="zh"?/急救站/:/First aid/);
  assert.ok(line.includes((lang==="zh"?"接诊 ":"Treated ")+receipt.treated));
  assert.ok(line.includes((lang==="zh"?"引航 ":"Pilot ")+(receipt.pilot?24:0)));
  assert.ok(line.includes((lang==="zh"?"入库 ":"Stocked ")+receipt.stocked));
  if(lang==="en"){
    for (const n of run("game.agents.map(a=>a.persona.name)")) line=line.replaceAll(n,"");
    assert.doesNotMatch(line,/[\u4e00-\u9fff]/);
  }
  process.stdout.write(JSON.stringify({lang,review:true}));
}
(async()=>{
  const response=await fetch(origin);
  assert.ok(response.ok);
  await play(process.argv[2],await response.text());
})().catch(err=>{console.error(err);process.exitCode=1});
