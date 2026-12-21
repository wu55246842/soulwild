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
  const flatten=e=>[e,...(e.children||[]).flatMap(flatten)];
  await els.book.click();
  const all=flatten(els.paper);
  const note=all.find(x=>x.className==="insight careNote");
  assert.ok(note);
  const text=flatten(note).map(x=>x.textContent).join(" ");
  assert.match(text,lang==="zh"?/会诊 #/:/Consult #/);
  assert.doesNotMatch(text,/undefined|NaN/);
  if(lang==="en")assert.doesNotMatch(text,/\p{Script=Han}/u);
  const options=all.filter(b=>b.className==="choice");
  assert.equal(options.length,2);
  assert.match(options[run("game.rescue.suggested")].textContent,/建议|Suggested/);
  assert.equal(options[mode].disabled,false);
  await options[mode].click();
  assert.deepEqual(commands,["Assist"]);
  assert.deepEqual(errors,[]);
  const review=run("game.voyage.rescues.at(-1)");
  assert.equal(review.treatment,mode);
  assert.ok(review.consultation);
  console.log(text);
}
play(process.argv[2],Number(process.argv[3])).catch(e=>{console.error(e);process.exitCode=1;});
