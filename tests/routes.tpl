<!doctype html>
<html lang="zh-CN"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; base-uri 'none'">
<title>同一片海，六条航迹 · 灵野</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#102c2b;color:#fff3d4;font:16px/1.7 "Microsoft YaHei UI",sans-serif}
main{max-width:1150px;margin:auto;padding:4vh 3vw}header,.bar{display:flex;align-items:center;justify-content:space-between;gap:16px;flex-wrap:wrap}h1{font:700 clamp(26px,4vw,44px) Georgia,serif;margin:8px 0 18px}small,footer{color:#add0c1}
small{font:14px monospace;letter-spacing:2px}section{display:grid;grid-template-columns:1.45fr 1fr;gap:22px;margin:1rem 0}
canvas{display:block;width:100%;border-radius:12px;border:1px solid #55847f}button{font:inherit;padding:6px 16px;background:#234644;color:inherit;border:1px solid #547b73;border-radius:8px;cursor:pointer}
button[aria-pressed=true],button:hover{background:#f8d291;color:#113e34}button:focus-visible,input:focus-visible{outline:3px solid white;outline-offset:3px}
#choose{display:grid;grid-template-columns:1fr 1fr;gap:9px}#choose button{text-align:left;padding:10px 12px}button span{display:block;font-size:13px;opacity:.87}input{flex:1;accent-color:#efbd70;min-width:110px}
.bar{margin:16px 0}.legend{font-size:14px;color:#c2e4da}.dot{color:#ffce66}#result{background:#21413b;border-radius:12px;padding:14px 18px;margin:16px 0}#result strong{color:#ffdb94;font-size:19px}p{margin:8px 0}
footer{border-top:1px solid #487265;padding-top:16px;font-size:14px}a{color:#ffd88e}
@media(max-width:760px){section{grid-template-columns:1fr}}
</style></head><body><main>
<header><div><small>SOULWILD　/　SEED 741　·　E01 → E02</small><h1>同一片海，六条航迹</h1></div><a href="index.html#ch21">回到开发记录</a></header>
<section>
<div><canvas width="896" height="640" id="chart" aria-label="第一名旅人的行走路线，初始位置在苇风镇"></canvas>
<div class="bar"><button id="play">从头回放</button><input id="step" type="range" min="0" max="95" value="95" aria-label="世界步"><output id="num"></output></div>
<div class="legend"><span class="dot">●</span> 旅人　━ 已走路线　┄ 计划路线　◇ 已互动地点</div></div>
<div><div id="choose"></div><div id="result" aria-live="polite"></div>
<p>前四组都想赚钱。比较勇敢的旅人有无禁猎约束时，第一站、收入和受伤程度如何变化。</p>
<p>最后两组都去松针湾探索遗迹。切换语言，检查第 95 步的位置、背包和行动次数。</p></div>
</section>
<footer>离线引擎实测　·　构建 <b id="hash"></b>　·　0 次 API 请求<br>
只展示实际采到的最近一帧。采样间隔可能不同。图中使用引擎导出的地形、位置和路线，未录制游戏窗口。每组从同一初始地点和同一主线选择出发。</footer>
</main><script>
const data=__TRACE__;
const el=id=>document.getElementById(id), ctx=el("chart").getContext("2d");
let active=1,timer=null;
const labels=["谨慎","勇敢","精明","勇敢 · 禁猎","中文点名","英文点名"],goals=["赚钱","赚钱","赚钱","赚钱","去松针湾探索遗迹","Explore Pine Bay"];
const site={wolf:"荒原狼",ore:"铜矿脉",fish:"浅滩鱼群",ruin:"失落花园"};
const xy=n=>[n%112*8+4,Math.floor(n/112)*8+4];
const buttons=labels.map((name,i)=>{
 const b=document.createElement("button");b.textContent=name;
 const g=document.createElement("span");g.textContent=goals[i];b.append(g);
 b.onclick=()=>{active=i;render()};el("choose").append(b);return b;
});
el("hash").textContent=data.engine.slice(0,8);
function render(){
 const t=+el("step").value, run=data.runs[active], s=run.samples.filter(p=>p.at<=t).at(-1);
 el("num").textContent="第 "+s.at+" / 95 步";
 buttons.forEach((b,i)=>b.setAttribute("aria-pressed",String(i===active)));
 const palette=["#113747","#1a5360","#af9d72","#416d50","#255746","#696c53"];
 data.tiles.forEach((v,n)=>{ctx.fillStyle=palette[v];const [x,y]=xy(n);ctx.fillRect(x-4,y-4,8,8)});
 ctx.font="17px Microsoft YaHei UI";ctx.textAlign="center";ctx.lineJoin="round";
 for(const [i,n] of [4423,2598,2330,6744,6915].entries()){
    const [x,y]=xy(n);ctx.fillStyle="#ffebc3";ctx.fillRect(x-4,y-4,8,8);
    let title=["苇风镇","松针湾","云岬港","橡木集","琥珀村"][i];
    ctx.lineWidth=5;ctx.strokeStyle="#152f2e";ctx.strokeText(title,x,y-14);ctx.fillText(title,x,y-14);
 }
 function line(points,color,dash){
   ctx.beginPath();ctx.moveTo(...xy(points[0]));points.slice(1).forEach(n=>ctx.lineTo(...xy(n)));
   ctx.setLineDash(dash);ctx.lineWidth=4;ctx.strokeStyle=color;ctx.stroke();ctx.setLineDash([]);
 }
 line(s.history,"#ffe4a2",[]);line([s.pos,...s.path],"#abf0f5",[5,6]);
 for(const id of s.visited){
    const [x,y]=xy(id-1);ctx.beginPath();ctx.moveTo(x,y-8);ctx.lineTo(x+8,y);ctx.lineTo(x,y+8);ctx.lineTo(x-8,y);ctx.closePath();ctx.fillStyle="#602d2c";ctx.fill();ctx.strokeStyle="#fff0e3";ctx.lineWidth=2;ctx.stroke();
 }
 ctx.beginPath();ctx.arc(...xy(s.pos),9,0,Math.PI*2);ctx.fillStyle="#ffce66";ctx.fill();ctx.strokeStyle="#122c30";ctx.lineWidth=3;ctx.stroke();
 const box=el("result");box.replaceChildren();
 for(const text of [labels[active]+" · "+(s.visited.length?"首站 "+site[run.kind]:"尚未互动"),
 "金币 "+s.gold+"　生命 "+s.hp+"　体力 "+s.energy,"互动 "+s.actions+"　狩猎 "+s.hunts+"　口粮 "+s.food,
 "位置 ("+s.pos%112+", "+Math.floor(s.pos/112)+")　已记录 "+run.samples.length+" 帧"]){
 const row=document.createElement(box.firstChild?"div":"strong");row.textContent=text;box.append(row);
 }
}
function stop(){clearInterval(timer);timer=null;el("play").textContent=+el("step").value===95?"从头回放":"继续"}
el("step").oninput=()=>{stop();render()};
el("play").onclick=()=>{
 if(timer){stop();return}
 if(+el("step").value>=95)el("step").value=0;
 el("play").textContent="暂停";render();
 timer=setInterval(()=>{el("step").value=+el("step").value+1;render();if(+el("step").value>=95)stop()},100);
};
render();
</script></body></html>
