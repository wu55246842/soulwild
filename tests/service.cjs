// Isolated, real Windows process, no account or network credentials.
const { spawn } = require("node:child_process"),
  fs = require("node:fs"),
  os = require("node:os"),
  path = require("node:path"),
  assert = require("node:assert/strict");
const exe = path.resolve(
  process.argv[2] || "target/preview/release/soulwild.exe",
);
const root = fs.mkdtempSync(path.join(os.tmpdir(), "soulwild-service-"));
const base = "http://127.0.0.1:4388";
const delay = (ms) => new Promise((r) => setTimeout(r, ms));
async function get(endpoint = "/state") {
  return (await fetch(base + endpoint)).json();
}
async function send(payload, expected = 200) {
  const res = await fetch(base + "/command", {
    method: "POST",
    headers: { Origin: base, "Content-Type": "application/json" },
    body: JSON.stringify(payload),
  });
  assert.equal(res.status, expected, payload.action);
  return expected === 200 ? res.json() : null;
}
let proc;
async function start() {
  assert.equal(
    await fetch(base).then(
      () => true,
      () => false,
    ),
    false,
    "test port already in use",
  );
  const env = { ...process.env, SOULWILD_TEST_DIR: root };
  delete env.OPENROUTER_API_KEY;
  proc = spawn(exe, ["--test-world", "--fast"], {
    windowsHide: true,
    env,
    stdio: "inherit",
  });
  for (let i = 0; i < 80; i++) {
    await delay(100);
    if (
      fs.existsSync(path.join(root, "check.json")) &&
      (await fetch(base).then(
        (r) => r.ok,
        () => false,
      ))
    )
      return;
    if (proc.exitCode !== null) break;
  }
  throw Error("isolated startup failed");
}
async function stop() {
  const exit = new Promise((r) => proc.once("exit", r));
  assert.equal((await send({ action: "Quit" })).saved, true);
  assert.equal(await exit, 0);
}
(async () => {
  await start();
  const html = await (await fetch(base)).text();
  assert.ok(
    html.includes("Counting the lights") && !html.includes("/* VOYAGE */"),
  );
  new (require("node:vm").Script)(
    html.split("<script>")[1].split("</script>")[0],
  );
  await send({ action: "Speed", value: 0 });
  for (const slot of [1, 2, 3]) {
    const begin = {
      action: "Begin",
      expeditions: true,
      slot,
      seed: 741,
      auto: false,
      difficulty: slot - 1,
    };
    await send(begin);
    await send(begin, 400);
    const g = await get();
    assert.equal(g.slot, slot);
    assert.equal(g.speed, 0);
    assert.ok(!g.cloud.active);
    const instance = g.voyage.id;
    assert.ok(g.voyage.harbors);
    if (slot === 2) {
      const order = { action: "Priority", instance, port: 2, day: 0 };
      await send({ ...order, day: 1 }, 400);
      await send({ ...order, port: 0 }, 400);
      await send({ ...order, instance: "old" }, 400);
      await send(order);
      await send(order, 400);
      await send({ ...order, port: 3 }, 400);
      assert.equal((await get()).voyage.harbors.priority, 2);
    }
    const trade = {
      action: "Trade",
      port: 0,
      good: 0,
      person: 0,
      order: 0,
      quote: 2,
      instance,
    };
    await send({ ...trade, quote: 1 }, 400);
    await send(trade);
    await send(trade, 400);
    const first = {
      action: "Decide",
      instance,
      revision: 0,
      choice: slot % 2,
      command: "test-1",
    };
    const [one, two] = await Promise.all([send(first), send(first)]);
    assert.deepEqual(one.receipt, two.receipt);
    await send({ ...first, choice: 2, command: "test-2" }, 400);
    await send({ action: "Speed", value: 8 });
    let current = await get();
    for (let i = 0; i < 90 && !current.voyage.waiting; i++) {
      await delay(100);
      current = await get();
    }
    assert.equal(current.tick, 95);
    assert.equal(current.speed, 0);
    assert.equal(current.voyage.history.length, 1);
    await send({ action: "Speed", value: 8 }, 400);
  }
  const slots = await get("/slots");
  assert.ok(slots.every((s) => s.world));
  await stop();
  const broken = path.join(root, "check.slot2.json");
  fs.writeFileSync(broken, "{");
  await start();
  await send({ action: "Load", slot: 2, backup: 0 }, 400);
  await send({ action: "Load", slot: 2, backup: 1 });
  assert.equal((await get()).voyage.history.length, 1);
  assert.ok(fs.readdirSync(root).some((n) => n.includes("preserved-")));
  await send({ action: "Load", slot: 1, backup: 0 });
  assert.equal((await get()).tick, 95);
  const before = await get();
  await send(
    {
      action: "Decide",
      instance: before.voyage.id,
      revision: 1,
      choice: 0,
      command: "auto-7",
    },
    400,
  );
  const plan = {
    action: "Build",
    instance: before.voyage.id,
    port: 1,
    kind: 0,
    revision: 0,
  };
  await send(plan);
  await send(plan, 400);
  await send({ ...plan, kind: 4, revision: 1 });
  await send({ ...plan, kind: 4, revision: 1 }, 400);
  const ban = {
    action: "Ban",
    kind: 0,
    index: 0,
    enabled: true,
    revision: before.agents[0].revision,
    generation: before.generation,
  };
  await send(ban);
  await send(ban, 400);
  assert.equal((await get()).bans[0][0], true);
  const letter = {
    action: "Letter",
    id: 4,
    choice: 0,
    instance: before.voyage.id,
  };
  await send(letter);
  await send(letter, 400);
  const dispatch = {
    action: "Dispatch",
    instance: before.voyage.id,
    port: 0,
    agent: 0,
    serial: 0,
  };
  await send(dispatch);
  await send(dispatch, 400);
  const recall = { action: "Recall", instance: before.voyage.id, serial: 1 };
  await send(recall);
  await send(recall, 400);
  assert.deepEqual((await get()).voyage.ledger, before.voyage.ledger);
  const audit = [];
  for (let event = 2; event <= 24; event++) {
    let s = await get();
    if (s.watch) {
      const id = s.watch.id;
      assert.equal(s.speed, 0);
      const key = { action: "Direct", instance: s.voyage.id, id, turn: 0 };
      await send({ action: "Speed", value: 8 }, 400);
      await send({ ...key, order: 14 }, 400);
      await send({ ...key, order: 255 }, 400);
      await send({ ...key, order: 25, id: id + 1 }, 400);
      await send({ ...key, order: 25, instance: "old" }, 400);
      const plan = s.watch.plans[s.watch.leader];
      const route = { ...key, order: 27 + s.watch.leader };
      await send(route);
      await send(route, 400);
      s = await get();
      assert.equal(s.watch, null);
      assert.deepEqual(s.voyage.alerts[id].moves, plan.path);
      assert.equal(s.voyage.alerts[id].secured, plan.flags);
    }
    if ([9, 16, 23].includes(event)) {
      const incident = event - 1;
      for (let attempt = 0; attempt < 1100 && s.rescue; attempt++) {
        const r = s.voyage.rescues.at(-1);
        assert.equal(r.event, incident);
        assert.ok(s.saved);
        if (r.stage === "Signal" || r.stage === "Triage") {
          assert.equal(s.speed, 0);
          const key = {
            action: "Assist",
            instance: s.voyage.id,
            event: incident,
            stage: r.stage,
          };
          let choice;
          if (r.stage === "Signal") {
            assert.equal(s.rescue.offered.length, 2);
            await send({ ...key, choice: r.scout }, 400);
            await send({ action: "Speed", value: 8 }, 400);
            choice =
              incident === 8 ? 1 : incident === 15 ? 3 : s.rescue.suggested;
          } else {
            assert.equal(s.agents[r.scout].pos, s.agents[r.helper].pos);
            choice = incident === 8 || !s.rescue.medicine ? 1 : 0;
          }
          if (r.stage === "Signal" && choice < 3) {
            await send({ ...key, choice, term: "wrong" }, 400);
            key.term = s.rescue.offered.find((o) => o.agent === choice).term;
          }
          await send({ ...key, choice });
          await send({ ...key, choice }, 400);
        }
        await delay(25);
        s = await get();
      }
      const r = s.voyage.rescues.at(-1);
      assert.equal(r.stage, "Done");
      if (incident === 8)
        assert.ok(r.repaid && r.helper === 1 && r.treatment === 1);
      if (incident === 15) assert.ok(r.bill > 0 && r.helper == null);
    }
    if (s.field) {
      const { id } = s.field.mission;
      const key = { instance: s.voyage.id, id };
      assert.equal(s.speed, 0);
      assert.equal(s.field.estimates.length, 3);
      await send({ action: "Speed", value: 8 }, 400);
      await send({ action: "Report", ...key, answer: 0 }, 400);
      const scout = {
        action: "Scout",
        ...key,
        agent: id % 3,
        detour: id % 2 === 1,
      };
      await send(scout);
      await send(scout, 400);
      s = await get();
      for (let n = 0; n < 450 && s.field.mission.arrived == null; n++) {
        await delay(25);
        s = await get();
      }
      assert.equal(s.speed, 0);
      assert.equal(s.tick, s.field.mission.arrived);
      assert.equal(s.field.mission.via != null, scout.detour);
      assert.equal(
        s.agents[scout.agent].pos,
        s.sites.find((site) => site.name === s.field.destination).pos,
      );
      const report = { action: "Report", ...key, answer: id % 2 };
      await send(report);
      await send(report, 400);
      s = await get();
    }
    for (let i = 0; i < 200 && !s.voyage.waiting; i++) {
      await delay(25);
      s = await get();
    }
    assert.equal(s.voyage.event, event);
    assert.equal(s.voyage.waiting, true);
    assert.equal(s.cloud.stats.calls, 0);
    let v = s.voyage;
    if ([17, 23].includes(event)) {
      let challenge = v.encounters.at(-1);
      assert.equal(challenge.event, event);
      for (let i = 0; !challenge.cleared && i < 4; i++) {
        await send({
          action: "Respond",
          instance: v.id,
          revision: v.revision,
          round: i,
          play: challenge.pattern[i],
        });
        s = await get();
        challenge = s.voyage.encounters.at(-1);
      }
      assert.ok(challenge.cleared);
    }
    const choice = event === 7 ? 2 : 0;
    if (!s.options[choice].enabled) {
      await send({
        action: "Borrow",
        instance: v.id,
        revision: v.revision,
        choice,
      });
    }
    const decision = {
      action: "Decide",
      instance: v.id,
      revision: v.revision,
      choice,
      command: "qa-" + event,
    };
    const response = await send(decision);
    assert.equal(response.receipt.event, event);
    audit.push(response.receipt);
    // The game restores 8x itself until the next pause. A blocking survey
    // rejects attempts to override it.
    if (
      event !== 24 &&
      ![2, 3, 4, 9, 10, 12, 13, 14, 18, 19, 20].includes(event)
    )
      await send({ action: "Speed", value: 8 });
  }
  const complete = await get();
  assert.equal(complete.voyage.ending, 0);
  assert.equal(complete.voyage.history.length, 24);
  assert.equal(complete.voyage.journal.missions.length, 6);
  assert.equal(complete.voyage.rescues.length, 3);
  assert.equal(complete.voyage.alerts.length, 5);
  assert.ok(complete.voyage.journal.missions.every((m) => m.closed != null));
  assert.equal(complete.threads.filter((t) => t.opened).length, 6);
  assert.ok(complete.voyage.fleet.yielded);
  assert.equal(complete.voyage.people[1].favor[2], 0);
  const inherit = { action: "Inherit", instance: complete.voyage.id };
  await send(inherit);
  await send(inherit, 400);
  const next = await get();
  assert.equal(next.voyage.legacy.ending, 0);
  assert.equal(next.voyage.history.length, 0);
  assert.deepEqual(next.voyage.rescues, []);
  assert.deepEqual(next.voyage.alerts, []);
  assert.equal(next.voyage.ledger.wood, 8);
  assert.ok(fs.readdirSync(root).some((n) => n.includes("season-")));
  const report = {
    engine: require("node:crypto")
      .createHash("sha256")
      .update(fs.readFileSync(exe))
      .digest("hex"),
    seed: 741,
    mode: "offline-accelerated-http",
    calls: complete.cloud.stats.calls,
    tick: complete.tick,
    history: complete.voyage.history,
    surveys: complete.voyage.journal.missions,
    rescues: complete.voyage.rescues,
    boards: complete.voyage.alerts,
    ending: complete.voyage.ending,
    encounters: complete.voyage.encounters,
    fleet: complete.voyage.fleet,
    legacy: next.voyage.legacy,
  };
  if (process.env.SOULWILD_QA_REPORT)
    fs.writeFileSync(
      process.env.SOULWILD_QA_REPORT,
      JSON.stringify(report, null, 2),
    );
  console.log(
    "PASS offline HTTP story",
    complete.tick,
    "steps",
    audit.length + 1,
    "events, challenges, legacy, no billing",
  );
  await stop();
  console.log(
    "PASS real HTTP, compiled UI, 3 slots, stale quote, duplicate order, concurrent decision, 8x pause, restart, corruption recovery",
  );
})().catch((e) => {
  console.error(e);
  if (proc && proc.exitCode === null) proc.kill();
  process.exitCode = 1;
});
