// Render the real panorama function with deterministic light and population fixtures.
const fs=require("node:fs"),vm=require("node:vm"),assert=require("node:assert/strict");
const {createCanvas}=require(process.env.SW_CANVAS||"../target/shore-art/node_modules/@napi-rs/canvas");
const source=fs.readFileSync("ui/voyage.js","utf8");
const map=fs.readFileSync("ui/index.html","utf8");
const fn=vm.runInNewContext(map.slice(map.indexOf("function rect(c,"),map.indexOf("function sprite(c,"))+
  source.slice(source.indexOf("function harborVista("),source.indexOf("\n}",source.indexOf("function harborVista("))+2)+"\nharborVista");
const sheet=createCanvas(960,600),ctx=sheet.getContext("2d");
const unique=new Set();
for(let k=0;k<5;k++){
  const draw=(hour,wards,storm,clock)=>{
    const canvas=createCanvas(320,120);
    fn(canvas.getContext("2d"),k,{built:[3,1,1,1],wards},{residents:20+12*wards},{control:[0,1,2,1,0],charters:{realms:[{seat:k}]}},hour,k%4,storm,clock);
    return canvas;
  };
  for(const [col,hour,wards,storm] of [[0,10,0,false],[1,18,5,false],[2,22,8,k===2]]){
    const panel=draw(hour,wards,storm,0);
    ctx.drawImage(panel,col*320,k*120);
    const png=panel.toBuffer("image/png");
    assert.ok(png.equals(draw(hour,wards,storm,0).toBuffer("image/png")));
    assert.ok(!png.equals(draw(hour,wards,storm,1550).toBuffer("image/png")));
    assert.ok(!png.equals(draw(hour,wards===8?0:8,storm,0).toBuffer("image/png")));
    unique.add(png.toString("base64"));
  }
}
assert.equal(unique.size,15);
fs.writeFileSync("target/rc-harbors.png",sheet.toBuffer("image/png"));
console.log("PASS five skylines, daylight, dusk, night, growth, moving and still frames");
