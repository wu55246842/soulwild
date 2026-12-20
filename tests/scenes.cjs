// Rasterize the isolated pixel-art functions. This does not emulate WebView layout.
const vm = require("node:vm"),
  fs = require("node:fs"),
  path = require("node:path"),
  crypto = require("node:crypto"),
  assert = require("node:assert/strict"),
  zlib = require("node:zlib");
const root = path.resolve(__dirname, ".."),
  html = fs.readFileSync(path.join(root, "ui/index.html"), "utf8"),
  js = fs.readFileSync(path.join(root, "ui/voyage.js"), "utf8");
const slice = (s, a, b) => {
  assert(s.indexOf(a) >= 0 && s.indexOf(a) < s.indexOf(b));
  return s.slice(s.indexOf(a), s.indexOf(b));
};
const script =
  html.match(/const colors = \[[^\]]+\]/)[0] +
  ";" +
  slice(html, "function rect(", "function landscape(") +
  slice(js, "function banner(", "const tabs =");
const sha = (b) => crypto.createHash("sha256").update(b).digest("hex");
function frame(event, ending = 0) {
  const rgb = Buffer.alloc(322 * 64 * 3),
    game = {
      voyage: { ending, heir: ending, fleet: { delivered: [true, true] } },
    };
  const ctx = {
    fillRect(x, y, w, h) {
      assert.ok([x, y, w, h].every(Number.isFinite));
      const c = Buffer.from(this.fillStyle.slice(1), "hex");
      assert([3, 4].includes(c.length));
      const a = (c[3] ?? 255) / 255;
      for (let j = Math.max(0, y); j < Math.min(64, y + h); j++)
        for (let i = Math.max(0, x); i < Math.min(322, x + w); i++)
          for (let ch = 0; ch < 3; ch++) {
            const p = 3 * (j * 322 + i) + ch;
            rgb[p] = Math.round(rgb[p] * (1 - a) + c[ch] * a);
          }
    },
  };
  const canvas = { getContext: () => ctx },
    page = {
      append(c) {
        assert.equal(c.width, 322);
        assert.equal(c.height, 64);
      },
    };
  vm.runInNewContext(script + ";banner(" + event + ");", {
    game,
    page,
    node: () => canvas,
  });
  return rgb;
}
const list = Array.from({ length: 27 }, (_, i) =>
  frame(Math.min(i + 1, 25), Math.max(0, i - 24)),
);
const frames = list.map(sha);
assert.equal(new Set(frames).size, 27);
assert.equal(sha(frame(7)), frames[6]);
const output = { frames, width: 322, height: 64, ui: sha(js), map: sha(html) };
if (
  !process.argv.includes("--record") &&
  fs.existsSync(path.join(root, "knowledge_base/preview-scenes.json"))
)
  assert.deepEqual(
    JSON.parse(
      fs.readFileSync(path.join(root, "knowledge_base/preview-scenes.json")),
    ),
    output,
  );
if (process.argv.includes("--record"))
  fs.writeFileSync(
    path.join(root, "knowledge_base/preview-scenes.json"),
    JSON.stringify(output, null, 2) + "\n",
  );
if (process.argv.includes("--sheet")) {
  const be = (n) => {
    const b = Buffer.alloc(4);
    b.writeUInt32BE(n >>> 0);
    return b;
  };
  const chunk = (name, data) => {
    const buf = Buffer.concat([Buffer.from(name), data]);
    let crc = -1;
    for (const byte of buf) {
      crc ^= byte;
      for (let j = 0; j < 8; j++) crc = (crc >>> 1) ^ ((crc & 1) * 0xedb88320);
    }
    return Buffer.concat([be(data.length), buf, be(~crc)]);
  };
  const w = 3 * 326,
    h = 9 * 68,
    pixels = Buffer.alloc(h * (w * 3 + 1));
  list.forEach((b, i) => {
    for (let y = 0; y < 64; y++)
      b.copy(
        pixels,
        (Math.floor(i / 3) * 68 + y + 2) * (w * 3 + 1) +
          1 +
          ((i % 3) * 326 + 2) * 3,
        y * 966,
        (y + 1) * 966,
      );
  });
  const png = Buffer.concat([
    Buffer.from("89504e470d0a1a0a", "hex"),
    chunk("IHDR", Buffer.concat([be(w), be(h), Buffer.from([8, 2, 0, 0, 0])])),
    chunk("IDAT", zlib.deflateSync(pixels)),
    chunk("IEND", Buffer.alloc(0)),
  ]);
  fs.mkdirSync(path.join(root, "target"), { recursive: true });
  fs.writeFileSync(path.join(root, "target/scenes.png"), png);
}
console.log("PASS 24 events and three epilogues, deterministic pixel buffers");
