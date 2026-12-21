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
  assert.ok(!els.feelings.hidden);
  assert.match(els.feelTitle.textContent, lang==="en" ? /^Mood/ : /^心绪/);
  assert.ok(els.feelHistory.children.length>0);
  const labels=["pressureLabel","safetyLabel","feelTitle","feelDetail","restInfo","restCost","restNow"]
    .map(k=>els[k].textContent).concat(els.feelHistory.children.flatMap(x=>x.children.map(y=>y.textContent))).join(" ");
  assert.doesNotMatch(labels,/undefined|NaN/);
  if(lang==="en")assert.doesNotMatch(labels,/\p{Script=Han}/u);
  if(mode==="choose"){
    assert.ok(!els.restNow.disabled);
    const oldClick=els.restNow.onclick;
    run("selected=1");
    await oldClick();
    assert.deepEqual(commands,[]);
    run("selected=0");
    await Promise.all([els.restNow.click(),els.restNow.click()]);
    assert.deepEqual(commands,["Rest"]);
    assert.deepEqual(errors, []);
  }
  if(mode!=="initial"){
    assert.ok(els.restNow.disabled);
    assert.match(els.restInfo.textContent,/18/);
    assert.match(els.restInfo.textContent,lang==="en"?/Resume/:/恢复/);
  }
  console.log(lang,mode,els.feelTitle.textContent,els.restNow.textContent);
}
(async()=>{
  for(const lang of ["zh","en"])await play(lang,process.argv[2]==="reload"?"reload":lang==="zh"?"initial":"choose");
})().catch(e=>{console.error(e);process.exitCode=1;});
