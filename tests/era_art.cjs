// Embedded game render on the isolated test server. Only the raid preview uses a fixture.
const fs=require("node:fs"),vm=require("node:vm"),assert=require("node:assert/strict");
const {createCanvas}=require(process.env.SW_CANVAS||"../target/shore-art/node_modules/@napi-rs/canvas");
const url="http://127.0.0.1:4388";
async function main(){
  const html=await (await fetch(url+"/")).text();
  const {doc,els,noop}=require("./dom.cjs")(html);
  const make=doc.createElement;
  doc.createElement=t=>t==="canvas"?createCanvas(32,32):make(t);
  const canvas=els.map=createCanvas(960,540);
  Object.assign(canvas,{clientWidth:960,clientHeight:540,style:{}});
  els.mini=createCanvas(224,160);
  const errors=[];
  const env=vm.createContext({document:doc,performance,requestAnimationFrame:noop,setTimeout,clearTimeout,
    setInterval:noop,clearInterval:noop,localStorage:{getItem:k=>k==="sw.lang"?"zh":null},
    console:{error:e=>errors.push(String(e))},fetch:async(path,opts)=>{
      assert.ok(!opts && ["/map","/state"].includes(path));
      return fetch(url+path,{headers:{Origin:url}});
    }});
  const run=s=>vm.runInContext(s,env);
  run(html.split("<script>")[1].split("</script>")[0]);
  await run("poll()");
  run("closeDeck();setFollow(false);{const port=game.sites.find(a=>a.kind==='village');cx=X(port.pos);cy=Y(port.pos);scale=26;reduced=true;render(1700)}");
  const still=canvas.toBuffer("image/png");
  run("render(2400)");
  assert.ok(still.equals(canvas.toBuffer("image/png")));
  fs.writeFileSync("target/era-town.png",still);
  run("game.speed=1;reduced=false;game.storm=true;render(3100)");
  assert.ok(!still.equals(canvas.toBuffer("image/png")));
  const sheet=createCanvas(960,360),c=sheet.getContext("2d");
  for(let n=0;n<6;n++){
    env.n=n;
    run(`game.storm=false;const_battle();function const_battle(){
      const k=n%5,s=game.voyage.living.villages.society;
      const pos=game.sites.find(a=>a.kind==="ruin"&&a.island===k+1).pos;
      cx=X(pos);cy=Y(pos)-1;game.tick=60;scale=25;
      s.era.quest.party={k,boss:n<5,members:[0,1,2],round:2,next:100,hp:102,max_hp:156};
      for(const a of s.heroes.slice(0,3)){a.agent.pos=pos;a.agent.path=[];}
      render(1400);
    }`);
    c.drawImage(canvas,320,180,320,180,(n%3)*320,Math.floor(n/3)*180,320,180);
  }
  assert.deepEqual(errors,[]);
  fs.writeFileSync("target/era-fights.png",sheet.toBuffer("image/png"));
  console.log("PASS town canvas, reduced motion, storm and six encounter previews");
}
main().catch(e=>{console.error(e);process.exitCode=1;});
