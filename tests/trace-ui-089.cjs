// Replay control logic and coordinate checks without a browser.
const fs = require("node:fs"),
  vm = require("node:vm"),
  assert = require("node:assert/strict");
const src = fs
  .readFileSync("knowledge_base/routes-089.html", "utf8")
  .split("<script>")[1]
  .split("</script>")[0];
const elements = {};
let timer;
let draws = 0;
const ctx = new Proxy(
  {},
  {
    get(_, key) {
      return (...args) => {
        if (key === "fillRect") draws++;
        if (["moveTo", "lineTo", "arc", "fillRect"].includes(key)) {
          assert.ok(
            args[0] >= 0 && args[0] < 896 && args[1] >= 0 && args[1] < 640,
          );
        }
      };
    },
  },
);
const node = () => ({
  children: [],
  value: 95,
  append(n) {
    this.children.push(n);
  },
  replaceChildren() {
    this.children = [];
  },
  get firstChild() {
    return this.children[0];
  },
  setAttribute(k, v) {
    this[k] = v;
  },
  getContext() {
    return ctx;
  },
});
const doc = {
  getElementById: (k) => (elements[k] ??= node()),
  createElement: node,
};
const context = vm.createContext({
  document: doc,
  setInterval: (fn) => {
    timer = fn;
    return 1;
  },
  clearInterval: () => {
    timer = null;
  },
});
vm.runInContext(src, context);
assert.equal(elements.hash.textContent,"d7910dec");
const buttons = elements.choose.children;
assert.equal(buttons.length, 6);
const result = () => elements.result.children.map((n) => n.textContent);
const outcomes = [];
for (const b of buttons) {
  b.onclick();
  assert.equal(b["aria-pressed"], "true");
  outcomes.push(result().slice(1, 3));
  elements.play.onclick();
  assert.equal(elements.step.value, 0);
  timer();
  elements.play.onclick();
  assert.equal(timer, null);
  elements.step.value = 94;
  elements.step.oninput();
  elements.play.onclick();
  timer();
  assert.equal(timer, null);
  assert.equal(elements.step.value, 95);
  assert.equal(elements.num.textContent, "第 95 / 95 步");
}
assert.match(outcomes[1].join(" "), /金币 19.*生命 48.*狩猎 4/);
assert.match(outcomes[3].join(" "), /金币 12.*生命 100.*狩猎 0/);
assert.deepEqual(outcomes[4], outcomes[5]);
assert.ok(draws > 200000);
console.log(
  "PASS six traces, projected route, map bounds, pause, scrub, stop and bilingual comparison",
);
