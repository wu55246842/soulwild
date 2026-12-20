// Offline 24-hour soak, isolated from both user and service-test saves.
const fs = require("node:fs"),
  path = require("node:path"),
  { spawn, execFileSync } = require("node:child_process"),
  assert = require("node:assert/strict"),
  crypto = require("node:crypto");
const exe = path.resolve(
  process.argv[2] || "target/preview/release/soulwild.exe",
);
const began = Date.now(),
  dir = path.resolve("target/endurance-" + began);
fs.mkdirSync(dir, { recursive: true });
const tacticsTest = process.argv.includes("--tactics-test");
const roundsTest = process.argv.includes("--rounds-test");
const promiseTest = tacticsTest || roundsTest || process.argv.includes("--promise-test");
const guild = promiseTest || process.argv.includes("--guild-test");
const plan = guild || process.argv.includes("--plan-test");
const quest = process.argv.includes("--quest-test");
const watch = guild || process.argv.includes("--watch-test");
const stock = watch || plan || process.argv.includes("--stock-test");
const rescue = stock || process.argv.includes("--rescue-test");
const supply = process.argv.includes("--supply-test");
const packaged =
  supply || quest || rescue || process.argv.includes("--package-test");
const root = tacticsTest ? "http://127.0.0.1:4389" : promiseTest
    ? "http://127.0.0.1:4399"
    : supply
      ? "http://127.0.0.1:4393"
      : quest
        ? "http://127.0.0.1:4396"
        : plan
          ? "http://127.0.0.1:4395"
          : stock
            ? "http://127.0.0.1:4394"
            : rescue
              ? "http://127.0.0.1:4393"
              : packaged
                ? "http://127.0.0.1:4392"
                : "http://127.0.0.1:4391",
  log = (v) =>
    fs.appendFileSync(
      path.join(dir, "samples.jsonl"),
      JSON.stringify({ time: new Date().toISOString(), ...v }) + "\n",
    );
