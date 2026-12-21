// Render the same pixel primitives used in the scene. Inputs to the sheet are fixtures.
const fs=require("node:fs"), path=require("node:path"), vm=require("node:vm"), assert=require("node:assert/strict"),
  crypto=require("node:crypto");
const {createCanvas}=require(process.env.SW_CANVAS || "../target/shore-art/node_modules/@napi-rs/canvas");
const dir=process.argv[2]||"target/actors";
fs.mkdirSync(dir,{recursive:true});
const html=fs.readFileSync("ui/index.html","utf8");
const js=["story","locale","voyage"].reduce((s,n)=>s.replace("/* "+n.toUpperCase()+" */",()=>fs.readFileSync("ui/"+n+".js","utf8")),
  html.split("<script>")[1].split("</script>")[0]);
const sha=b=>crypto.createHash("sha256").update(b).digest("hex");
const kinds=["wood","ore","fish","herb","food","ruin","tower","wolf","village","meal","camp","hurt"];
const sheet=createCanvas(1008,594), c=sheet.getContext("2d");
const colors=["#245448","#3b5363","#286276","#305948","#43613f","#594a52","#3c4561","#684640","#754d3f","#49664c","#25354a","#653e54"];
const seen=new Set();
async function run(lang){
  const {noop,els,doc}=require("./dom.cjs")(html);
  const el=doc.createElement;
  doc.createElement=t=>t==="canvas"?createCanvas(32,32):el(t);
  els.portrait=createCanvas(96,80);
  const store=new Map([["sw.lang",lang],["sw.look.1.0","99,7,12,3"]]);
  const state=vm.createContext({
    document:doc,localStorage:{getItem:k=>store.get(k)??null,setItem:(k,v)=>store.set(k,v)},
    requestAnimationFrame:noop,setInterval:noop,clearInterval:noop,setTimeout,clearTimeout,performance,
    console,fetch:()=>new Promise(()=>{}),c
  });
  const exec=s=>vm.runInContext(s,state);
  exec(js);
  exec(`game={slot:1,agents:[0,1,2].map(i=>({pos:3,path:[],dest:null,tired:1})),
    sites:[{kind:"wood",name:"杉林",pos:3}],tick:45,speed:1,activities:[[],[],[]],
    voyage:{people:[{armor:0,rope:0,lamp:0},{},{}]}};map={w:112,tiles:[3,3,3,3]};
    show=()=>updateActivities();useLooks();updateActivities()`);
  assert.equal(exec("travelerLook(0).join()"),"3,0,0,0");
  els.wardrobe.onclick();
  assert.equal(els.dresser.hidden,false);
  for(const [i,n] of [4,4,4,6].entries()){
    const sel=els.dresser.children[i].lastChild;
    for(let v=0;v<n;v++){
      sel.value=String(v);sel.onchange();
      assert.equal(exec("travelerLook(0)["+i+"]"),v);
    }
  }
  assert.equal(store.get("sw.look.1.0"),"3,3,3,5");
  exec("game.slot=2;useLooks()");
  assert.equal(exec("travelerLook(0).join()"),"3,0,0,0");
  exec("game.slot=1;useLooks();updateActivities()");
  assert.equal(exec("travelerLook(0).join()"),"3,3,3,5");
  els.dresser.children[4].onclick();
  assert.equal(exec("travelerLook(0).join()"),"3,0,0,0");
  exec("game.activities[0]=[{kind:'wood',tick:44,pos:3,site:0,change:[0,0,2,0,0,0,0,0,-4]}]");
  els.recent.onclick();
  assert.equal(els.receipts.children.length,3);
  const entry=els.receipts.children[1];
  assert.ok(entry.lastChild.textContent.includes(lang==="en"?"Wood +2":"木材 +2"));
  entry.onclick();
  assert.equal(exec("!follow && cx===3 && cy===0 && recalled.kind==='wood'"),true);
  exec("selected=1;updateActivities()");
  assert.equal(exec("recalled"),null);
  assert.equal(els.receipts.children.length,1);
  entry.onclick();assert.equal(exec("recalled"),null);
  exec("selected=0;game.onDuty=[true];updateActivities()");
  assert.equal(exec("activityPose(0)"),"duty");
  exec("game.onDuty[0]=false;game.tick=53");
  assert.equal(exec("activityPose(0)"),"idle");
  exec("game.tick=45;game.speed=0;drawPortrait(0)");
  const still=sha(els.portrait.toBuffer("image/png"));
  exec("drawPortrait(820)");
  assert.equal(still,sha(els.portrait.toBuffer("image/png")));
  exec("game.speed=1;reduced=true;drawPortrait(90)");
  assert.equal(still,sha(els.portrait.toBuffer("image/png")));
  exec("reduced=false; game.voyage.people[0]={armor:2,rope:1,lamp:3};updateActivities();drawPortrait(165)");
  assert.notEqual(still,sha(els.portrait.toBuffer("image/png")));
  assert.ok(els.loadout.textContent.includes(lang==="zh"?"探灯":"Lamp"));
  if(process.argv[3]){
    const saved=exec("game");
    state.live=JSON.parse(fs.readFileSync(process.argv[3],"utf8"));
    exec("game=live; map.w="+state.live.width+"; selected=0; updateActivities()");
    for(let i=0;i<3;i++){
      exec("selected="+i+";updateActivities()");
      const rows=state.live.activities[i];
      assert.equal(els.receipts.children.length,rows.length+2);
      for(const [idx,r] of rows.entries()){
        const button=els.receipts.children[idx+1];
        assert.ok(button.children[1].textContent.startsWith("#"+r.tick+" "));
        assert.ok(button.lastChild.textContent.length>0);
        button.onclick();
        assert.equal(exec("recalled.owner"),i);
        assert.equal(exec("cx+cy*map.w"),r.pos);
        assert.equal(exec("recalled.kind"),r.kind);
      }
    }
    state.live=saved;
    exec("game=live;selected=0;useLooks()");
  }
  if(lang!=="zh")return;
  c.fillStyle="#10272b";c.fillRect(0,0,1008,594);
  c.font='bold 22px "Microsoft YaHei UI"';c.fillStyle="#ffdc91";c.fillText("风栖群岛   /   旅人手记",22,36);
  c.font="bold 14px Arial";c.fillStyle="#a8d0bd";c.textAlign="right";c.fillText("SOULWILD     •     FIELD NOTES     /     02",986,33);
  c.textAlign="left";
  for(const [i,kind] of kinds.entries()){
    const left=18+i%4*245,top=54+Math.floor(i/4)*178;
    c.fillStyle=colors[i];c.fillRect(left,top,236,168);
    c.fillStyle="#10272b3d";c.fillRect(left,top+116,236,52);
    c.fillStyle="#0b1a244d";c.beginPath();c.ellipse(left+105,top+118,46,7,0,0,Math.PI*2);c.fill();
    c.font='bold 16px "Microsoft YaHei UI"';c.fillStyle="#fff3d9";
    c.fillText(exec("activityTitle('"+kind+"')"),left+15,top+151);
    c.font="bold 12px Arial";c.fillStyle="#ffffffa0";c.fillText(String(i+1).padStart(2,"0"),left+198,top+150);
    const id=i%3;
    exec("game.voyage.people[0]={};looks["+id+"]="+JSON.stringify([i%4,(i+1)%4,Math.floor(i/3),i%6]));
    const frames=[];
    for(let f=0;f<4;f++){
      const tile=createCanvas(160,128);state.poseContext=tile.getContext("2d");
      exec("traveler(poseContext,60,108,"+id+",6,'"+kind+"',"+f+")");
      frames.push(sha(tile.toBuffer("image/png")));
      if(f===1)c.drawImage(tile,left+40,top+10);
    }
    if(["ore","wood","fish","food","herb","meal","camp","wolf","tower","ruin","village"].includes(kind))
       assert.ok(new Set(frames).size>=2,kind);
    seen.add(frames[1]);
  }
  assert.equal(seen.size,12);
}
(async()=>{
  await run("zh");await run("en");
  const image=sheet.toBuffer("image/png");fs.writeFileSync(path.join(dir,"actors.png"),image);
  console.log("PASS 12 distinct poses, 11 animated, zh/en, wardrobe, equipment, isolation, reduced motion and pause",sha(image));
})().catch(e=>{console.error(e);process.exitCode=1});
