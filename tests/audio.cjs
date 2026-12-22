// Offline reference rendering of the sine oscillators, envelope events and mono buffers.
// This checks the game's schedules and amplitudes. It does not exercise a sound device.
const vm = require("node:vm"),
  fs = require("node:fs"),
  path = require("node:path"),
  crypto = require("node:crypto"),
  assert = require("node:assert/strict");
const base = path.resolve(__dirname, "..");
const code = fs.readFileSync(path.join(base, "ui/voyage.js"), "utf8");
const hash = crypto.createHash("sha256").update(code).digest("hex");
const inv = JSON.parse(
  fs.readFileSync(path.join(base, "knowledge_base/preview-inventory.json")),
);
const local=process.argv.includes("--worktree");
if(local)assert.ok(!process.argv.includes("--record"),"Do not certify a local mix");
else assert.equal(hash, inv.sourceFiles["ui/voyage.js"]);
const source = code.slice(
  code.indexOf("let ac,"),
  code.indexOf("function banner("),
);
assert.ok(
  source.includes("function audioOn") && source.includes("function chime"),
);
const rate = 48000;
function sample(settings, scene, cues, hidden = false, render) {
  let tick,
    ms,
    ctx,
    seed = 741,
    notes = [],
    waves = 0;
  const track = new Float64Array(rate * 15);
  function amount(bus){
    let n=1;
    for(let i=0;i<3&&bus!==track;i++){n*=bus.gain.value;bus=bus.output}
    assert.equal(bus,track);
    return n;
  }
  class Audio {
    constructor() {
      this.currentTime = 0;
      this.sampleRate = rate;
      this.destination = track;
      ctx = this;
    }
    createBuffer(ch, n, s) {
      assert.deepEqual([ch, s], [1, rate]);
      const a = new Float32Array(n);
      return {
        getChannelData(i) {
          assert.equal(i, 0);
          return a;
        },
      };
    }
    createBufferSource() {
      return {
        connect(d) {
          this.output=d;
        },
        start() {
          waves++;
          const a = this.buffer.getChannelData(0);
          let j = Math.round(ctx.currentTime * rate);
          const gain=amount(this.output);
          for (const x of a) track[j++] += x*gain;
        },
      };
    }
    createGain() {
      const points = [];
      return {
        points,
        connect(d) {
          this.output=d;
        },
        gain: {
          value:1,
          cancelScheduledValues(){},
          setTargetAtTime(v){this.value=v},
          setValueAtTime(v, t) {
            points.push([v, t]);
          },
          exponentialRampToValueAtTime(v, t) {
            assert.ok(v > 0 && t > points.at(-1)[1]);
            points.push([v, t]);
          },
        },
      };
    }
    createOscillator() {
      return {
        frequency: {},
        connect(d) {
          this.target = d;
        },
        start(t) {
          this.startTime = t;
        },
        stop(t) {
          assert.equal(this.type, "sine");
          const f = this.frequency.value;
          assert.ok(f > 30 && f < rate / 2 && t > this.startTime);
          notes.push(f);
          const scale=amount(this.target.output);
          const [a, b, c] = this.target.points;
          assert.equal(a[1], this.startTime);
          assert.ok(c[1] < t);
          for (let i = Math.ceil(a[1] * rate); i < Math.ceil(t * rate); i++) {
            const time = i / rate,
              [x, y] = time < b[1] ? [a, b] : [b, c];
            const amp =
              x[0] *
              (y[0] / x[0]) ** Math.min(1, (time - x[1]) / (y[1] - x[1]));
            track[i] += scale * amp * Math.sin((time - a[1]) * f * 2 * Math.PI);
          }
        },
      };
    }
  }
  const math = Object.create(Math);
  math.random = () => {
    seed = (Math.imul(1664525, seed) + 1013904223) >>> 0;
    return seed / 4294967296;
  };
  const sandbox = vm.createContext({
    Math: math,
    document: { hidden },
    AudioContext: Audio,
    stopped: false,
    setInterval(f, dt) {
      assert.ok(!tick);
      tick = f;
      ms = dt;
    },
    pref(k, d) {
      return settings[k] ?? d;
    },
    game: {
      storm: scene === "storm",
      voyage: {
        event: scene === "storm" ? 8 : scene,
        ending: settings.ending ?? 0,
      },
    },
  });
  if(["city","night","war","raid"].includes(scene)){
    sandbox.game.tick=scene==="night"?225:0;
    sandbox.game.voyage.event=9;
    sandbox.game.voyage.living={villages:{districts:[{wards:8}],society:{era:{
      relations:[{war:scene==="war"?2:0}],quest:{party:scene==="raid"?{}:null}
    }}}};
  }
  vm.runInContext(source + "\naudioOn();audioOn();", sandbox);
  assert.equal(ms, 620);
  for (let i = 0; i < 18; i++) {
    ctx.currentTime = (i * ms) / 1000;
    tick();
    if (cues && i % 4 === 0) vm.runInContext("chime();tone(196,1.2);", sandbox);
  }
  let peak = 0,
    power = 0,
    over = 0;
  for (const x of track) {
    assert.ok(Number.isFinite(x));
    peak = Math.max(peak, Math.abs(x));
    power += x * x;
    over += Math.abs(x) > 1;
  }
  const rms = Math.sqrt(power / track.length);
  assert.equal(over, 0);
  if (render) render(track);
  return { notes: notes.length, waves, peak, rms, pitches: notes.slice(0, 6) };
}
const runs = {};
for (const scene of [1, 7, 15, 18, 23, "storm"])
  runs["scene" + scene] = sample({}, scene, false);