const delay = (ms) => new Promise((r) => setTimeout(r, ms));
async function read() {
  return (
    await fetch(root + "/state", { signal: AbortSignal.timeout(8000) })
  ).json();
}
async function send(action, data = {}) {
  const res = await fetch(root + "/command", {
    method: "POST",
    signal: AbortSignal.timeout(8000),
    headers: { Origin: root, "Content-Type": "application/json" },
    body: JSON.stringify({ action, ...data }),
  });
  assert.equal(res.status, 200, action);
  assert.ok((await res.json()).saved);
}
let engine;
async function boot() {
  assert.equal(
    await fetch(root).then(
      () => true,
      () => false,
    ),
    false,
  );
  const env = { ...process.env, SOULWILD_TEST_DIR: dir };
  delete env.OPENROUTER_API_KEY;
  engine = spawn(
    exe,
    [
      "--test-world",
      ...(tacticsTest ? ["--preview"] : ["--soak"]),
      ...(tacticsTest ? [] : promiseTest
        ? ["--promise-test"]
        : supply
          ? ["--rescue-test"]
          : quest
            ? ["--quest-test"]
            : plan
              ? ["--plan-test"]
              : stock
                ? ["--stock-test"]
                : rescue
                  ? ["--rescue-test"]
                  : packaged
                    ? ["--package-test"]
                    : []),
    ],
    {
      windowsHide: true,
      env,
      stdio: "ignore",
    },
  );
  for (let i = 0; i < 100; i++) {
    await delay(100);
    if (engine.exitCode !== null) break;
    if (
      fs.existsSync(path.join(dir, "check.json")) &&
      (await read().then(
        () => true,
        () => false,
      ))
    )
      return;
  }
  throw Error("engine startup failed");
}
async function stop() {
  const exit = new Promise((r) => engine.once("exit", r));
  await send("Quit");
  assert.equal(await exit, 0);
}
(async () => {
  log({
    stage: "start",
    engine: crypto
      .createHash("sha256")
      .update(fs.readFileSync(exe))
      .digest("hex"),
  });
  await boot();
  await send("Begin", {
    slot: 1,
    seed: 741,
    auto: !roundsTest,
    difficulty: 1,
    expeditions: true,
    ...(promiseTest ? { delegate_letters: true, survey_priority: 1 } : {}),
  });
  if(roundsTest){
    const instance=(await read()).voyage.id;
    await send("Decide",{instance,revision:0,choice:1,command:"rounds-start"});
    await send("Speed",{value:8});
    for(let i=0;i<300;i++){
      const s=await read();
      if(s.rounds?.row.event===2&&s.speed===0)break;
      await delay(100);
    }
    for(const [turn,agent,port,kit] of [[0,1,1,2],[1,0,2,0]]){
      const s=await read();
      assert.equal(s.rounds.row.visits.length,turn);
      await send("Visit",{instance,event:2,generation:s.generation,turn,agent,port,kit});
    }
    const first=(await read()).voyage.rounds[0];
    assert.ok(first.visits[0].opened && first.visits.length===2);
    await send("Load",{slot:1,backup:0});
    assert.deepEqual((await read()).voyage.rounds[0],first);
    await send("Auto",{instance,value:true});
  }
  await send("Speed", { value: 8 });
  let last = -1;
  for (let i = 0; ; i++) {
    let g = await read();
    if (guild && g.voyage.event === 25 && g.voyage.guild.focus == null) {
      assert.equal(g.speed, 0);
      await send("Subscribe", {
        instance: g.voyage.id,
        revision: 0,
        day: Math.floor(g.tick / 360),
        choice: 1,
      });
      g = await read();
      assert.equal(g.voyage.guild.focus, 1);
    }
    assert.ok(
      g.saved && g.slot === 1 && !g.cloud.active && g.cloud.stats.calls === 0,
    );
    assert.ok(g.tick > last);
    if(roundsTest){
      assert.equal(g.voyage.rounds[0].visits.length,2);
      assert.ok(g.voyage.ports[1].clinic);
    }
    last = g.tick;
    if (supply || watch) {
      const h = g.voyage.harbors;
      assert.equal(
        h.shipped,
        h.staff.reduce((n, p) => n + p.received, 0) +
          h.sailings.reduce((n, b) => n + b.qty, 0),
      );
    }
    const memory = Number(
      execFileSync(
        "powershell.exe",
        [
          "-NoProfile",
          "-Command",
          "(Get-Process -Id " + engine.pid + ").PrivateMemorySize64",
        ],
        { windowsHide: true, encoding: "utf8" },
      ).trim(),
    );
    log({
      stage: "sample",
      step: i,
      pid: engine.pid,
      bytes: memory,
      cloudCalls: g.cloud.stats.calls,
      saved: g.saved,
      tick: g.tick,
      event: g.voyage.event,
      speed: g.speed,
      history: g.voyage.history.length,
      quests: g.voyage.callings?.map((c) => c.story.length),
      boards: g.voyage.alerts?.filter((r) => r.closed != null).length,
      guildDays: g.voyage.guild?.days,
      guildGold: g.voyage.guild?.funding[1],
      accepted: g.voyage.pledges?.entries.filter((r) => r.via_agent).length,
      kept: g.voyage.pledges?.entries.filter((r) => r.benefit != null).length,
      rescues: g.voyage.rescues?.filter((r) => r.stage === "Done").length,
      surveys: g.voyage.journal.missions.filter((m) => m.closed != null).length,
      jobs: g.voyage.jobs,
      ...(roundsTest?{clinic:g.voyage.ports[1].clinic,visits:g.voyage.rounds[0].visits.length}:{}),
      shipped: g.voyage.harbors?.shipped,
      food: g.voyage.harbors
        ? g.voyage.ports.map((p) => p.stock[0])
        : undefined,
    });
    if (Date.now() - began >= 86400000) {
      assert.equal(g.voyage.event, 25);
      assert.equal(g.voyage.journal.missions.length, 6);
      if (quest || supply || watch)
        assert.deepEqual(
          g.voyage.callings.map((c) => c.story.length),
          [3, 3, 3],
        );
      if (watch)
        assert.equal(g.voyage.alerts.filter((r) => r.closed != null).length, 5);
      if (guild)
        assert.ok(g.voyage.guild.days > 0 && g.voyage.guild.first === 1);
      if (promiseTest)
        assert.ok(
          g.voyage.pledges.entries.some(
            (r) => r.via_agent && r.benefit != null,
          ),
        );
      if (rescue || quest || supply)
        assert.ok(
          g.voyage.rescues.length === 3 &&
            g.voyage.rescues.every((r) => r.stage === "Done"),
        );
      break;
    }
    if (i % 12 === 11) {
      await send("Speed", { value: 0 });
      const frozen = (await read()).tick;
      await delay(1200);
      assert.equal((await read()).tick, frozen);
      if (!packaged && !supply) {
        await stop();
        await boot();
      }
      await send("Load", { slot: 1, backup: 0 });
      const loaded = await read();
      assert.equal(loaded.tick, frozen);
      assert.equal(loaded.speed, 0);
      assert.equal(loaded.saved, true);
      log({
        stage: "reloaded",
        step: i,
        pid: engine.pid,
        tick: frozen,
        calls: loaded.cloud.stats.calls,
      });
    }
    if (fs.existsSync(path.join(dir, "stop-requested"))) {
      await stop();
      log({ stage: "superseded" });
      return;
    }
    await send("Speed", { value: i < 2 ? 8 : [1, 3, 8, 1][i % 4] });
    await delay(
      Math.min(
        i < 3 ? 60000 : 300000,
        Math.max(3000, began + 86400000 - Date.now()),
      ),
    );
  }
  if (promiseTest) {
    await send("Speed", { value: 0 });
    const final = await read();
    assert.equal(final.voyage.event, 25);
    await stop();
    await boot();
    await send("Load", { slot: 1, backup: 0 });
    const restored = await read();
    assert.equal(restored.speed, 0);
    assert.equal(restored.tick, final.tick);
    assert.deepEqual(restored.voyage, final.voyage);
    assert.equal(restored.cloud.stats.calls, 0);
    log({
      stage: "cold-reload",
      tick: restored.tick,
      events: restored.voyage.history.length,
      matched: true,
      calls: 0,
    });
  }
  await stop();
  log({ stage: "pass" });
})().catch((e) => {
  log({ stage: "failure", error: String(e) });
  if (engine && engine.exitCode === null) engine.kill();
  process.exitCode = 1;
});
