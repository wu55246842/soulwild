// Source-level UI tests with in-memory data. No browser or HTTP connection.
const fs = require("node:fs");
const assert = require("node:assert/strict");
const vm = require("node:vm");
const path = require("node:path");
const html = fs.readFileSync(path.join(__dirname, "../ui/index.html"), "utf8");
const script = html.split("<script>")[1].split("</script>")[0];
const noop = () => {};
let frames = 0;
function element() {
  return {
    children: [],
    classList: { toggle: noop },
    style: { setProperty: noop },
    append(...children) {
      this.children.push(...children);
    },
    get lastChild() {
      return this.children.at(-1);
    },
    replaceChildren(...children) {
      this.children = children;
    },
    showModal() {
      this.open = true;
    },
    close() {
      this.open = false;
    },
    getContext() {
      return {
        canvas: this,
        fillRect() {
          frames++;
        },
        beginPath: noop,
        arc: noop,
        fill: noop,
        stroke: noop,
        createRadialGradient() {
          return { addColorStop: noop };
        },
        fillText: noop,
        measureText: () => ({ width: 50 }),
        moveTo: noop,
        lineTo: noop,
        drawImage: noop,
        strokeRect: noop,
        roundRect: noop,
        ellipse: noop,
        setLineDash: noop,
      };
    },
    clientWidth: 1024,
    clientHeight: 720,
  };
}
const els = Object.fromEntries(
  [...html.matchAll(/ id="([^"]+)"/g)].map((m) => [m[1], element()]),
);
const nav = [0, 1, 3, 8].map((speed) => ({ ...element(), dataset: { speed } }));
const samples = Array.from({ length: 4 }, element);
const doc = {
  getElementById: (id) => els[id],
  createElement: element,
  querySelectorAll: (q) => (q === "nav button" ? nav : samples),
};
const map = {
  w: 112,
  h: 80,
  seed: 741,
  tiles: Array.from({ length: 8960 }, (_, i) => i % 6),
};
const game = {
  cloud: {
    active: false,
    limit: 900,
    stats: { calls: 0, input: 0, output: 0, failures: 0, success: 0 },
  },
  since: 0,
  progress: Array.from({ length: 3 }, () => ({
    actions: 1,
    last: 30,
    max_gap: 30,
    kinds: { ruin: 1 },
  })),
  tick: 200,
  speed: 1,
  seed: 741,
  storm: true,
  saved: true,
  sites: "village tower ruin food ore wood wolf herb fish"
    .split(" ")
    .map((kind, i) => ({
      kind,
      name: kind,
      level: 0,
      ready: i === 1 ? 500 : 0,
      pos: 4420 + i,
    })),
  agents: ["甲", "乙", "丙"].map((name, i) => ({
    persona: { name, soul: "好奇", prompt: "探索" },
    pos: 4423 + i,
    visited: [],
    log: [],
    mind: { aim: "探险", nature: "好奇" },
    bag: {},
    hp: 100,
    energy: 90,
    path: [4424],
    dest: 2,
  })),
};
const posted = [];
const context = vm.createContext({
  document: doc,
  confirm: () => true,
  requestAnimationFrame: noop,
  setInterval: noop,
  clearInterval: noop,
  performance,
  console: {
    error(e) {
      throw e;
    },
  },
  async fetch(url, opts) {
    if (opts) posted.push(JSON.parse(opts.body));
    return { ok: true, json: async () => (url === "/map" ? map : game) };
  },
});
(async () => {
  vm.runInContext(script, context);
  await new Promise((resolve) => setImmediate(resolve));
  vm.runInContext("render(1200)", context);
  assert.ok(frames > 80000);
  assert.equal(els.party.children.length, 3);
  els.party.children[1].onclick();
  els.edit.onclick();
  assert.equal(els.name.value, "乙");
  samples[1].onclick();
  assert.match(els.prompt.value, /灯塔/);
  await els.form.onsubmit({ preventDefault: noop });
  assert.equal(posted[0].index, 1);
  assert.equal(posted[0].persona.prompt, els.prompt.value);
  assert.equal(els.editor.open, false);
  await nav[3].onclick();
  assert.equal(posted[1].value, 8);
  els.watch.onclick();
  assert.equal(els.activity.children.length, 3);
  assert.match(els.usage.textContent, /API 未启用/);
  els.apiKey.value = "placeholder-test";
  els.limit.value = "80";
  await els.cloudForm.onsubmit({ preventDefault: noop });
  assert.equal(els.apiKey.value, "");
  assert.equal(posted[2].action, "Connect");
  assert.equal(posted[2].limit, 80);
  game.cloud.active = true;
  game.cloud.stats.input = 1000;
  vm.runInContext("show()", context);
  assert.match(els.usage.textContent, /0\.00015/);
  assert.ok(els.cloudForm.hidden);
  await els.disconnect.onclick();
  assert.equal(posted[3].action, "Disconnect");
  els.returnGame.onclick();
  await vm.runInContext('command({action:"Quit"})', context);
  assert.equal(els.bye.open, true);
  console.log(
    "PASS drawing, selection, edit, preset, speed, monitoring, API controls, exit",
  );
})().catch((err) => {
  console.error(err);
  process.exitCode = 1;
});