for (const ending of [0, 1, 2])
  runs["ending" + ending] = sample({ ending }, 25, false);
assert.equal(
  new Set(Object.values(runs).map((r) => r.pitches.join(","))).size,
  9,
);
for(const scene of ["city","night","war","raid"]){
  runs[scene]=sample({master:100,music:100,sea:100,effects:100},scene,true);
  assert.ok(runs[scene].peak<.8);
}
assert.equal(new Set(["city","night","war","raid"].map(n=>runs[n].pitches.join(","))).size,4);
runs.allMax = sample(
  { master: 100, music: 100, sea: 100, effects: 100 },
  7,
  true,
);
runs.noMusic = sample({ music: 0 }, 1, false);
runs.noSea = sample({ sea: 0 }, 1, false);
runs.noChimes = sample({ effects: 0 }, 1, true);
runs.muted = sample({ master: 0 }, 1, true);
runs.hidden = sample({}, 1, false, true);
assert.deepEqual(runs.noChimes, runs.scene1);
assert.equal(runs.noMusic.notes, 0);
assert.equal(runs.noMusic.waves, 3);
assert.equal(runs.noSea.waves, 0);
assert.equal(runs.noSea.notes, 23);
assert.equal(runs.allMax.notes, 38);
assert.equal(runs.allMax.waves, 3);
for (const [name, r] of Object.entries(runs)) {
  if (["muted", "hidden"].includes(name)) assert.equal(r.peak, 0);
  else assert.ok(r.rms > 0 && r.peak < 1);
}
const report = {
  engine: local?"development":inv.engine,
  ui: hash,
  mode: "reference waveform, not device output",
  sampleRate: rate,
  seconds: 15,
  runs,
};
if (process.argv.includes("--report-local")) {
  assert.ok(local);
  console.log("MIXES "+JSON.stringify(report));
}
if (process.argv.includes("--sampler")) {
  const parts = [1, 7, 15, 18, 23, "storm", 25, 25, 25];
  if(local)parts.push("city","night","war","raid");
  const length = rate * 8;
  const bytes = length * parts.length * 2;
  const wav = Buffer.alloc(44 + bytes);
  wav.write("RIFF");
  wav.writeUInt32LE(36 + bytes, 4);
  wav.write("WAVEfmt ", 8);
  wav.writeUInt32LE(16, 16);
  wav.writeUInt16LE(1, 20);
  wav.writeUInt16LE(1, 22);
  wav.writeUInt32LE(rate, 24);
  wav.writeUInt32LE(rate * 2, 28);
  wav.writeUInt16LE(2, 32);
  wav.writeUInt16LE(16, 34);
  wav.write("data", 36);
  wav.writeUInt32LE(bytes, 40);
  parts.forEach((scene, i) => {
    const mix = { master: 100, music: 100, sea: 0, ending: Math.max(i - 6, 0) };
    sample(mix, scene, false, false, (track) => {
      for (let j = 0; j < length; j++) {
        const gain = Math.min(1, j / 480, (length - 1 - j) / 24000);
        wav.writeInt16LE(Math.round(32767 * gain * track[j]), 44 + (i * length + j) * 2);
      }
    });
  });
  fs.mkdirSync(path.join(base, "target"), { recursive: true });
  fs.writeFileSync(path.join(base, "target/music-sampler.wav"), wav);
}
if (process.argv.includes("--record"))
  fs.writeFileSync(
    path.join(base, "knowledge_base/preview-audio.json"),
    JSON.stringify(report, null, 2) + "\n",
  );
console.log(
  "PASS",
  Object.keys(runs).length,
  "offline reference mixes, maximum-volume peak",
  Math.max(...Object.values(runs).map(r=>r.peak)),
);
