// The interval fires twice before a slow state/map response completes.
const assert = require("node:assert/strict"), vm = require("node:vm"), fs = require("node:fs");
const page = fs.readFileSync("ui/index.html","utf8");
const js = page.slice(page.indexOf("let seq ="),page.indexOf("async function command("));
const queue = [], ticks = [], errors = [];
const ctx = vm.createContext({
  scale:28, $:()=>({classList:{toggle(){}}}),
  performance, AbortSignal, toast(){}, console:{error(e){errors.push(e)}},
  fetch(url) {return new Promise(resolve=>queue.push({url,resolve}));},
  landscape(){}, show(){ticks.push(ctx.game.tick);}
});
const run = s=>vm.runInContext(s,ctx);
run("var map,game,old,started,actorHits,portHits,drag,inspected,recalled;"+js+";poll()");
const timer = page.match(/const timer = setInterval\((\w+), 210\)/)[1];
const flush = ()=>new Promise(r=>setImmediate(r));
async function reply(url,data){
  const q = queue.shift();
  assert.equal(q.url,url);
  q.resolve({json:async()=>data});
  await flush();
}
const state=tick=>({tick,slot:1,generation:5,seed:741,agents:[{pos:56}]});
(async()=>{
  run(timer+"()");run(timer+"()");
  await reply("/state",state(1));
  run(timer+"()");
  await reply("/map",{seed:741});
  assert.deepEqual(ticks,[1]);
  assert.equal(queue.length,0);
  run(timer+"()");run("poll()");
  await reply("/state",state(2));
  assert.deepEqual(ticks,[1]);
  await reply("/state",state(3));
  assert.deepEqual(ticks,[1,3]);
  run(timer+"()");
  await reply("/state",{...state(7),generation:6});
  assert.equal(run("old.length"),0);
  run(timer+"()");
  run("stopped=true;seq++");
  await reply("/state",state(8));
  assert.deepEqual(ticks,[1,3,7]);
  assert.equal(errors.length,0);
  console.log("PASS slow state and map, manual refresh priority, generation change, quit");
})().catch(e=>{console.error(e);process.exitCode=1});
