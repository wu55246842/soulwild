// Controlled art samples using the live embedded renderer.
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
  run("closeDeck();setFollow(false);game.speed=1;game.storm=false;game.tick=75;scale=26;reduced=false");
  function sheet(name,width,height,cols,count,paint){
    const out=createCanvas(width*cols,height*Math.ceil(count/cols)),c=out.getContext("2d");
    const seen=new Set();
    for(let i=0;i<count;i++){
      const cell=createCanvas(width,height);env.cell=cell.getContext("2d");env.i=i;
      paint(i);
      seen.add(require("node:crypto").createHash("sha256").update(cell.toBuffer("image/png")).digest("hex"));
      c.drawImage(cell,i%cols*width,Math.floor(i/cols)*height);
    }
    assert.equal(seen.size,count,name);
    fs.writeFileSync("target/outer-"+name+".png",out.toBuffer("image/png"));
  }
  sheet("islands",320,300,4,7,i=>{
    run("outerPos();function outerPos(){const p=game.outer.islands[i].center;cx=X(p);cy=Y(p);render(2400);}");
    env.cell.drawImage(canvas,320,120,320,300,0,0,320,300);
  });
  sheet("gear",154,138,6,42,i=>{
    run("gearPos();function gearPos(){const n=Math.floor(i/6),pose=['idle','walk','boat','ore','wood','fish'][i%6];game.voyage.frontier.gear[n%3]=n;rect(cell,0,0,154,138,['#183451','#164542','#462d46'][n%3]);rect(cell,0,106,154,32,pose==='boat'?'#256f91':'#162938');traveler(cell,62,116,n%3,6,pose,i%4,0,pose==='walk');}");
  });
  // Isolate the accessory and animation from character or palette changes.
  const frame=(pose,kit,step)=>{
    const sprite=createCanvas(120,120);
    env.cell=sprite.getContext("2d");
    run("game.voyage.frontier.gear[0]="+kit+";traveler(cell,50,94,0,4,'"+pose+"',"+step+")");
    return sprite.toBuffer("image/png");
  };
  const bare=frame("idle",null,0);
  for(const kit of [0,1,2,3,4,5,6])assert.ok(!bare.equals(frame("idle",kit,0)));
  for(const pose of ["walk","boat","ore","wood","fish","wolf","herb","tower"]){
    assert.ok(!frame(pose,null,0).equals(frame(pose,null,1)),pose);
  }
  sheet("landmarks",126,104,3,21,i=>{
    run("rect(cell,0,0,126,104,'#164557');isleGlyph(cell,Math.floor(i/3),i%3,58,82,8)");
  });
  sheet("town",256,170,4,4,i=>{
    run("stage();function stage(){game.tick=i*120+25;const d=game.voyage.living.villages.districts[0];d.site=i===3?null:{plan:3,start:0,ready:360};d.built=[1,1,0,i===3?1:0];game.voyage.living.villages.society.offices[0].town=i===3;game.voyage.works[0].buildings=i===3?[0,0,0,0]:[null,null,null,null];const p=game.sites.find(s=>s.kind==='village').pos;cx=X(p);cy=Y(p)-1;render(1200);}");
    env.cell.drawImage(canvas,352,185,256,170,0,0,256,170);
  });
  sheet("weather",432,225,2,4,i=>{
    run("game.tick=75;game.climate.index=i;game.storm=i===1||i===3;landscape(game.sites,i);render(5100)");
    env.cell.drawImage(canvas,264,155,432,225,0,0,432,225);
  });
  run("reduced=true;render(500)");
  const still=canvas.toBuffer("image/png");
  run("render(3700)");
  assert.ok(still.equals(canvas.toBuffer("image/png")));
  assert.deepEqual(errors,[]);
  console.log("PASS seven islands, 21 landmarks, 42 equipment poses, eight animated actions, four construction stages, seasons and reduced motion");
}
main().catch(e=>{console.error(e);process.exitCode=1;});
