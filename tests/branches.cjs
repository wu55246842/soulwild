// Four independent paths from the exact same checkpoint, using the shipped engine.
const fs = require("node:fs"),
  path = require("node:path"),
  os = require("node:os"),
  assert = require("node:assert/strict"),
  { spawn } = require("node:child_process"),
  crypto = require("node:crypto");
const exe = path.resolve(
  process.argv[2] || "dist/Soulwild-0.8.5-preview/Engine.exe",
);
const dir = fs.mkdtempSync(path.join(os.tmpdir(), "sw-branch-"));
const base = "http://127.0.0.1:4388",
  sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const env = { ...process.env, SOULWILD_TEST_DIR: dir };
delete env.OPENROUTER_API_KEY;
const digest = (bytes) =>
  crypto.createHash("sha256").update(bytes).digest("hex");
const report = { engine: digest(fs.readFileSync(exe)), seed: 741, paths: [] };
let child;
async function get() {
  return (
    await fetch(base + "/state", { signal: AbortSignal.timeout(5000) })
  ).json();
}
async function send(v) {
  const response = await fetch(base + "/command", {
    method: "POST",
    headers: { Origin: base, "Content-Type": "application/json" },
    body: JSON.stringify(v),
    signal: AbortSignal.timeout(5000),
  });
  assert.equal(response.status, 200, v.action + " rejected");
  const result = await response.json();
  assert.equal(result.saved, true);
}
async function boot() {
  assert.ok(
    !(await fetch(base).then(
      () => true,
      () => false,
    )),
  );
  child = spawn(exe, ["--test-world", "--fast"], {
    env,
    windowsHide: true,
    stdio: ["ignore", "ignore", "inherit"],
  });
  child.done = new Promise((resolve) => child.once("exit", resolve));
  for (let i = 0; i < 100; i++) {
    await sleep(50);
    if (child.exitCode !== null) break;
    if (
      await get().then(
        () => true,
        () => false,
      )
    )
      return;
  }
  throw Error("startup failed");
}
async function stop() {
  await send({ action: "Quit" });
  assert.equal(await child.done, 0);
}
async function waitFor(event) {
  for (let i = 0; i < 400; i++) {
    const g = await get();
    assert.equal(g.cloud.stats.calls, 0);
    if (g.voyage.event === event && (g.voyage.waiting || event === 25)) {
      assert.equal(g.speed, 0);
      return g;
    }
    await sleep(25);
  }
  throw Error("deadline E" + event);
}
async function decide(e, choice) {
  let g = await waitFor(e),
    v = g.voyage;
  const key = { revision: v.revision, instance: v.id };
  if ([17, 23].includes(e)) {
    let c = v.encounters.at(-1);
    while (!c.cleared && !c.retreat) {
      await send({
        action: "Respond",
        ...key,
        round: c.plays.length,
        play: c.pattern[c.plays.length],
      });
      g = await get();
      c = g.voyage.encounters.at(-1);
    }
  }
  if (!g.options[choice].enabled) {
    await send({ action: "Borrow", ...key, choice });
  }
  await send({ action: "Decide", ...key, command: "branch-" + e, choice });
  if (e === 1) await send({ action: "Speed", value: 8 });
}
(async () => {
  await boot();
  await send({
    action: "Begin",
    slot: 1,
    seed: 741,
    auto: false,
    difficulty: 1,
  });
  for (let e = 1; e < 7; e++) await decide(e, 0);
  await waitFor(7);
  await stop();
  const slot = path.join(dir, "check.slot1.json"),
    checkpoint = fs.readFileSync(slot);
  report.checkpoint = digest(checkpoint);
  for (let branch = 0; branch < 4; branch++) {
    fs.writeFileSync(slot, checkpoint);
    await boot();
    await send({ action: "Load", slot: 1, backup: 0 });
    const before = await waitFor(7);
    const forecast = before.options[branch].crossing;
    assert.equal(forecast.deadline,before.voyage.opened+90);
    await decide(7, branch);
    const incoming = await waitFor(8),
      f = incoming.voyage.fleet;
    for(const key of ["eta","on_time","winner","scores","yielded"])
      assert.deepEqual(forecast[key],f[key],key);
    assert.equal(incoming.voyage.people[1].favor[2], Number(branch===2));
    assert.deepEqual(
      f.on_time,
      [
        [true, false],
        [false, true],
        [true, false],
        [true, true],
      ][branch],
    );
    assert.equal(f.yielded, branch === 2);
    assert.deepEqual(f.delivered, [true, true]);
    assert.equal(incoming.voyage.boats, branch === 3 ? 0 : 1);
    fs.copyFileSync(slot, path.join(dir, "branch-" + branch + ".json"));
    const followups = [];
    for (let e = 8; e <= 23; e++) {
      const g = await waitFor(e);
      if (e >= 9 && e <= 12)
        followups.push({
          event: e,
          clinic: g.voyage.ports[1].clinic,
          route: g.voyage.ports[0].route,
          patientCount: g.voyage.ports[1].patients,
          debt: g.voyage.debt,
          boats: g.voyage.boats,
          favor: g.voyage.people[1].favor[2],
        });
      await decide(e, 0);
    }
    const end = branch % 3;
    await decide(24, end);
    const final = await waitFor(25);
    assert.equal(final.voyage.ending, end);
    await stop();
    const stored = fs.readFileSync(slot);
    fs.writeFileSync(path.join(dir, "ending-" + branch + ".json"), stored);
    report.paths.push({
      branch,
      forecast,
      arrival: f.on_time,
      depart: f.depart,
      eta: f.eta,
      followups,
      ending: end,
      tick: final.tick,
      world: digest(stored),
      calls: final.cloud.stats.calls,
    });
    console.log("PASS E07 branch", branch, "ending", end, "tick", final.tick);
  }
  fs.writeFileSync(
    process.env.SOULWILD_BRANCH_REPORT||"knowledge_base/preview-branches.json",
    JSON.stringify(report, null, 2) + "\n",
  );
  console.log("Raw test checkpoints", dir);
})().catch((e) => {
  console.error(e);
  if (child && child.exitCode === null) child.kill();
  process.exitCode = 1;
});
