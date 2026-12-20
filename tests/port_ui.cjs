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

  const panel=()=>flatten(els.paper).find(x=>x.className==="fairBoard");
  const stops=()=>buttons().filter(x=>x.className?.startsWith("fairStop"));
  const commit=()=>buttons().filter(x=>x.className==="fairCommit");
  const text=()=>flatten(panel()).map(n=>n.textContent||"").join(" ");
  assert.equal(run("game.voyage.event"),25);
  assert.equal(stops().length,5);
  for(let port=0;port<5;port++){
    await tap(els.tabs.children[port%2]);
    await tap(stops()[port]);
    assert.equal(commit().length,2);
    const choice=port%2;
    yes=false;
    const before=run("JSON.stringify(game.voyage)");
    await tap(commit()[choice]);
    assert.equal(commands.filter(k=>k==="Fair").length,port);
    assert.equal(before,run("JSON.stringify(game.voyage)"));
    yes=true;
    await tap(commit()[choice]);
    assert.equal(commands.filter(k=>k==="Fair").length,port+1);
    assert.equal(confirms.at(-1),confirms.at(-2));
    assert.equal(commit().length,0);
    assert.equal(run("game.voyage.fair.invitations.length"),port+1);
    assert.equal(run("game.voyage.fair.invitations.at(-1).kind"),choice);
    assert.equal(run("game.voyage.fair.invitations.at(-1).port"),port);
    assert.match(text(),lang==="zh"?/支出/:/Spent/);
    const host=process.argv[3];
    assert.equal(run("game.agents[1].persona.name"),host);
    assert.ok(text().includes(" · "+host+" · #") && confirms.at(-1).includes(" · "+host+"\n"));
    if(lang==="en")assert.doesNotMatch((text()+confirms.at(-1)).replaceAll(" · "+host,""),/[\u4e00-\u9fff]/);
  }
  assert.equal(confirms.length,10);
  assert.match(text(),lang==="zh"?/五盏灯齐亮/:/Five lights/);
  assert.equal(run("game.fair.hometown"),3);
  assert.equal(run("game.cloud.stats.calls"),0);
  const service=()=>flatten(els.paper).find(x=>x.className==="serviceBoard");
  const assign=()=>buttons().filter(x=>x.className==="serviceChoice");
  const details=()=>flatten(service()).map(n=>n.textContent||"").join(" ");
  assert.ok(service());
  await tap(buttons().find(x=>x.className==="serviceToggle"));
  for (const [step,index] of [3,5,1,4,2,0,5,4].entries()){
    await tap(els.tabs.children[step%2]);
    const active=assign();
    assert.equal(active.length,6);
    assert.equal(active.filter(x=>x.disabled).length,1);
    const before=run("JSON.stringify(game.voyage)");
    const target=(index+1)%6;
    yes=false;
    await tap(active[target]);
    assert.equal(run("JSON.stringify(game.voyage)"),before);
    yes=true;
    await tap(assign()[target]);
    assert.equal(assign()[target].disabled,true);
    assert.equal(run("game.voyage.surplus.focus"),index===5?null:index);
    assert.equal(run("game.voyage.surplus.revision"),step+1);
    assert.equal(commands.filter(k=>k==="HarborService").length,step+1);
    assert.equal(confirms.at(-1),confirms.at(-2));
    assert.match(details(),lang==="zh"?/港务站/:/Harbor services/);
    if(lang==="en"){
       let txt=details();
       for(const person of run("game.agents.map(a=>a.persona.name)"))txt=txt.replaceAll(person,"");
       assert.doesNotMatch(txt+confirms.at(-1),/[\u4e00-\u9fff]/);
    }
  }
  assert.equal(confirms.length,26);
  assert.equal(run("game.voyage.guild.focus"),null);
  process.stdout.write(JSON.stringify({lang,host:process.argv[3],accepted:5,cancelled:5,receipts:5,hometown:3,assigned:8,assignmentCancellations:8}));
}
(async()=>{
  const response=await fetch(origin);
  assert.ok(response.ok);
  await play(process.argv[2],await response.text());
})().catch(err=>{console.error(err);process.exitCode=1});
