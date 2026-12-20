// Exercise the desktop process contract with a private local app data folder.
const fs = require("node:fs"),
  path = require("node:path"),
  os = require("node:os"),
  assert = require("node:assert/strict"),
  { spawn } = require("node:child_process");
const exe = path.resolve(
  process.argv[2] || "dist/Soulwild-0.8.5-preview/Engine.exe",
);
const data = fs.mkdtempSync(path.join(os.tmpdir(), "sw-desktop-"));
const env = { ...process.env, LOCALAPPDATA: data };
delete env.OPENROUTER_API_KEY;
const url = "http://127.0.0.1:4390",
  world = path.join(data, "Soulwild", "saves", "world.json");
const delay = (ms) => new Promise((r) => setTimeout(r, ms));
let p;
async function start() {
  const child = spawn(exe, ["--desktop"], {
    env,
    windowsHide: true,
    stdio: ["pipe", "pipe", "inherit"],
  });
  child.output = "";
  child.stdout.on("data", (d) => (child.output += d));
  child.finished = new Promise((resolve) => child.once("exit", resolve));
  for (let i = 0; i < 150; i++) {
    await delay(50);
    if (
      child.exitCode !== null ||
      child.output.includes("Soulwild " + url + "/")
    )
      return child;
  }
  child.kill();
  throw Error("Startup timeout");
}
async function send(payload) {
  const res = await fetch(url + "/command", {
    method: "POST",
    headers: { Origin: url, "Content-Type": "application/json" },
    body: JSON.stringify(payload),
  });
  assert.equal(res.status, 200);
  assert.ok((await res.json()).saved);
}
async function finish() {
  p.stdin.end();
  await Promise.race([p.finished, delay(2000)]);
  assert.equal(p.exitCode, 0);
}
(async () => {
  assert.equal(
    await fetch(url).then(
      () => true,
      () => false,
    ),
    false,
    "desktop port already in use",
  );
  p = await start();
  assert.equal(p.exitCode, null);
  assert.ok(fs.existsSync(world));
  const state = await (await fetch(url + "/state")).json();
  assert.equal(state.desktop, true);
  assert.equal(state.speed, 0);
  assert.equal(state.cloud.active, false);
  const duplicate = await start();
  assert.equal(duplicate.exitCode, 0);
  assert.match(duplicate.output, /Port in use/);
  await send({
    action: "Begin",
    slot: 1,
    auto: false,
    difficulty: 1,
    seed: 741,
  });
  await send({
    action: "Decide",
    instance: (await (await fetch(url + "/state")).json()).voyage.id,
    revision: 0,
    command: "test",
    choice: 1,
  });
  await finish();
  assert.ok(
    fs.existsSync(path.join(data, "Soulwild", "saves", "world.slot1.json")),
  );
  p = await start();
  await send({ action: "Load", slot: 1, backup: 0 });
  const s = await (await fetch(url + "/state")).json();
  assert.equal(s.voyage.history.length, 1);
  await send({ action: "Quit" });
  await finish();
  console.log(
    "PASS desktop engine, per-user path, second instance rejected, launcher pipe loss, restart, graceful exit",
  );
})().catch((e) => {
  if (p && p.exitCode === null) p.kill();
  console.error(e);
  process.exitCode = 1;
});
