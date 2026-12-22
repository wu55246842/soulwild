// Source-level UI tests with in-memory data. No browser or HTTP connection.
const fs = require("node:fs");
const assert = require("node:assert/strict");
const vm = require("node:vm");
const path = require("node:path");
const html = fs.readFileSync(path.join(__dirname, "../ui/index.html"), "utf8");
const script = ["story", "locale", "voyage"].reduce(
  (s, k) =>
    s.replace("/* " + k.toUpperCase() + " */", () =>
      fs.readFileSync(path.join(__dirname, "../ui/" + k + ".js"), "utf8"),
    ),
  html.split("<script>")[1].split("</script>")[0],
);
const { noop, els, doc, nav, samples, frames, events } =
  require("./dom.cjs")(html);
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
  setTimeout,
  clearTimeout,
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
  assert.ok(frames() > 80000);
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
  els.apiKey.value = "sk-placeholder-test";
  els.limit.value = "80";
  await els.cloudForm.onsubmit({ preventDefault: noop });
  assert.equal(els.apiKey.value, "");
  assert.equal(posted[2].action, "Connect");
  assert.equal(posted[2].limit, 80);
  game.cloud.active = true;
  game.cloud.stats.input = 1000;
  vm.runInContext("show()", context);
  assert.match(els.usage.textContent, /0\.00015/);
  game.cloud.router = true;
  game.cloud.budget = 0.05;
  game.cloud.stats.usd = 0.00007693;
  vm.runInContext("show()", context);
  assert.match(els.usage.textContent, /DeepSeek V4 Flash/);
  assert.match(els.usage.textContent, /0\.00007693/);
  assert.ok(!els.usage.textContent.includes("¥"));
  assert.ok(els.cloudForm.hidden);
  game.cloud.pending = true;
  vm.runInContext("show()", context);
  assert.match(els.usage.textContent, /一笔请求等待费用回报/);
  game.cloud.pending = false;
  game.cloud.exhausted = true;
  game.cloud.stats.unpriced = 1;
  vm.runInContext("show()", context);
  assert.match(els.usage.textContent, /费用未知，已暂停请求/);
  game.cloud.stats.unpriced = 0;
  game.cloud.exhausted = false;
  const plan = {
    applied: 1,
    stale: 0,
    invalid: 0,
    overridden: 0,
    interrupted: 0,
    redirected: 0,
    first_actions: 1,
    followed: 1,
    role_tasks: 1,
    staged: 3, dispatched:1, dropped:1, assisted:1,
    next:{aim:"助人",island:2,when:"herb"},
    helper:{id:4,island:1},
    last: {
      before: 1,
      after: 1,
      proposed: "助人",
      accepted: "助人",
      reason: "near",
      status: "arrived",
      first: 1,
      actual: 2,
      delay: 5,
      elapsed: 105,
    },
  };
  context.observed = {
    sites: [
      { kind: "village", island: 1, id: 1, name: "云岬港" },
      { kind: "village", island: 2, id: 2, name: "松针湾" },
    ],
  };
  context.track = plan;
  vm.runInContext("originalSites=game.sites;game.sites=observed.sites",context);
  for (const lang of [false, true]) {
    const lines = vm.runInContext(
      "en=" +
        lang +
        ";planningReport(observed,track).map(x=>x.textContent).join(' ')",
      context,
    );
    assert.match(
      lines,
      lang ? /First action Cloud Cape · \+5 steps/ : /实际首站 云岬港 · \+5 步/,
    );
    assert.match(
      lines,
      lang
        ? /On target island · Pine Bay · \+105 steps/
        : /抵达目标岛 · 松针湾 · \+105 步/,
    );
    assert.match(lines,lang?/Second leg · Issued 1\/3/:/二段计划 · 已下达 1\/3/);
    assert.match(lines,lang?/Haitang → Cloud Cape/:/海棠 → 云岬港/);
    if (lang) assert.doesNotMatch(lines, /[\u4e00-\u9fff]|undefined/);
  }
  vm.runInContext("en=false;game.sites=originalSites", context);
  await els.disconnect.onclick();
  assert.equal(posted[3].action, "Disconnect");
  els.returnGame.onclick();
  game.voyage = {
    id: "scenario",
    event: 1,
    revision: 0,
    waiting: true,
    auto: false,
    opened: 0,
    due: 0,
    history: [],
    ledger: { food: 5, wood: 5, ore: 5, herb: 5, gold: 40 },
    ports: Array.from({ length: 5 }, () => ({
      stock: [30, 16, 12, 10, 3],
      route: true,
      patients: 0,
      trust: 0,
    })),
    people: game.agents.map(() => ({
      trust: [0, 0, 0],
      favor: [0, 0, 0],
      xp: 0,
      facts: [],
      armor: 0,
      lamp: 0,
      rope: 0,
    })),
    contracts: {
      current: null,
      serial: 0,
      past: [],
      completed: Array(5).fill(0),
    },
    encounters: [],
    debt: 0,
    heir: 0,
    ending: 0,
    supplies: 0,
  };
  game.bans = game.agents.map(() => [false, false, true, false]);
  game.recipes = Array.from({ length: 4 }, () => ({
    cost: { herb: 1 },
    duration: 45,
  }));
  game.voyage.works = game.voyage.ports.map(() => ({
    buildings: [null, null, null, null],
    output: [0, 0, 0, 0],
    active: null,
    revision: 0,
  }));
  game.offers = game.voyage.ports.map(() => ({
    available: true,
    open: true,
    reward: 6,
  }));
  game.threads = Array.from({ length: 6 }, (_, i) => ({
    opened: true,
    source: i + 1,
    callback: i + 10,
    agent: i % 3,
    origin: 0,
    outcome: 1,
    answer: null,
  }));
  game.prices = game.voyage.ports.map(() => [2, 3, 4, 6, 20]);
  game.sites[0].island = 1;
  for (let i = 2; i <= 5; i++) game.sites.push({ ...game.sites[0], island: i });
  game.options = [
    { cost: {}, enabled: true },
    { cost: {}, enabled: true },
  ];
  vm.runInContext("show()", context);
  assert.equal(els.journal.open, true);
  const v = game.voyage;
  for (const lang of [false, true]) {
    vm.runInContext("en=" + lang, context);
    for (let e = 1; e <= 25; e++) {
      v.event = e;
      if (e > 7) v.fleet = { winner: 0, on_time: [true, false], yielded: true };
      const count = e === 7 ? 4 : e === 24 ? 3 : 2;
      game.options = Array.from({ length: count }, () => ({
        cost: {},
        enabled: true,
      }));
      vm.runInContext("tab=0;draw()", context);
      if (e <= 24)
        assert.equal(
          els.paper.children.filter((b) => b.className === "choice").length,
          count,
        );
      if (e <= 24)
        v.history.push({
          event: e,
          choice: 0,
          tick: e,
          witnesses: [1, 2],
          cost: {},
        });
      if (e === 17 || e === 23) {
        v.encounters = [
          {
            event: e,
            pattern: [0, 1, 2, 1],
            plays: [],
            progress: 0,
            required: 2,
          },
        ];
        vm.runInContext("draw()", context);
        assert.equal(
          els.paper.children.filter((b) => b.className === "choice").length,
          4,
        );
        v.encounters = [];
      }
    }
    for (const t of [1, 2, 3, 5])
      vm.runInContext("tab=" + t + ";draw()", context);
    const threads = game.threads;
    game.advice = [0, 0, 2, 0, 0, 0];
    v.pledges = {
      delegate: false,
      version: 0,
      mandate_revision: 0,
      entries: threads.map(() => ({})),
    };
    game.threads = threads.map((t, i) => ({
      ...t,
      opened: i === 2,
      port: 1,
      fee: 6,
      state: "open",
      returnEvent: 19,
    }));
    v.ledger.herb = 1;
    v.ports[0].route = false;
    v.ports[1].stock[2] = 0;
    vm.runInContext("tab=2;draw()", context);
    const flat = (e) => [e, ...(e.children || []).flatMap(flat)];
    const paper = () => flat(els.paper);
    assert.match(
      paper()
        .map((e) => e.textContent)
        .join(" "),
      lang ? /both herbs/ : /两株药/,
    );
    await paper()
      .find((e) => e.className === "supplyCompare")
      .onclick();
    const links = paper().filter((e) => e.className?.includes("supplyPort"));
    assert.equal(links.length, 5);
    assert.equal(links[4].disabled, true);
    assert.equal(vm.runInContext("port", context), 2);
    assert.match(links[3].textContent, /7/);
    await links[3].onclick();
    assert.equal(vm.runInContext("port", context), 0);
    assert.ok(
      paper().some(
        (e) => e.id === "marketGood2" && e.className.includes("shopping"),
      ),
    );
    await paper()
      .find((e) => e.className === "supplyReturn")
      .onclick();
    assert.equal(vm.runInContext("tab", context), 2);
    game.threads = threads;
    v.ledger.herb = 5;
    v.ports[0].route = true;
    v.ports[1].stock[2] = 12;
    delete v.pledges;
    vm.runInContext("setup(1)", context);
    v.event = 3;
    v.waiting = false;
    for (let id = 0; id < 6; id++) {
      const mission = { id, agent: null, deadline: 300, arrived: null };
      game.field = {
        mission,
        suggested: 0,
        detour: false,
        answer: 1,
        destination: "松针湾",
        waypoint: "失落花园",
        estimates: game.agents.map((_, i) => ({
          free: i !== 1,
          direct: 25,
          detour: 120,
        })),
      };
      vm.runInContext("tab=0;draw();journalUpdate()", context);
      assert.equal(
        els.paper.children.filter((c) => c.className === "goods").length,
        3,
      );
      assert.equal(nav[3].disabled, true);
      mission.agent = 0;
      vm.runInContext("draw();journalUpdate();routes()", context);
      assert.equal(nav[3].disabled, false);
      mission.arrived = 310;
      vm.runInContext("draw();journalUpdate()", context);
      assert.equal(
        els.paper.children.filter((c) => c.className === "choice").length,
        2,
      );
      assert.equal(nav[3].disabled, true);
    }
    game.field = null;
    v.rescues = [
      {
        event: 8,
        stage: "Signal",
        scout: 0,
        helper: null,
        deadline: 225,
        injury: 30,
      },
    ];
    game.rescue = {
      site: "松针湾",
      village: "苇风镇",
      suggested: 2,
      offered: [
        { agent: 1, term: "belief", enabled: false, eta: 220 },
        { agent: 2, term: "favor", enabled: true, eta: 240 },
      ],
    };
    vm.runInContext("tab=0;draw();journalUpdate();routes()", context);
    const rescueOptions = els.paper.children.filter(
      (b) => b.className === "choice",
    );
    assert.deepEqual(
      rescueOptions.map((b) => b.disabled),
      [true, false, false],
    );
    assert.match(rescueOptions[1].textContent, /迟到|late risk/);
    assert.ok(nav[3].disabled);
    v.rescues[0].stage = "Triage";
    v.rescues[0].helper = 2;
    game.rescue.offered = [];
    game.rescue.medicine = false;
    vm.runInContext("draw();journalUpdate();render(2250)", context);
    assert.deepEqual(
      els.paper.children
        .filter((b) => b.className === "choice")
        .map((b) => b.disabled),
      [true, false],
    );
    game.rescue = null;
    v.rescues = [];
    v.waiting = true;
    v.history = [];
  }
  vm.runInContext("closeDeck()", context);
  const key = (key, editing = false) =>
    events.keydown({
      key,
      preventDefault: noop,
      target: { closest: () => editing },
    });
  const evaluate = (q) => vm.runInContext(q, context);
  evaluate(
    "selected=0;setFollow(true);game.voyage.event=1;game.voyage.waiting=false;game.voyage.ending=null",
  );
  key("ArrowRight", true);
  assert.equal(evaluate("selected"), 0);
  key("ArrowLeft");
  assert.equal(evaluate("selected"), 2);
  key("ArrowRight");
  assert.equal(evaluate("selected"), 0);
  key("m");
  assert.equal(evaluate("follow"), false);
  assert.ok(
    evaluate(
      "scale*map.w<=ctx.canvas.clientWidth&&scale*map.h<=ctx.canvas.clientHeight",
    ),
  );
  key("F");
  assert.equal(evaluate("follow"), true);
  const scale = evaluate("scale");
  key("+");
  assert.ok(evaluate("scale") > scale);
  key("-");
  assert.equal(evaluate("scale"), scale);
  const beforeKeys = posted.length;
  evaluate("game.voyage.waiting=true");
  key("8");
  assert.equal(posted.length, beforeKeys);
  key("H");
  assert.ok(els.journal.open);
  assert.equal(evaluate("tab"), 3);
  key("ArrowRight");
  assert.equal(evaluate("selected"), 0);
  evaluate("closeDeck()");
  els.edit.onclick();
  els.prompt.value = "unsaved";
  context.confirm = () => false;
  els.close.onclick();
  assert.ok(els.editor.open);
  let prevented = false;
  els.editor.oncancel({
    preventDefault() {
      prevented = true;
    },
  });
  assert.ok(prevented);
  context.confirm = () => true;
  els.close.onclick();
  assert.equal(els.editor.open, false);
  console.log(
    "PASS navigation shortcuts, modal and typing guards, unsaved edits, decision pause",
  );
  console.log(
    "PASS 24 scenes, both languages, three chapters, 2 challenges, ending, crew, log, market, settings",
  );
  for (const english of [false,true]) {
    evaluate(`en=${english}; game.slot=0; game.generation=44; tab=4; journal.showModal();
      slots=[{slot:1,world:{tick:34296,event:25},backups:[],interrupted:true,pending:{tick:34308,token:"t1"}}];draw()`);
    const button=els.paper.children.flatMap(x=>x.children)
      .find(x=>(english?/Recover interrupted save/:/找回中断进度/).test(x.textContent));
    assert.match(button.textContent,/34308/);
    const before=posted.length;
    context.confirm = msg=>{assert.match(msg,/34308/);return false;};
    await button.onclick();
    assert.equal(before,posted.length);
    context.confirm=()=>true;
    await button.onclick();
    assert.deepEqual(posted[before],{action:"ResumePending",generation:44,slot:1,token:"t1"});
  }
  console.log("PASS recovery offer, cancel and accept in both languages");
  for (const english of [false,true]) {
    evaluate(`en=${english}`);
    const notice=(dock,party)=>evaluate(`seasonNotice({living:{villages:{society:{mutual:{dock:${JSON.stringify(dock)}},era:{quest:{party:${party}}}}}}})`);
    const paid={held:[0,37,0],surveyed:[true,false,false]};
    assert.equal(evaluate("seasonNotice({})"),"");
    assert.equal(notice(null,false),"");
    assert.equal(notice({...paid,surveyed:[true,true,true]},false),"");
    assert.match(notice(paid,false),english?/37 gold/:/37 金/);
    assert.doesNotMatch(notice(paid,false),/two days|两天/);
    assert.match(notice(paid,true),english?/two days/:/两天/);
    assert.match(notice(null,true),english?/Used supplies/:/已用补给/);
  }
  console.log("PASS bilingual season handover, escrow and expedition warning");
  await vm.runInContext('command({action:"Quit"})', context);
  assert.equal(els.bye.open, true);
  console.log(
    "PASS drawing, selection, edit, preset, speed, monitoring, API controls, exit",
  );
})().catch((err) => {
  console.error(err);
  process.exitCode = 1;
});
