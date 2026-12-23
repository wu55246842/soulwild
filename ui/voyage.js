// Map keys are scoped to the world, never to a dialog or a form field.
const mapKeys = [" ","1","3","8","j","h","g","f","m","c","t","p","o","arrowleft","arrowright","=","-"];
const mapLabels = () => en ?
  ["Pause or resume","Normal speed","3× speed","8× speed","Journal","History","Guide","Follow","Overview","Almanac","Trail","Inspect ports","Outer isles","Previous","Next","Zoom in","Zoom out"]:
  ["暂停或继续","正常速度","3 倍速","8 倍速","日志","年表","指南","跟随","全景","四季预报","足迹","巡看港口","外岛","上一位","下一位","放大","缩小"];
const mapKeyCode = k => k==="+"?"=":k.toLowerCase();
const keyName = k => ({" ":L("空格","Space"),"=":"+","-":"−",arrowleft:"←",arrowright:"→",arrowup:"↑",arrowdown:"↓"})[k]||k.toUpperCase();
const bindable = k => typeof k==="string"&&/^(?:[a-z0-9 =-]|arrow(?:left|right|up|down))$/.test(k);
function savedControls(){
  try{
    const saved=JSON.parse(pref("controls","null"));
    if(Array.isArray(saved)&&saved.length===mapKeys.length&&new Set(saved).size===mapKeys.length&&saved.every(bindable))return saved;
  }catch{}
  return mapKeys.slice();
}
let controls=savedControls();
const keyFor = code => keyName(controls[mapKeys.indexOf(code)]);
// Desktop mode is owned by the native window. Never infer success from a click.
let fullscreen=false, desktopAttached=false;
function switchDisplay(){
  if(!game?.desktop||!globalThis.chrome?.webview)return;
  globalThis.chrome.webview.postMessage(fullscreen?"display:window":"display:full");
}
function displayLabel(){
  return fullscreen?L("返回窗口 · F11","Windowed · F11"):L("无边框全屏 · F11","Borderless fullscreen · F11");
}
function connectDesktop(){
  const web=globalThis.chrome?.webview;
  if(!web||desktopAttached)return;
  desktopAttached=true;
  web.addEventListener("message",({data})=>{
    if(data==="display:full"||data==="display:window"){
      fullscreen=data==="display:full";
      const b=$("displayMode");
      if(b){b.textContent=displayLabel();b.setAttribute("aria-pressed",String(fullscreen))}
    }else if(data==="focus:lost")pauseAway();
  });
  document.addEventListener("keydown",e=>{
    if(e.key!=="F11"||e.ctrlKey||e.metaKey||e.altKey||e.shiftKey||e.isComposing)return;
    e.preventDefault();
    if(!e.repeat)switchDisplay();
  },true);
  web.postMessage("display:status");
}
let pausingAway=false;
async function pauseAway(){
  if(pausingAway||pref("pauseAway","0")!=="1"||!game||stopped||game.saveHold)return;
  pausingAway=true;
  try{
    const running=game.speed;
    if(await command({action:"Speed",value:0})&&running)toast(L("切到后台，已暂停。","Paused in the background."));
  }finally{pausingAway=false}
}
document.addEventListener?.("visibilitychange",()=>{if(document.hidden)pauseAway()});
function displaySettings(){
  const box=div("actions displayActions");
  if(game?.desktop&&globalThis.chrome?.webview){
    const b=btn(displayLabel(),switchDisplay,"displayMode");
    b.id="displayMode";
    b.setAttribute("aria-pressed",String(fullscreen));
    box.append(b);
  }
  const pause=btn("",()=>{
    const previous=pref("pauseAway","0");
    keep("pauseAway",previous==="0"?"1":"0");
    if(pref("pauseAway","0")===previous)toast(L("本机无法保存，设置未变。","Storage unavailable. Settings unchanged."));
    refresh();
  },"pauseAway");
  function refresh(){
    const enabled=pref("pauseAway","0")==="1";
    pause.textContent=enabled?L("切后台暂停 · 开","Pause in background · On"):L("切后台暂停 · 关","Pause in background · Off");
    pause.classList.toggle("on",enabled);
    pause.setAttribute?.("aria-pressed",String(enabled));
  }
  refresh();
  box.append(pause,node("small",L("开启后，切离桌面游戏或隐藏网页时暂停，返回后手动继续。","When enabled, switching away from the desktop game or hiding the tab pauses play. Resume manually.")));
  return box;
}
function controlsPanel(){
  const panel=div("keyPanel"),status=node("small",""),grid=div("keyGrid");
  status.setAttribute?.("role","status");
  const labels=mapLabels(),buttons=[];
  const reset=btn(L("恢复默认键位","Reset all keys"),()=>{
    const changed=controls.slice();
    controls=mapKeys.slice();
    storeKeys(L("已恢复默认键位。","Default keys restored."),changed);
  },"keyReset");
  const help=L("先选一项，再按新键。支持字母、数字、方向键、空格和加减。Esc 取消。","Choose an action and press a letter, number, arrow, Space, + or −. Esc cancels.");
  let capture=-1;
  function render(message){
    status.textContent=message||help;
    buttons.forEach((b,i)=>{
      b.classList.toggle("on",capture===i);
      b.textContent=labels[i]+"　"+(capture===i?"…":keyName(controls[i]));
      b.setAttribute?.("aria-pressed",String(i===capture));
    });
  }
  function storeKeys(message,prior){
    capture=-1;
    const data=JSON.stringify(controls);
    keep("controls",data);
    if(pref("controls","")!==data){
      controls=prior;
      return render(L("本机无法保存，保留原键位。","Storage unavailable. Keys unchanged."));
    }
    render(message);
    if(game){
      updateTrail(game.agents[selected]);
      updatePortCard();
      $("weather").title=L("四季与航行预报","Seasons & sailing forecast")+" ("+keyFor("c")+")";
      const guide=document.querySelector("#tabs .guideTab"),isles=document.querySelector("#tabs .outerTab");
      if(guide)guide.textContent=L("指南 · ","Guide · ")+keyFor("g");
      if(isles)isles.textContent=L("外岛 · ","Isles · ")+keyFor("o")+(game.voyage?.frontier?.trip?.phase==="ashore"?" ✦":"");
    }
  }
  labels.forEach((label,i)=>{
    const b=btn("",()=>{capture=capture===i?-1:i;render()},"keyChoice");
    b.onfocus=()=>{
      if(b.getBoundingClientRect().top<status.getBoundingClientRect().bottom)
        b.scrollIntoView({block:"center"});
    };
    b.onblur=()=>{if(capture===i){capture=-1;render()}};
    b.onkeydown=event=>{
      if(capture!==i||event.key==="Tab")return;
      event.stopPropagation();
      event.preventDefault();
      if(event.repeat||event.isComposing)return;
      if(event.key==="Escape"){capture=-1;return render()}
      const value=mapKeyCode(event.key);
      if(event.ctrlKey||event.altKey||event.metaKey||!bindable(value))return render(help);
      const conflict=controls.indexOf(value);
      if(conflict>=0&&conflict!==i){
        render(keyName(value)+L(" 已用于 "," is used by ")+labels[conflict]+L("。请按其他键。"," · Try another key."));
        if(b.getBoundingClientRect().top<status.getBoundingClientRect().bottom)b.scrollIntoView({block:"center"});
        return;
      }
      const prior=controls.slice();
      controls[i]=value;
      storeKeys(labels[i]+" · "+keyName(value),prior);
    };
    grid.append(b);buttons.push(b);
  });
  render();
  panel.append(node("h3",L("地图快捷键","Map controls")),status,grid,reset,
    node("small",L("上一位与下一位可切换旅人或港口。Esc 关闭巡港。小游戏和菜单保留各自的操作。","Previous and Next cycle travelers or ports. Esc closes inspection. Mini-games and menus use their own controls.")));
  return panel;
}

// Seasonal colors are presentation only. Harvest and storm data come from the engine.
const landColors=[
  ["#a4c96d","#80ac62","#999f86","#95ba64","#78a35a","#898e67","#ffdb93","#ffebd2"],
  ["#8bb954","#5c9b59","#8a977a","#78ad52","#509558","#7f906c","#f9dc60","#bbe385"],
  ["#ddab57","#bb773c","#ae8e69","#d19a48","#a46034","#98775e","#ffdb80","#ef9551"],
  ["#dae8eb","#a3c0cd","#a5b8ca","#c5dae3","#91acbc","#8b9fb5","#ffffff","#edf8ff"]
];
const canopies=[
  [["#265449","#39815a","#86c55c"],["#284b42","#357957","#78af60"],["#784853","#cc7880","#ffd6cb"]],
  [["#214935","#307340","#7bb744"],["#184741","#18644c","#4c9554"],["#355b32","#599933","#c1d84c"]],
  [["#6b362f","#b64327","#f69139"],["#753e20","#cc702b","#ffd35b"],["#423d2b","#776d31","#cba340"]],
  [["#345164","#6e96a0","#f9ffff"],["#274756","#467484","#c7eef2"],["#536477","#8faec4","#fffeff"]]
].map(group=>group.map(([d,m,l])=>({d,m,l,t:"#634938"})));
function drawWeather(now,w,h){
  const phase=game.climate?.index??0, snow=phase===3;
  seasonalSky(now,w,h,phase);
  if(game.storm)rect(ctx,0,0,w,h,snow?"#7294b252":"#18385e36");
  if(!w||!h||(!game.storm && (reduced||phase===1||scale<12)))return;
  const t=(game.speed && !reduced)?now:0;
  if(game.storm&&!reduced&&scale>=12){
    for(let j=0;j<12;j++){
      const u=((t*.024+201*j)%(w+150))-120,v=(27+61*j)%h;
      for(let a=0;a<7;a++)rect(ctx,u+a*13,v+Math.sin(a*.7+j)*3,11,2,"#d4efef32");
    }
  }
  if(game.storm && !snow){
    for(let j=0;j<(reduced?28:150);j++)
      rect(ctx,(j*677-((t*.05)%w)+w)%w,(j*401+t*.29)%h,1,10,"#e1f7fa66");
    return;
  }
  const count=snow?(game.storm?116:27):16;
  for(let j=0;j<(reduced?14:count);j++){
    const n=j%5, drift=snow && game.storm ? .042 : .012;
    const x=(j*677+Math.sin(t*.001+j)*14+t*drift+40)%w;
    const y=(j*401+t*(.014+n*.003)*(snow&&game.storm?2.4:1))%h;
    const color=snow?"#ffffffdd":phase===2?"#c45d27db":"#ffc3c4ee";
    rect(ctx,x,y,n<2?2:3,2,color);
    if(!snow)rect(ctx,x+2,y-1,2,1,phase===2?"#ffcb66":"#fff0db");
  }
}
const seasonName=i=>(en?["Spring","Summer","Autumn","Winter"]:["春","夏","秋","冬"])[i];
const skyName=(index,storm)=>storm?(index===3?L("风雪","Snowstorm"):L("风雨","Storm")):L("晴","Clear");
function harvestLabel(kind){
  const c=game?.climate, qty=c?.cycle[c.index]?.[({food:"berries",herb:"herbs",fish:"fish"})[kind]];
  return qty?L(" · 当季 +"," · In season +")+qty:"";
}
function cropLine(s){
  return L("浆果 ","Berries ")+s.berries+L(" · 鱼 "," · Fish ")+s.fish+L(" · 月光草 "," · Herbs ")+s.herbs;
}
let calendarStamp="";
const habitatNames=()=>en?["Berries","Timber","Herbs","Fish","Wolves"]:["浆果","林木","药草","鱼群","狼群"];
const disasterName=k=>(en?["Flood","Wildfire","Red tide","Frost"]:["洪水","林火","赤潮","霜冻"])[k];
function naturalHistory(g){
  const v=g.voyage, areas=v.living.habitats, titles=habitatNames();
  const box=div("ecoPanel"),header=div("ecoHead",node("strong",L("五岛生态","Wild habitats")),node("b",L("公账 ","Fund ")+v.ledger.gold+L(" 金"," gold")));
  if(g.speed)header.append(btn(L("暂停并保护","Pause to protect"),()=>command({action:"Speed",value:0}),"ecoPause"));
  box.append(header,node("small",L("低于 40% 时再生多等 65 步，低于 15% 多等 180 步。鹿消耗浆果，狼限制鹿群，水獭消耗鱼群。","Below 40%, patches rest 65 extra ticks. Below 15%, they rest 180 extra ticks. Deer eat berries, wolves limit deer, and otters eat fish.")));
  const terms=L("两天内每日恢复额外 10 点，灾害损失降至约三分之一，采集压力减半。每次采集后多休养 90 步。","For two days, restore 10 extra points daily. Disaster damage falls to about a third and harvesting pressure halves. Patches rest 90 extra ticks after each use.");
  box.append(node("small",terms));
  areas.forEach((h,k)=>{
    const left=h.protected_until-g.tick;
    const b=btn(left>0?L("保护中 · ","Refuge · ")+left+L(" 步"," ticks"):L("保护 · 3 金","Protect · 3 gold"),async()=>{
      if(b.disabled||!confirm(harborName(k)+L(" · 公账 −3 金"," · Fund −3 gold")+"\n"+terms))return;
      b.disabled=true;
      if(!await command({action:"Enterprise",instance:v.id,generation:g.generation,order:{kind:"protect",tick:g.tick,port:k}}))await poll();
      calendarStamp="";updateCalendar(game);
    },"ecoProtect");
    b.dataset.area=k;
    b.disabled=!!(g.speed||left>0||g.grotto?.active||v.ledger.gold<3||v.living.villages?.mode===0);
    const row=div("ecoArea",div("ecoHead",node("b",harborName(k)),node("small",L("鹿 ","Deer ")+h.deer+L(" · 水獭 "," · Otters ")+h.otters),b));
    const grid=div("ecoBars");
    for(const [n,value] of h.stock.entries()){
      const bar=node("progress","");bar.max=100;bar.value=value;
      bar.ariaLabel=titles[n]+" "+value+"%";
      const meter=div(value<40?"ecoLow":"ecoGood",node("small",titles[n]),bar,node("b",value+"%"));
      meter.title=L("累计采集或狩猎 ","Harvests or hunts ")+h.takes[n];grid.append(meter);
    }
    row.append(grid);
    h.care?.forEach((x,n)=>{if(x)row.append(node("small",careTerm(n,x[0])+" · "+(x[1]-g.tick)+L(" 步"," ticks")))});
    for(const [d,port,n] of g.villageInfo?.warnings||[])if(port===k)
      row.append(node("b",L("预警 · D","Warning · D")+d+" · "+disasterName(n)));
    if(h.disturbance){
      const d=h.disturbance;
      row.append(node("small",L("最近灾害 · 第 ","Last impact · Day ")+(d.day+1)+" "+disasterName(d.kind)+L(" · 总损失 "," · Total loss ")+d.loss+L(" 点 · 保护生效 "," pts · Shielded ")+h.spared+"/"+h.events));
    }
    box.append(row);
  });
  return box;
}
function wildSprite(c,h,s,x,y,k,now){
  if(scale<19)return;
  const n=["food","wood","herb","fish","wolf"].indexOf(s.kind);
  if(n<0)return;
  const score=h.stock[n],t=reduced||!game.speed?0:now;
  if(score<40||h.protected_until>game.tick){
    rect(c,x-6*k,y+6,12*k,3,"#153438");
    rect(c,x-6*k,y+6,12*k*score/100,3,score<15?"#ff9276":score<40?"#ffcb75":"#92efc5");
  }
  const deer=n===0&&h.deer>0,otter=n===3&&h.otters>0;
  if(!deer&&!otter)return;
  const drift=Math.round(Math.sin(t/910+s.id)*3),step=Math.floor(t/340+s.id)%2;
  const rows=deer?[".......b.b",".......bbb","......abwa",".......a.b","w.aaaaaa..",".aawawaa..",".aaaaaa...","..b...b...",step?".b.....b..":"..b..b...."]:
    ["......a.a.",".....aawa.","..aaaaaaww",".abbbbbaa.","bb.wwwwb..",step?".cccccc...":"...cccccc."];
  sprite(c,rows,{a:deer?"#ce7b41":"#8a5842",b:"#493335",w:"#ffe8bc",c:"#85e1de"},Math.round(x+7*k+drift),Math.round(y-k*rows.length+5),k);
}
function updateCalendar(g){
  const c=g.climate, index=c?.index??0;
  const weather=$("weather");
  weather.disabled=!c;
  weather.textContent=(c?seasonName(index)+" · ":"")+skyName(index,g.storm)+" ▾";
  weather.title=L("四季与航行预报","Seasons & sailing forecast")+" ("+keyFor("c")+")";
  weather.ariaLabel=weather.textContent+" · "+weather.title;
  if(!c || !$("almanac").open)return;
  $("calendarTitle").textContent=L("群岛物候历","Island almanac");
  $("calendarClose").textContent=L("返回地图","Map");
  const left=c.change-g.tick;
  $("calendarSummary").textContent=L("第 ","Year ")+c.year+L(" 年 · "," · ")+seasonName(index)+
    L(" · 第 "," · Day ")+c.day+" / "+c.days+L(" 天　","　")+skyName(index,g.storm)+
    L("　距","　")+seasonName((index+1)%4)+L("季还有 "," in ")+left+L(" 步"," steps");
  const a=g.agents[selected], allowed=g.harvestAllowed?.[selected], locked=$("edit").disabled || !!g.onDuty?.[selected];
  const key=JSON.stringify([en,c,g.storm,!!g.voyage,g.generation,selected,a.revision,allowed,locked,g.speed,g.voyage?.living?.habitats,g.voyage?.ledger.gold,Math.floor(g.tick/10)]);
  if(key===calendarStamp)return;
  calendarStamp=key;
  const body=$("calendarBody"), windows=div("weatherWindows"), crops=div("cropGrid");
  for(const w of c.outlook){
    const label=seasonName(w.index)+" · "+clock(w.tick);
    windows.append(div(w.storm?"weatherRisk":"",node("small",label),node("b",skyName(w.index,w.storm)),node("small","#"+w.tick)));
  }
  const hints=en?[
    "A steady start. Two herbs per patch.",
    "Shrewd traders look for shoals. Storms slow unprotected crossings.",
    "Cautious traders favor berries. Stock up before winter.",
    "Cautious traders seek copper. Fishing still works, with smaller catches."
  ]:[
    "春草初生，每处月光草可采两株。",
    "精明行商会寻找鱼群。风雨会拖慢缺少保护的航行。",
    "谨慎行商优先采果。趁丰收备好过冬口粮。",
    "谨慎行商会寻找铜矿。仍可钓鱼，渔获较少。"
  ];
  for(const s of c.cycle){
    const row=div("cropRow"+(s.index===index?" cropNow":""),
      node("b",seasonName(s.index)+(s.index===index?L(" · 当前"," · Now"):"")),
      node("span",cropLine(s)),node("small",L("风浪 ","Storms ")+s.storm_percent+"%"+
        (g.voyage?L(" · 苇风镇日产粮 "," · Reedwind grain/day ")+s.grain:"")));
    row.style.setProperty("--crop",landColors[s.index][0]);
    crops.append(row);
  }
  const notes=L("每格预报覆盖 6 小时。显示自然天气，剧情风暴优先。","Each forecast covers six hours. Story events can override local weather.");
  body.replaceChildren(node("strong",L("未来四个时段","Next four weather windows")),windows,
    node("small",(c.scripted?L("当前由剧情决定天气。","Story weather is active. "):"")+notes),
    node("strong",L("每次采集所得","Yield per harvest")),crops,
    node("p",hints[index]),node("small",L("每天 07:00 结算。采集以结算时为准。风浪比例为当季概率。打开本页不会暂停。",
    "Daily settlement is at 07:00. Yield depends on the season at harvest. Storm rates are seasonal odds. Opening this page does not pause play.")));
  if(g.voyage?.living?.habitats)body.append(naturalHistory(g));
  if(!allowed)return;
  const jobs=div("cropJobs"), yieldNow=c.cycle[index];
  const identity=[g.generation,selected,a.revision];
  const goals=[L("采果","Pick berries"),L("钓鱼","Fish"),L("采药","Gather herbs")];
  const amounts=[yieldNow.berries,yieldNow.fish,yieldNow.herbs];
  let tooLong=false;
  goals.forEach((goal,i)=>{
    const first=a.persona.prompt.split(/再| then /i)[0].trim();
    const draft=first===goal?a.persona.prompt:goal+L("再"," then ")+a.persona.prompt;
    const label=goal+" +"+amounts[i]+(allowed[i]?"":L(" · 已禁止"," · Restricted"));
    const action=btn(label,()=>{
      if(!currentDraft() || action.disabled)return;
      $("almanac").close();
      $("edit").onclick();
      $("prompt").value=draft;
      schedulePreview();
    });
    function currentDraft(){
      return $("almanac").open && !$("edit").disabled && game.harvestAllowed?.[selected]?.[i] &&
        !game.onDuty?.[selected] && game.generation===identity[0] && selected===identity[1] &&
        game.agents[selected].revision===identity[2] && game.climate.index===index;
    }
    action.disabled=locked||!allowed[i]||draft.length>300;
    if(allowed[i] && draft.length>300)tooLong=true;
    jobs.append(action);
  });
  body.append(node("strong",a.persona.name+L(" · 拟定采集心愿"," · Draft a gathering wish")),jobs,
    node("small",locked?L("正在执行任务，暂时不能修改。","On assignment. Editing is unavailable."):
      tooLong?L("心愿过长，请先缩短原文。","Shorten the original wish to add a task."):
      L("把采集放到原心愿之前，每三次互动切换一步。保存后才生效。","Add a first stage before the existing wish. Stages rotate every three actions. Save to apply.")));
}
$("weather").onclick=()=>{
  if(!game?.climate)return;
  $("almanac").showModal();updateCalendar(game);
};
$("calendarClose").onclick=()=>$("almanac").close();
const presets = [
  [
    "远行者",
    "好奇的探险家",
    "探索遗迹",
    "Curious explorer",
    "Explore the ruins",
    "Explorer",
  ],
  [
    "草药师",
    "仁慈的医师，绝不狩猎",
    "为村民送药",
    "Kind healer, never hunt",
    "Help villagers with herbs",
    "Healer",
  ],
  [
    "灯塔匠",
    "谨慎的工匠",
    "修复灯塔",
    "Cautious engineer",
    "Build beacons",
    "Builder",
  ],
  [
    "行商",
    "精明的商人",
    "赚钱",
    "Smart merchant",
    "Trade for gold",
    "Merchant",
  ],
  [
    "守林人",
    "勇敢的守林人",
    "先狩猎再助人",
    "Brave forest ranger",
    "Hunt then help",
    "Ranger",
  ],
  [
    "渔夫",
    "谨慎的渔夫，绝不狩猎",
    "钓鱼",
    "Cautious fisher, never hunt",
    "Fish along the shore",
    "Fisher",
  ],
];
const page = $("paper"),
  journal = $("journal"),
  story = (e) => stories[Math.min(e, 24) - 1][+en].split("|");
let tab = "",
  stamp = "",
  noticed = "",
  slots = [],
  port = 0;
const btn = (label, run, type = "") => {
  const el = node("button", label);
  el.className = type;
  el.onclick = run;
  return el;
};
function div(cls, ...nodes) {
  const e = node("div", "");
  e.className = cls;
  e.append(...nodes);
  return e;
}
function field(text, items, index, fn) {
  const sel = node("select", "");
  items.forEach((label, i) => {
    const o = node("option", label);
    o.value = i;
    sel.append(o);
  });
  sel.value = index;
  sel.onchange = () => fn(+sel.value);
  const l = node("label", text + "　");
  l.append(sel);
  return l;
}
function wishTools() {
  const goals = [
    L("探索遗迹", "Explore ruins"), L("赚钱", "Trade"), L("修灯塔", "Build beacons"),
    L("狩猎", "Hunt"), L("钓鱼", "Fish"), L("采药", "Gather herbs"),
    L("伐木", "Gather wood"), L("采矿", "Mine ore"), L("送药", "Help villagers"),
    L("采果", "Pick berries"),
  ];
  let job = 0, place = 0;
  const islands = game.sites.filter(s => s.kind === "village")
    .sort((a,b) => a.island - b.island).map(s => tr(s.name));
  function write(append) {
    const task = goals[job] + (place ? L(" · ", " · ") + islands[place-1] : "");
    const old = $("prompt").value.trim();
    const draft = append && old ? old + L("再", " then ") + task : task;
    if (draft.length > 300) {
      $("editAlert").textContent = L("请先缩短心愿。", "Shorten the wish before adding a task.");
      return;
    }
    $("prompt").value = draft;
    schedulePreview();
  }
  const use = btn(L("替换心愿", "Replace wish"),()=>write(false));
  const add = btn(L("追加一步", "Add task"),()=>write(true));
  use.type = add.type = "button";
  $("wishTools").replaceChildren(
    field(L("行动", "Action"), goals, job, i=>job=i),
    field(L("偏好地点", "Preferred area"), [L("旅人决定","Traveler chooses"),...islands], place, i=>place=i),
    use,add,
  );
}
function showWish(plan) {
  const box = $("wishPlan");
  const first = plan.first;
  box.replaceChildren(
    node("b", L("本地计划　","Offline plan　") + tr(plan.mind.nature) + " · " + tr(plan.mind.aim)),
  );
  const states = {
    blocked: L("受禁令限制，跳过", "Skipped by a restriction"),
    unknown: L("未识别明确行动", "No clear action recognized"),
    rule: L("禁令", "Restriction"),
    active: "",
  };
  plan.stages.forEach(({state, aim, focus}, i) => {
    const row = node("span", (i+1) + "　" + [tr(aim),tr(focus),states[state]].filter(Boolean).join(" · "));
    row.className = state;
    box.append(row);
  });
  if (plan.blocked.length)
    box.append(node("small", L("已排除　","Excluded　") + plan.blocked.map(tr).join(" / ")));
  if (plan.departure > plan.tick + 1)
    box.append(node("small", L("休整后出发　","Leaving after rest　") + "#" + plan.departure));
  const c=game.climate;
  if(c && harvestLabel(first.kind)){
    box.append(node("small",seasonName(c.index)+harvestLabel(first.kind)+
      (plan.departure+first.distance>=c.change ?
        L(" · 最早也要换季后才能采集。"," · Even the earliest harvest falls after the season changes.") :
        L(" · 以实际采集时为准。"," · Actual yield depends on the season at harvest."))));
  }
  box.append(
    node("b", L("预计首站　","First stop　") + harborName(first.island-1) + " · " + tr(first.name)),
    node("span", tr(plan.reason)),
    node("small", first.distance + L(" 格，其中水路 ", " tiles, including ") + first.sea +
      L(" 格。途中可能因健康、库存或任务改道。", " by water. Health, supplies or assignments can change the route.")),
  );
}
let ac,
  beat = 0,
  music = level("music", 24),
  effects = level("effects", 40),
  master = level("master", 65),
  sea = level("sea", 20),
  lastAudio = "";
function appearance() {
  if (!document.body) return;
  document.body.dataset.font = pref("font", "0");
  document.body.classList.toggle("contrast", pref("contrast", "0") === "1");
}
appearance();
function level(key,fallback){
  const n=Number(pref(key,fallback));
  return Number.isFinite(n)?Math.max(0,Math.min(100,n)):fallback;
}
let mix,quiet=pref("quiet","0")==="1",lastIslandSound;
function syncMix(){
  if(!mix)return;
  const gains={master:quiet||document.hidden||stopped?0:master/100,music:music/100,effects:effects/100,sea:sea/100};
  for(const [key,bus] of Object.entries(mix)){
    const volume=bus.gain, target=gains[key];
    volume.cancelScheduledValues(ac.currentTime);
    volume.setTargetAtTime(target,ac.currentTime,.008);
  }
}
function soundscape(state){
  const v=state?.voyage,s=v?.living?.villages?.society;
  if(!s)return "";
  if(state.grotto?.active||s.era.quest.party)return "raid";
  if(state.storm)return "";
  if(s.era.relations.some(r=>r.war>0))return "war";
  if(v.event===25&&state.tick-(v.opened??state.tick)<90)return "";
  const hour=(Math.floor(state.tick/15)+7)%24;
  if(hour<6||hour>=19)return "night";
  if(v.living.villages.districts.some(d=>d.wards>0))return "city";
  return "";
}
const islandMusic={
  raid:[50,57,62,65,69,65,62,60,55,62,67,70,69,65,64,57],
  war:[45,52,57,55,48,55,60,59,50,57,53,52,48,50,47,40],
  night:[64,71,74,78,76,71,69,66,62,69,73,76,74,69,66,62],
  city:[60,64,67,72,71,67,62,65,69,72,76,74,71,67,64,62]
};
function islandCues(state){
  const v=state?.voyage,s=v?.living?.villages?.society;
  if(!s){lastIslandSound=null;return}
  const q=s.era.quest;
  const next={id:v.id,tick:state.tick,births:s.births,ships:s.delivered,
    wards:v.living.villages.districts.reduce((n,d)=>n+(d.wards||0),0),
    win:q.bosses.reduce((n,i)=>n+i,0),round:q.party?.round||0,save:q.academy?.saves||0};
  const prev=lastIslandSound;
  lastIslandSound=next;
  if(!prev||prev.id!==next.id||prev.tick>next.tick||!ac||quiet||document.hidden)return;
  const notes=next.win>prev.win?[392,494,587,784]:next.save>prev.save?[440,659,880]:
    next.births>prev.births?[659,784,988]:next.wards>prev.wards?[262,392,523]:
    next.round>prev.round?[110,82]:next.ships>prev.ships?[330,494]:null;
  if(notes)notes.forEach((hz,i)=>tone(hz,.28,effects*.46,i*.095));
}
function tone(hz, len = 0.45, gain = effects, delay = 0, channel="effects") {
  if (!ac || !gain || !master || quiet || stopped || document.hidden) return;
  const reference=channel==="music"?music:channel==="sea"?sea:effects;
  if(!reference)return;
  const osc = ac.createOscillator(),
    vol = ac.createGain(),
    t = ac.currentTime + delay;
  osc.type = "sine";
  osc.frequency.value = hz;
  osc.connect(vol);
  vol.connect(mix[channel]);
  vol.gain.setValueAtTime(0.0001, t);
  vol.gain.exponentialRampToValueAtTime(gain / reference * .085, t + 0.04);
  vol.gain.exponentialRampToValueAtTime(0.0001, t + len);
  osc.start(t);
  osc.stop(t + len + 0.01);
}
function audioOn() {
  if (!globalThis.AudioContext) return;
  if (!ac) {
    try{ac = new AudioContext()}catch{return}
    mix=Object.fromEntries(["master","music","effects","sea"].map(name=>[name,ac.createGain()]));
    for(const [name,bus] of Object.entries(mix)){
      bus.gain.value=0;
      bus.connect(name==="master"?ac.destination:mix.master);
    }
    syncMix();
    setInterval(() => {
      if (stopped || document.hidden || !master || quiet || ac.state==="suspended") return;
      const scene=soundscape(game);
      if (sea && beat % 6 === 0) {
        const n = ac.sampleRate * 3,
          buf = ac.createBuffer(1, n, ac.sampleRate),
          arr = buf.getChannelData(0);
        let value = 0;
        const blend=game?.storm ? .19:scene==="night" ? .034:.06;
        for (let i = 0; i < n; i++) {
          value = (1-blend) * value + blend * (Math.random() * 2 - 1);
          arr[i] =
            value * Math.sin((i / n) * Math.PI) ** 2 * (game?.storm ? .18:scene==="night" ? .13:.21);
        }
        const source = ac.createBufferSource();
        source.buffer = buf;
        source.connect(mix.sea);
        source.start();
      }
      const e = game?.voyage?.event ?? 0;
      const motif =
        e === 25
          ? [
              [62, 66, 69, 74, 73, 69, 66, 64, 62, 66, 69, 78, 76, 74, 69, 66],
              [60, 64, 67, 72, 76, 74, 72, 67, 65, 69, 72, 77, 74, 72, 69, 67],
              [64, 67, 71, 76, 79, 76, 74, 71, 67, 71, 74, 81, 79, 74, 71, 67],
            ][game.voyage.ending ?? 0]
          : e === 17 || e === 23
            ? [52, 59, 64, 59, 55, 62, 64, 67, 57, 64, 69, 67, 64, 60, 59, 55]
            : game?.storm
              ? [50, 57, 62, 65, 60, 57, 53, 55]
              : e >= 6 && e <= 8
                ? [57, 64, 69, 67, 65, 62, 60, 57]
                : e > 16
                  ? [
                      55, 62, 67, 71, 74, 76, 71, 69, 64, 71, 76, 79, 78, 74,
                      71, 67,
                    ]
                  : e > 8
                    ? [
                        67, 71, 74, 79, 76, 74, 71, 69, 64, 67, 71, 74, 71, 69,
                        67, 62,
                      ]
                    : [
                        62, 69, 74, 76, 81, 78, 76, 69, 64, 71, 76, 78, 81, 76,
                        71, 69,
                      ];
      const phrase=islandMusic[scene]||motif;
      const pitch = 440 * 2 ** ((phrase[beat % phrase.length] - 69) / 12);
      const pulse=scene==="raid"||scene==="war";
      tone(pitch,pulse ? .42:1.5,music*(scene==="night" ? .32:.44),0,"music");
      if (beat % 4 === 0) tone(pitch / (pulse?2:4),pulse ? .9:2.6,music*.55,0,"music");
      if (scene && beat%2===1) tone(pitch*(pulse ? .5:1.5),pulse ? .24:.68,music*.23,.31,"music");
      if (scene==="city" && beat%8===0)tone(1046,.12,sea*.16,0,"sea");
      beat++;
    }, 620);
  }
  if (ac.state === "suspended") ac.resume();
}
document.addEventListener?.("visibilitychange",syncMix);
document.addEventListener?.("pointerdown", audioOn, { once: true });
document.addEventListener?.("keydown", audioOn, { once: true });
function chime() {
  tone(523);
  tone(784, 0.65, effects, 0.13);
}
function banner(e) {
  const c = node("canvas", "");
  c.width = 322;
  c.height = 64;
  c.className = "hero";
  const pen = c.getContext("2d"),
    storm = e >= 6 && e <= 8,
    night = e >= 17 || storm;
  const ending = e === 25 ? (game.voyage?.ending ?? 0) : -1;
  const palette =
    ending === 0
      ? ["#213a54", "#4c718a", "#87b6ae", "#e5cc8e", "#ffe5a5"]
      : ending === 1
        ? ["#633e66", "#b3626e", "#dd846e", "#fbb97e", "#ffdda1"]
        : ending === 2
          ? ["#132438", "#284455", "#2d7b77", "#52a893", "#e8c978"]
          : night
            ? ["#203352", "#335071", "#666d89", "#db9678", "#ffdb9a"]
            : ["#417e96", "#79b6b5", "#cad9b5", "#efc990", "#fff0b5"];
  palette.forEach((col, i) => rect(pen, 0, i * 10, 322, 11, col));
  const sun = storm ? 65 : 104 + ((e * 17 + Math.max(0, ending) * 27) % 95);
  if (night && !storm)
    for (let i = 0; i < 37; i++)
      rect(
        pen,
        (i * 79 + e * 7) % 320,
        1 + ((i * 17) % 24),
        i % 4 ? 1 : 2,
        1,
        "#f7e8a4",
      );
  if (ending === 0)
    for (let x = 184; x < 260; x++)
      rect(
        pen,
        x,
        27 - Math.floor((260 - x) * 0.14),
        1,
        3 + Math.floor((260 - x) * 0.25),
        "#fff5bc77",
      );
  if (ending === 2)
    for (let x = 0; x < 322; x++)
      rect(
        pen,
        x,
        Math.round(9 + 6 * Math.sin(x * 0.055)),
        1,
        12 + Math.floor(6 * Math.sin(x * 0.15)),
        "#88f9bf44",
      );
  for (let y = -11; y <= 11; y++) {
    const r = Math.floor(Math.sqrt(121 - y * y));
    rect(pen, sun - r, 23 + y, 2 * r + 1, 1, "#fff1bd");
  }
  for (let i = 0; i < 16; i++) {
    let x = (i * 47) % 322,
      y = 6 + ((i * 13) % 27);
    rect(pen, x, y, 19 + (i % 7), 2, "#eee5c455");
    rect(pen, x + 4, y - 2, 11, 2, "#eee5c455");
  }
  for (let x = 0; x < 322; x++) {
    const y =
      38 +
      Math.floor(
        3 * Math.sin(x * 0.09) +
          4 * Math.cos(x * 0.04) +
          2 * Math.sin(x * 0.24),
      );
    rect(pen, x, y, 1, 50 - y, "#40616c");
    rect(pen, x, Math.min(45, y + 4), 1, 5, "#294d50");
  }
  rect(pen, 0, 46, 322, 18, night ? "#203d53" : "#2e7779");
  for (let i = 0; i < 130; i++)
    rect(
      pen,
      (i * 51) % 322,
      46 + ((i * 23) % 18),
      4 + (i % 12),
      1,
      i % 4 ? "#a0d6c944" : "#ffe2a288",
    );
  for (let i = 0; i < 85; i++) {
    const height = Math.floor(18 * Math.sin(i * 0.036));
    rect(pen, i, 49 - height, 1, height + 16, "#132e32");
    rect(pen, 322 - i, 52 - height / 2, 1, 20, "#17383b");
  }
  for (let i = 0; i < 8; i++)
    tree(pen, 4 + i * 9, 41 - 6 * Math.sin(i * 0.5), 1);
  const px = {
    w: "#ffe4ab",
    r: "#cc5d40",
    s: "#a08a74",
    b: "#352f39",
    g: "#ffd460",
  };
  sprite(
    pen,
    [
      "....b....",
      "...rrr...",
      "..rrrrr..",
      "..bgggb..",
      "..bgggb..",
      ".bbbbbbb.",
      "..wwwws..",
      "..wrwws..",
      "..wwwws..",
      ".wwwwwss.",
      ".wwbbwws.",
      ".wwbbwws.",
      "bbbbbbbbb",
    ],
    px,
    259,
    20,
    2,
  );
  sprite(
    pen,
    [
      ".....b....",
      "....wb....",
      "...wwbr...",
      "..wwwbrr..",
      ".wwwwbrrr.",
      ".....b....",
      "bbbbbbbbbb",
      ".rrrrrrrr.",
      "..bbbbbb..",
    ],
    px,
    128,
    35,
    2,
  );
  vignette(pen, e);
  if (storm)
    for (let i = 0; i < 85; i++)
      rect(pen, (i * 37) % 322, (i * 13) % 64, 1, 4, "#e8f6ff66");
  page.append(c);
}
// Each chapter has a foreground, a landmark and a crew member at work.
function vignette(p, e) {
  const pal = {
    n: "#192c36",
    d: "#493b41",
    w: "#ffe8c2",
    c: "#72ddd0",
    a: "#efffd8",
    r: "#c65648",
    o: "#e78b52",
    y: "#ffdb73",
    g: "#6a9b6d",
    s: "#719ca4",
  };
  const fill = (x, y, w, h, k) => rect(p, x, y, w, h, pal[k]);
  const draw = (rows, x, y, k = 1) => sprite(p, rows, pal, x, y, k);
  const house = (x, y, medical = false) => {
    draw(
      [
        ".......n.......",
        "......non......",
        ".....noorn.....",
        "....noorrrn....",
        "...nooooorrn...",
        "..nooorrrrrrn..",
        ".nnnnnnnnnnnnn.",
        ".nwwwwwwwwwwwn.",
        ".nwyywdddwyywn.",
        ".nwyywndnwyown.",
        ".nwwwwndnwwwwn.",
        ".nnnnnnnnnnnnn.",
      ],
      x,
      y,
      2,
    );
    if (medical) {
      fill(x + 10, y + 7, 10, 9, "w");
      fill(x + 14, y + 8, 2, 7, "r");
      fill(x + 12, y + 10, 6, 3, "r");
    }
  };
  const crate = (x, y) =>
    draw(
      [
        "nnnnnnnn",
        "noooooon",
        "ndwddwdn",
        "nddwwddn",
        "ndwddwdn",
        "nddddddn",
        "nnnnnnnn",
      ],
      x,
      y,
    );
  const wolf = (x, y, k) =>
    draw(
      [
        "n...n...........",
        "nn.nn.......n...",
        "ndndn......nn...",
        "ndddnnnnnnnn....",
        "nydynndddn......",
        ".dwdnddddn......",
        "..nnnssndn......",
        "...n.n..n.n.....",
        "...n.n..n.n.....",
      ],
      x,
      y,
      k,
    );
  const rune = (x, y, k) =>
    draw(
      [
        "..nnnnn..",
        ".nwwsssn.",
        "nwwsssssn",
        "nwsnnnssn",
        "nwsncnssn",
        "nwscncssn",
        "nwsscsssn",
        "nwssssssn",
        "nssnnnssn",
        "nsndddnsn",
        "nsndddnsn",
        "nnnnnnnnn",
      ],
      x,
      y,
      k,
    );
  const scene = [
    "",
    "dock",
    "clinic",
    "yard",
    "stone",
    "woods",
    "dock",
    "storm",
    "storm",
    "dock",
    "clinic",
    "yard",
    "mine",
    "woods",
    "stone",
    "mine",
    "dock",
    "woods",
    "yard",
    "clinic",
    "stone",
    "dock",
    "dock",
    "gate",
    "lantern",
    "lantern",
  ][e];
  const focus = [
    0,
    0,
    1,
    2,
    0,
    1,
    2,
    1,
    0,
    0,
    1,
    2,
    1,
    2,
    0,
    2,
    0,
    2,
    2,
    1,
    0,
    1,
    2,
    0,
    0,
    game?.voyage?.heir ?? 0,
  ][e];
  // Foreground pier and a reflection at the waterline.
  for (let i = 0; i < 11; i++) {
    fill(63 + i * 10, 52, 10, 4, "n");
    fill(63 + i * 10, 52, 9, 2, i % 2 ? "o" : "w");
    if (i % 3 === 0) {
      fill(65 + i * 10, 49, 4, 15, "d");
      fill(65 + i * 10, 49, 4, 2, "y");
    }
  }
  const coast = () => {
    for (let j = 0; j < 96; j++) {
      const h = Math.floor(6 + Math.sin(j / 19) * 7 + Math.cos(j / 5) * 2);
      fill(176 + j, 49 - h, 1, 15 + h, "n");
    }
  };
  if (scene === "woods") {
    coast();
    for (let j = 0; j < 9; j++)
      tree(p, 176 + 10 * j, 43 + (j % 3) * 4, 1 + (j % 2));
    pal.n = "#0f1725";
    pal.d = "#928685";
    pal.s = "#e9cca8";
    pal.y = "#ffb340";
    wolf(185, e === 17 ? 30 : 34, e === 17 ? 3 : 2);
    if (e === 5) wolf(229, 39, 1);
    if (e === 13)
      for (let j = 0; j < 5; j++)
        fill(159 + j * 6, 56 - (j % 2) * 3, 3, 2, "w");
  } else if (scene === "clinic") {
    coast();
    house(211, 19, true);
    for (let i = 0; i < 7; i++)
      draw([".g.g.", "ggyg.", ".ggg.", "..g.."], 173 + i * 6, 41 + (i % 3));
    if (e > 2)
      for (let i = 0; i < (e === 10 ? 3 : 2); i++)
        hero(p, 188 + i * 10, 41, i, 1);
    draw(
      [
        ".nnnnnnn.",
        "nnwwwwwnn",
        "nwwrrrwwn",
        "nwwwrwwwn",
        "nwwrrrwwn",
        "nnwwwwwnn",
        ".nnnnnnn.",
      ],
      122,
      38,
      2,
    );
  } else if (scene === "stone" || scene === "gate") {
    coast();
    rune(194, 17, 3);
    if (e !== 4) rune(229, 27, 2);
    if (e >= 20)
      for (let i = 0; i < 3; i++) {
        fill(166 + i * 7, 32 + i * 3, 2, 22, "w");
        fill(166 + i * 7, 37 + i * 3, 5, 2, "c");
      }
    if (e === 23)
      draw(
        [
          "....y.....y....",
          "...nyyyyyyyn...",
          "..nscscssscsn..",
          ".nsnnysssynnsn.",
          "nsssssncnsssssn",
          ".nnsnnnnnnnsnn.",
          "..nccn...nccn..",
          "..nccn...nccn..",
        ],
        199,
        30,
        3,
      );
  } else if (scene === "yard" || scene === "mine") {
    coast();
    if (scene === "mine") {
      for (let j = 0; j < 54; j++) {
        const y = Math.floor(
          16 + Math.abs(j - 26) * 0.9 + Math.sin(j * 0.65) * 2,
        );
        fill(185 + j, y, 1, 49 - y, "s");
      }
      fill(197, 30, 28, 22, "d");
      fill(201, 33, 20, 19, "n");
      fill(195, 28, 32, 4, "o");
      for (let j = 0; j < 6; j++) {
        fill(200 - j * 3, 46 + j * 3, 19 + j * 2, 1, "o");
        fill(205 - j * 3, 45 + j * 3, 2, 3, "s");
        fill(215 - j, 45 + j * 3, 2, 3, "s");
      }
      fill(212, 33, 1, 4, "w");
      fill(211, 37, 3, 4, "y");
      if (e === 15) {
        fill(195, 39, 33, 3, "o");
        for (let j = 0; j < 6; j++) fill(196 + j * 5, 39, 2, 3, "y");
      }
    } else {
      fill(199, 15, 4, 36, "d");
      fill(194, 14, 39, 3, "o");
      fill(228, 17, 1, 17, "n");
      for (let j = 0; j < 15; j++) fill(202 + j, 31 - j, 3, 2, "d");
      draw(
        ["n...........n", "ndddddddddddn", ".nrrrrrrrrrn.", "..nnnnnnnnn.."],
        201,
        34,
        3,
      );
      if (e === 18) {
        house(172, 23);
        fill(220, 18, 2, 16, "w");
      }
    }
    for (let j = 0; j < (e === 3 ? 1 : 3); j++) crate(118 + j * 9, 45);
  } else if (scene === "storm") {
    draw(
      [
        "....y..",
        "...yy..",
        "..yy...",
        "..yyyy.",
        "....y..",
        "...y...",
        "..y....",
        ".y.....",
      ],
      201,
      2,
      3,
    );
    for (let j = 0; j < 6; j++)
      draw(
        ["..a..", ".cca.", "accca"],
        172 + j * 13,
        46 + Math.round(4 * Math.sin(j + e)),
        3,
      );
    if (e === 7) hero(p, 135, 49, 2, 1);
    else fill(267, 26, 4, 5, game?.voyage?.fleet?.delivered?.[1] ? "y" : "n");
  } else {
    coast();
    const lit = scene === "lantern";
    for (let j = 0; j < (e === 1 ? 1 : 3); j++)
      house(171 + j * 28, 21 + (j % 2) * 6);
    if (lit || e === 21) {
      for (let j = 0; j < 13; j++) {
        const y = 15 + Math.round(3 * Math.sin(j * 0.8));
        fill(96 + j * 11, y, 11, 1, "d");
        fill(99 + j * 11, y + 1, 4, 5, "o");
        fill(100 + j * 11, y + 2, 2, 3, "y");
      }
      for (const i of [1, 2]) hero(p, 128 + i * 15, 51, (i + focus) % 3, 1);
    } else
      for (let j = 0; j < (e === 6 ? 5 : e === 9 ? 4 : 2); j++)
        crate(117 + j * 9, 45);
    if (e === 22) hero(p, 110, 51, 0, 1);
    if (e === 25 && game.voyage.ending === 1) {
      house(177, 20, true);
      house(231, 22, true);
    }
  }
  hero(p, 97, 52, focus, 2, 0, 1, false, [3, 11, 15, 18].includes(e));
}
const tabs = () => [
  L("航程", "Story"),
  L("集市", "Market"),
  L("人物", "People"),
  L("年表", "History"),
  L("存档", "Saves"),
  L("设置", "Settings"),
];
const showDeck = async (i) => {
  if (!game) return;
  journal.scrollTop = 0;
  tab = i;
  stamp = "";
  $("warning").textContent = "";
  if (!journal.open) journal.showModal();
  if (i === 4) {
    try {
      slots = await (await fetch("/slots")).json();
    } catch {
      slots = [];
    }
  }
  draw();
};
function closeDeck() {
  journal.close();
  tab = "";
  stamp = "";
}
$("back").onclick = closeDeck;
journal.onclose = () => {
  if (journal.open) return;
  tab = "";
  stamp = "";
};
$("book").onclick = () => showDeck(game?.voyage ? 0 : 4);
$("sound").onclick = () => {
  audioOn();
  showDeck(5);
};
function draw() {
  const v = game.voyage;
  if (tab === "" || !journal.open) return;
  if (!v && (tab < 4 || tab>=7)) tab = 4;
  if(v&&tab>=7&&tab<11&&!game.grotto)tab=0;
  if(game.grotto?.active && tab<3)tab=7;
  $("caption").textContent = tab === 6 ? L("启航", "Set sail") : tab===7?L("潮窟远征","Tide caves"):tab===8?L("五港生计","Livelihoods"):tab===9?L("村庄与居民","Village life"):tab===10?L("群岛议事厅","Island council"):tab===15?L("引航图","Pilot charts"):tab===14?L("事件手册","Event guide"):tab===13?L("物品图鉴","Field guide"):tab===12?L("外岛航图","Outer chart"):tab===11?L("航行指南","Voyage guide"):tabs()[tab];
  $("tabs").replaceChildren(
    ...tabs()
      .map((s, i) => btn(s, () => showDeck(i), i === tab ? "on" : ""))
      .slice(v ? 0 : 4),
  );
  $("new").hidden = tab !== 4 || !!v;
  if(game.grotto?.active){
    // While exploring, other world-changing actions are locked by the engine.
    for(const i of [0,1,2])$("tabs").children[i].disabled=true;

  }
  $("new").textContent = L("新沙盒", "New sandbox");
  if(v&&game.grotto){
    $("tabs").append(btn(L("潮窟","Caves"),()=>showDeck(7),tab===7?"on":""));
    $("tabs").append(btn(L("生计","Livelihoods"),()=>showDeck(8),tab===8?"on":"lifeTab"));
    if(v.living)$("tabs").append(btn(L("村庄","Villages"),()=>showDeck(9),tab===9?"on":"villageTab"));
    if(v.living?.villages)$("tabs").append(btn(L("群岛","Council"),()=>showDeck(10),tab===10?"on":"councilTab"));
  }
  if(v){
    $("tabs").append(btn(L("指南 · ","Guide · ")+keyFor("g"),()=>showDeck(11),tab===11||tab===13||tab===14||tab===15||tab===16||tab===17||tab===18||tab===19||tab===20?"on":"guideTab"));
    if(game.outer&&v.frontier){
      $("tabs").append(btn(L("外岛 · ","Isles · ")+keyFor("o")+(v.frontier.trip?.phase==="ashore"?" ✦":""),()=>openOuter(),tab===12?"on":"outerTab"));
      if(tab===12)return outerBook(v);
    }
    if(tab===20)return wildPage(v);
    if(tab===19)return sunPage(v);
    if(tab===18)return returnBrief(v);
    if(tab===17)return mentorPage(v);
    if(tab===16)return lifeboatPage(v);
    if(tab===15){
      $("caption").textContent=L("引航图 · 点亮浮标 → 驶入灯塔","Pilot · Light buoys → Lighthouse");
      return pilotPage(v);
    }
    if(tab===14)return eventPage(v);
    if(tab===13)return inventoryPage(v);
    if(tab===11)return voyageGuide(v);
  }
  if(v&&game.grotto){
    if(tab===10){
      page.replaceChildren();
      return v.living?.villages?islandCouncil(v):showDeck(9);
    }
    if(tab===9){
      page.replaceChildren();
      return v.living?villageBook(v):showDeck(8);
    }
    if(tab===8){
      page.replaceChildren();
      return lifeBook(v);
    }
    if(tab===7){
      page.replaceChildren();
      return cavePage(v,game.grotto);
    }
  }
  page.replaceChildren();
  if (tab === 4) {
    const home=div("titleHarbor"),sky=node("canvas","");
    sky.width=320;sky.height=120;
    harborVista(sky.getContext("2d"),0,{built:[3,1,1,1],wards:4},{residents:72},null,18,1,false,2200);
    home.append(sky,div("titleWord",node("b","SOULWILD"),node("span",L("风栖群岛","Windrest Isles"))));
    page.append(home);
    const interrupted=slots.filter(s=>s.slot&&s.interrupted);
    const empty=slots.find(s=>s.slot&&!s.exists&&!s.pending&&!s.newer&&!s.interrupted);
    if(interrupted.length)page.append(div("interruptedNotice",node("b",L("检测到中断的旅程","Interrupted voyage found")),
      node("small",L("请先查看下方恢复选项。普通读取可能跳过较新的进度。","Review the recovery options below. Loading normally may skip newer progress."))));
    const homeActions=div("titleActions");
    if(v)homeActions.append(btn(L("返回当前旅程","Resume voyage"),closeDeck,"titlePlay"));
    if(empty)homeActions.append(btn(L("新旅程 · 槽位 ","New voyage · Slot ")+empty.slot,()=>setup(empty.slot),"titlePlay"));
    homeActions.append(btn(L("声音与显示","Sound & display"),()=>showDeck(5),"titleOptions"));
    if(!slots.length)homeActions.append(btn(L("重新读取存档","Retry saves"),()=>showDeck(4),"titleRetry"));
    page.append(homeActions);
    page.append(
      node("h3", L("存档与恢复", "Saves and recovery")),
      node(
        "p",
        L(
          "旅程与沙盒分开保存。旧旅程会升级至格式 "+game.saveFormat+"。如需回退，请在首次读取前退出游戏并备份存档目录。",
          "Campaigns and sandbox saves are separate. Older voyages upgrade to format "+game.saveFormat+". To keep a rollback copy, quit and back up your saves before loading.",
        ),
      ),
    );
    for (const s of slots) {
      const label = s.slot
        ? L("航程 ", "Voyage ") + s.slot
        : L("自由沙盒", "Sandbox");
      const row = div(
        "slot",
        node(
          "b",
          label +
            "  " +
            (s.world
              ? " · " +
                (s.world.event ? code(s.world.event) + " · " : "") +
                "D"+(1+Math.floor(s.world.tick/360))+" · "+s.world.tick +
                L(" 步", " steps")+(s.world.seed==null?"":" · #"+s.world.seed)
              : s.newer
                ? L("请使用更新版本读取", "A newer version is required")
                : s.exists
                  ? L("需要恢复", "Needs recovery")
                  : L("空位", "Empty")),
        ),
      );
      if (s.slot === game.slot)
        row.append(
          btn(
            L("继续", "Continue"),
            async () => {
              if (!game.voyage && !game.speed)
                await command({ action: "Speed", value: 1 });
              closeDeck();
            },
            "primary",
          ),
        );
      else if (s.world)
        row.append(btn(L("读取", "Load"), () => loadSave(s.slot, 0, null, s.pending)));
      else if (!s.exists && s.slot)
        row.append(
          btn(L("新旅程", "New voyage"), () => {
            if (!s.pending || confirm(archiveNotice())) setup(s.slot);
          }, "primary"),
        );
      if (s.interrupted && s.slot !== game.slot) {
        if (s.pending) {
          const offer = { ...s.pending, generation: game.generation };
          row.append(btn(L("找回中断进度 · ", "Recover interrupted save · ") + offer.tick + L(" 步", " steps"),
            () => loadSave(s.slot, 0, offer), "primary"));
        } else row.append(node("small", L("检测到中断文件，无法直接恢复。请先备份存档目录。", "An interrupted file cannot be restored here. Back up the saves folder first.")));
      }
      s.backups.forEach((b, i) => {
        if (b && !s.newer)
          row.append(
            btn(L("恢复 ", "Restore ") + b.tick, () => loadSave(s.slot, i + 1, null, s.pending)),
          );
      });
      page.append(row);
    }
  } else if (tab === 5) {
    page.append(node("h3", L("声音与表现", "Sound & display")));
    const mute=btn("",()=>{
      audioOn();quiet=!quiet;keep("quiet",quiet?"1":"0");syncMix();refreshMute();
      if(!quiet)chime();
    },"muteAll");
    function refreshMute(){
      mute.textContent=quiet?L("恢复声音","Unmute"):L("全部静音","Mute all");
      mute.setAttribute?.("aria-pressed",String(quiet));
    }
    refreshMute();page.append(displaySettings(),mute);
    for (const [key, name, value] of [
      ["master", L("总音量", "Master"), master],
      ["music", L("音乐", "Music"), music],
      ["effects", L("操作与事件", "Actions and events"), effects],
      ["sea", L("海浪与环境", "Waves and ambience"), sea],
    ]) {
      const slider = node("input", "");
      slider.type = "range";
      slider.value = value;
      slider.min = 0;
      slider.max = 100;
      slider.oninput = () => {
        audioOn();
        if (key === "music") music = +slider.value;
        else if (key === "sea") sea = +slider.value;
        else if (key === "master") master = +slider.value;
        else effects = +slider.value;
        keep(key, slider.value);syncMix();
      };
      slider.dataset.bus=key;
      slider.onchange=()=>key==="music"?tone(392,.35,music*.45,0,"music"):key==="sea"?tone(659,.25,sea*.2,0,"sea"):chime();
      const l = node("label", name);
      l.append(slider);
      page.append(l);
    }
    page.append(
      field(
        L("字号", "Text size"),
        ["100%", "125%", "150%"],
        pref("font", "0"),
        (i) => {
          keep("font", i);
          appearance();
        },
      ),
    );
    page.append(
      div(
        "actions",
        btn(
          L("低动态效果", "Reduced motion"),
          () => {
            reduced = !reduced;
            keep("motion", reduced ? "off" : "on");
            draw();
          },
          reduced ? "on" : "",
        ),
        btn(
          L("高对比", "High contrast"),
          () => {
            keep("contrast", pref("contrast", "0") === "0" ? "1" : "0");
            appearance();
            draw();
          },
          pref("contrast", "0") === "1" ? "on" : "",
        ),
        btn(L("English", "简体中文"), $("lang").onclick),
      ),
    );
    page.append(controlsPanel(),node("small",L("点击旅人跟随，点击村庄查库存。离线无需密钥。","Click a traveler to follow or a village to see supplies. No API key needed offline.")));
  } else if (tab === 0) scene(v);
  else if (tab === 1) market(v);
  else if (tab === 2) people(v);
  else if (tab === 3) {
    page.append(node("h3", L("已发生的事", "Chronicle")));
    if(game.stormReview)page.append(stormStudy(v));
    promiseHistory(v);
    if(v.dives?.length)caveHistory(v.dives);
    if (!v.history.length)
      page.append(
        node(
          "p",
          L("第一个决定将写在这里。", "Your first decision will appear here."),
        ),
      );
    for (const r of [...v.history].reverse()) {
      const response = v.alerts?.find(
        (x) => x.opened === r.tick && x.closed != null,
      );
      if (response) {
        const entry = node("article", "");
        entry.append(
          node("b", watchText(response.id)[0]),
          node("p", watchResult(response)),
          node(
            "small",
            L("行动记录　", "Route   ") +
              response.moves.map(watchCoord).join(" → "),
          ),
        );
        page.append(entry);
      }
      const rescue = v.rescues?.find(
        (x) => x.event === r.event && x.stage === "Done",
      );
      if (rescue) {
        const entry = node("article", "");
        entry.append(
          node("b", rescueName(rescue)),
          node("p", rescueResult(rescue)),
        );
        page.append(entry);
      }
      const m = v.journal?.missions.find(
        (m) => m.opened === r.tick && m.closed != null,
      );
      if (m) {
        const survey = node("article", "");
        survey.append(
          node("b", surveyName(m)),
          node("p", surveyText(m)[4 + m.answer]),
          node("small", surveyResult(m)),
        );
        page.append(survey);
      }
      const card = node("article", ""),
        line = story(r.event);
      card.append(
        node("b", code(r.event) + "  " + line[0]),
        node("p", line[2 + r.choice]),
        node(
          "small",
          "#" +
            r.tick +
            " · " +
            r.witnesses
              .map((id) => travelerName(id - 1))
              .join(" / ") +
            "  " +
            cargo(r.cost),
        ),
      );
      if (r.event === 7) card.append(div("insight", verdict(v)));
      page.append(card);
    }
  }
}
// The chart uses only the proposed world's tiles and planner paths.
function departureChart(canvas,world,index,reference=null) {
  const c=canvas.getContext("2d"), k=3;
  canvas.width=world.w*k;canvas.height=world.h*k;
  const x=p=>p%world.w*k+1, y=p=>Math.floor(p/world.w)*k+1;
  const ink=["#1c5167","#338e91","#f1c987","#98bd74","#588966","#929481"];
  world.tiles.forEach((tile,p)=>{
    const u=x(p)-1,v=y(p)-1, noise=Math.imul(p^world.seed,0x9e3779b1)>>>27;
    rect(c,u,v,k,k,ink[tile]);
    if(tile===4 && noise<11) {
      rect(c,u,v,3,3,"#315d4c");rect(c,u+1,v-2,1,4,"#92bd68");rect(c,u,v,2,2,"#77a75f");
    } else if(tile===5 && noise<12) {
      rect(c,u,v,3,3,"#67766d");rect(c,u,v,1,2,"#c4baa0");rect(c,u+1,v-1,1,2,"#fff0c7");
    } else if(tile===3 && noise<8)rect(c,u,v,2,1,noise<3?"#b7d581":"#86ac63");
    else if(tile===1 && world.tiles[p+world.w]===2) rect(c,u,v+2,3,1,"#c5efd5");
    else if(tile===1 && noise<5)rect(c,u,v,2,1,"#67b7ae");
    else if(tile===0 && noise===0) rect(c,u,v,3,1,"#327287");
  });
  if(reference){
    reference.path.forEach((p,j)=>{
      if(j%2)return;
      rect(c,x(p)-2,y(p)-2,5,5,"#304050");rect(c,x(p)-1,y(p)-1,3,3,"#fff0d5");
    });
  }
  for(const i of [(index+1)%3,(index+2)%3,index]){
    const {start,path}=world.plans[i].first, end=path.at(-1)??start;
    const width=i===index?3:1;
    for(const n of [width+2,width]) {
      let last=start;
      for(const p of [start,...path]){
        rect(c,Math.min(x(last),x(p))-(n>>1),Math.min(y(last),y(p))-(n>>1),
          Math.abs(x(p)-x(last))+n,Math.abs(y(p)-y(last))+n,n===width?colors[i]:"#19353c");
        last=p;
      }
    }
    const u=x(end),v=y(end);
    rect(c,u-4,v-4,9,9,"#142e32");rect(c,u-2,v-2,5,5,colors[i]);
    if(i===index) {
      const flagX=u>canvas.width-16?u-13:u+1, flagY=v<19?v+11:v-18;
      rect(c,u-1,v<19?v+3:v-18,2,15,"#142e32");
      rect(c,flagX,flagY,12,8,"#142e32");rect(c,flagX+1,flagY+1,10,5,colors[i]);
      rect(c,x(start)-3,y(start)-3,7,7,"#152f35");rect(c,x(start)-1,y(start)-1,3,3,"#fff7db");
    }
  }
}

function setup(slot) {
  tab=6;
  draw();
  journal.scrollTop=0;
  let active=0,revision=0,waiting,world=null,busy=false;
  let livelihoods=true,villages=true,society=true;
  let mode=1,expeditions=true,surveyPriority=1,delegateLetters=false,spectate=false;
  const party=[0,1,2], outfits=savedLooks(slot), snapshots=[null,null,null];
  const people=party.map((role,i)=>({
    name:[L("阿岚","Lan"),L("小满","Man"),L("岩舟","Yan")][i],
    soul:presets[role][en?3:1],prompt:presets[role][en?4:2]
  }));
  const root=div("departure"), choices=div("crewChoices"), details=div("crewDetails"),
    chart=node("canvas",""), plan=div("crewPlan"), status=node("small",""), conflict=node("small",""),
    seed=node("input",""), options=div("crewOptions");
  chart.width=336;chart.height=240;
  chart.ariaLabel=L("三人预计路线，白点为起点，旗帜为所选旅人的首站","Projected routes. White marks the start and the flag marks the selected destination.");
  status.role="status";
  conflict.className="crewConflict";
  const compare=div("crewCompare"), pin=btn(L("记下方案","Pin plan"),()=>{
    if(!world)return;
    snapshots[active]={person:{...people[active]},role:party[active],look:outfits[active].slice(),plan:world.plans[active]};
    refresh();
  });
  const restore=btn(L("恢复方案","Restore"),()=>{
    const s=snapshots[active];
    if(!s)return;
    people[active]={...s.person};party[active]=s.role;outfits[active]=s.look.slice();
    edit();schedule();
  });
  const clear=btn(L("清除对照","Unpin"),()=>{snapshots[active]=null;refresh();});
  const compared=node("small","");
  compare.append(pin,restore,clear,compared);
  const current=()=>tab===6 && journal.open && page.children[0]===root;
  const tiles=party.map(i=>{
    const portrait=node("canvas",""), name=node("b",""), stop=node("small","");
    portrait.width=56;portrait.height=60;
    const card=btn("",()=>{active=i;edit();refresh();},"crewChoice");
    card.style.setProperty("--crew",colors[i]);
    card.append(portrait,div("",name,stop));
    choices.append(card);
    return {card,portrait,name,stop};
  });
  function refresh(){
    tiles.forEach(({name,stop,portrait,card},i)=>{
      name.textContent=people[i].name.trim()||L("未命名","Unnamed");
      card.ariaPressed=String(i===active);
      const first=world?.plans[i].first;
      stop.textContent=first?tr(first.name)+" · "+first.distance+L(" 格"," tiles"):presets[party[i]][en?5:0];
      const c=portrait.getContext("2d");
      rect(c,0,0,56,60,"#173839");rect(c,0,42,56,18,"#305554");
      rect(c,8,53,39,4,"#163538");
      traveler(c,27,55,i,3,"idle",1,0,false,outfits[i]);
    });
    const saved=snapshots[active];
    pin.disabled=!world;
    pin.hidden=!!saved;
    clear.hidden=restore.hidden=!saved;
    compare.hidden=!world && !saved;
    compared.textContent="";
    chart.hidden=!world;
    plan.replaceChildren();
    conflict.textContent="";
    if(!world)return;
    departureChart(chart,world,active,saved?.plan.first);
    const p=world.plans[active],f=p.first;
    if(saved){
      const ref=saved.plan.first,delta=f.distance-ref.distance;
      compared.textContent=L("原方案 · ","Pinned · ")+tr(saved.plan.mind.nature)+" · "+tr(saved.plan.mind.aim)+" · "+
        tr(ref.name)+" · "+ref.distance+L(" 格。白色虚线为原路线。"," tiles. White dashes mark the original route.")+
        (delta===0?L("两条路线等长。"," Same distance."):
        (delta<0?L("现方案少走 "," New route saves "):L("现方案多走 "," New route adds "))+Math.abs(delta)+L(" 格。"," tiles."));
    }
    plan.append(node("small",tr(p.mind.nature)+" · "+tr(p.mind.aim)),
      node("b",tr(world.ports[f.island-1])+" / "+tr(f.name)),node("span",tr(p.reason)),
      node("small",f.distance+L(" 格 · 水路 "," tiles · ")+f.sea+L(" 格"," by water")));
    if(p.blocked.length)plan.append(node("small",L("已排除　","Excluded　")+p.blocked.map(tr).join(" / ")));
    const skipped=p.stages.flatMap((s,j)=>["unknown","blocked"].includes(s.state)?[j+1]:[]);
    if(skipped.length)plan.append(node("small",L("受限或未识别的步骤　","Blocked or unrecognized steps　")+skipped.join(", ")));
    const shared=world.plans.findIndex((p,i)=>i!==active && p.first.site===f.site);
    if(shared>=0 && f.kind!=="village")conflict.textContent=L("和 ","Shares a stop with ")+people[shared].name.trim()+
      L(" 目标相同，资源先被取走时可能改道。",". The second arrival may have to reroute.");
  }
  function edit(){
    const i=active, person=people[i];
    function textField(key,title,max,rows){
      const label=node("label",title), el=node(rows?"textarea":"input","");
      el.id="crew-"+key;el.value=person[key];el.maxLength=max;
      if(rows)el.rows=rows;
      el.oninput=()=>{person[key]=el.value;schedule();};
      label.append(el);
      return label;
    }
    const preset=field(L("出身","Background"),presets.map(r=>r[en?5:0]),party[i],n=>{
      const old=party[i];party[i]=n;
      if(person.soul===presets[old][en?3:1])person.soul=presets[n][en?3:1];
      if(person.prompt===presets[old][en?4:2])person.prompt=presets[n][en?4:2];
      edit();schedule();
      details.children[0].children[1].lastChild.focus();
    });
    const customize=div("crewPairs");
    lookFields().forEach(([label,values],j)=>customize.append(field(label,values,outfits[i][j],n=>{
      outfits[i][j]=n;refresh();
    })));
    const role=callingText(party[i]);
    details.replaceChildren(div("crewPairs",textField("name",L("姓名","Name"),12),preset),
      node("small",expeditions?role[0]+" · "+role[1]:L("简短旅程不包含个人支线。","Short campaigns omit personal quests.")),
      textField("soul",L("性格与底线","Personality & limits"),300,2),
      textField("prompt",L("心愿","Wish"),300,2),
      div("crewReset",btn(L("套用出身设定","Apply background"),()=>{
        person.soul=presets[party[i]][en?3:1];person.prompt=presets[party[i]][en?4:2];edit();schedule();
      }),btn(L("默认外观","Reset look"),()=>{outfits[i]=lookDefaults[i].slice();edit();refresh();})),
      customize);
  }
  function draft(){
    return {slot,roles:party.slice(),expeditions,livelihoods:expeditions&&livelihoods,villages:expeditions&&livelihoods&&villages,society:expeditions&&villages&&society,delegate_letters:expeditions&&delegateLetters,
      survey_priority:expeditions?surveyPriority:0,difficulty:mode,auto:spectate,seed:Number(seed.value),
      personas:people.map(p=>({name:p.name.trim(),soul:p.soul.trim(),prompt:p.prompt.trim()}))};
  }
  function validate(d){
    if(!String(seed.value).trim() || !Number.isInteger(d.seed) || d.seed<0 || d.seed>4294967295)
      return L("种子须为 0 到 4294967295 的整数。","Enter an integer seed from 0 to 4294967295.");
    const i=d.personas.findIndex(p=>!p.name||!p.soul||!p.prompt||[...p.name].length>12||
      [...p.soul].length>300||[...p.prompt].length>300);
    return i<0?"":L("请检查第 ","Check traveler ")+(i+1)+L(" 位的姓名、性格与心愿。","'s name, personality and wish.");
  }
  async function preview(key,d){
    if(key!==revision || !current())return;
    try {
      const res=await fetch("/command",{method:"POST",headers:{"Content-Type":"application/json"},
        body:JSON.stringify({action:"PreviewCrew",...d})});
      if(!res.ok)throw Error();
      const data=await res.json();
      if(key!==revision || !current())return;
      if(data.seed!==d.seed || data.plans?.length!==3 || data.tiles?.length!==data.w*data.h)throw Error();
      world=data;
      refresh();
      status.textContent=L("离线预览 · 白点出发，旗帜为所选旅人的首站。途中可能改道。","Offline preview · White marks the start. The flag marks the first stop. Routes may change.");
    } catch {
      if(key!==revision || !current())return;
      world=null;refresh();
      status.textContent=L("预览暂不可用。仍可登船。","Preview unavailable. You can still embark.");
    }
  }
  const rules=node("small","");
  rules.className="startRules";
  rules.role="status";
  function schedule(){
    clearTimeout(waiting);
    const key=++revision, d=draft(), err=validate(d);
    world=null;refresh();
    if(typeof launchSummary!=="undefined"){
      launchSummary.textContent=[L("槽位 ","Slot ")+slot,"#"+d.seed,
        [L("微风","Breeze"),L("季风","Monsoon"),L("逆潮","Undertow")][d.difficulty],
        d.society?L("群岛自治","Island society"):d.villages?L("村庄","Villages"):d.livelihoods?L("商队","Caravans"):d.expeditions?L("完整旅程","Full voyage"):L("简短剧情","Short story"),
        d.auto?L("自动决定","Automatic"):L("亲自决定","Guided"),d.delegate_letters?L("授权处理私信","Letters delegated"):L("本人处理私信","Personal letters")].join(" · ");
    }
    const notes=[d.expeditions?L("完整旅程包括调查、救援、个人心愿和五岛值守。","Includes surveys, rescues, personal quests and island watch."):L("简短旅程只保留主线来信。","Only story letters are included.")];
    if(d.society)notes.push(L("群岛自治开放 12 位旅人、家庭和产业。","Island society adds 12 travelers, families and industry."));
    else if(d.villages)notes.push(L("可管理商队、居民与村庄建设。","Manage convoys, residents and village construction."));
    if(d.expeditions&&d.auto)notes.push(d.delegate_letters?
      L("已授权旅人签约、动用公款雇人、延期和派单。","Travelers may pledge, hire with shared gold, extend deadlines and dispatch orders."):
      L("私信仍由你处理，旅人不会替你花公款雇人。","You handle letters. Travelers cannot hire with shared gold on your behalf."));
    rules.textContent=notes.join(en?" ":"");
    embark.disabled=!!err || busy;
    status.textContent=err||L("正在规划首站…","Planning first stops…");
    if(!err)waiting=setTimeout(()=>preview(key,d),240);
  }
  const embark=btn(L("登船","Embark"),async()=>{
    const d=draft();
    if(!current() || busy || validate(d))return;
    busy=true;embark.disabled=true;revision++;clearTimeout(waiting);
    root.inert=true;
    if(!await command({action:"Begin",...d})){
      busy=false;root.inert=false;embark.disabled=false;
      status.textContent=L("未能登船，请检查存档槽和连接后重试。","Could not embark. Check the slot and connection, then retry.");
      return;
    }
    outfits.forEach((v,i)=>keep("look."+slot+"."+i,v.join(",")));
    if(game.slot===slot){looks=outfits.map(v=>v.slice());wardrobeIndex=-1;}
    if(current()){
      chime();selected=0;setFollow(true);show();showDeck(0);
    }
  },"primary");
  seed.type="number";seed.min=0;seed.max=4294967295;seed.value=741;
  seed.id="crew-seed";
  function changedWorld(){
    snapshots.fill(null);
    schedule();
  }
  seed.oninput=changedWorld;
  const seedLabel=node("label",L("群岛种子","Island seed"));
  seedLabel.append(seed);
  options.append(
    field(
      L("旅程内容", "Campaign"),
      [
        L("简短 · 主线来信", "Short · story letters"),
        L(
          "完整 · 群岛探索",
          "Full · island adventures",
        ),
      ],
      +expeditions,
      n=>{expeditions=!!n;edit();showOptions();changedWorld();},
    ),
    field(
      L("难度", "Difficulty"),
      [
        L("微风 · 减伤", "Breeze · less damage"),
        L("季风 · 标准", "Monsoon · normal"),
        L("逆潮 · 伤害提高", "Undertow · more damage"),
      ],
      mode,
      n=>{mode=n;changedWorld();},
    ),
    field(
      L("决定方式", "Decisions"),
      [
        L("主动 · 等我确认", "Guided · wait for me"),
        L("旁观 · 旅人自动决定", "Watch · automatic"),
      ],
      +spectate,
      n=>{spectate=!!n;showOptions();changedWorld();},
    ),
    field(
      L("完整旅程 · 旁观时的私信", "Full voyage · letters in Watch mode"),
      [
        L("由我答复", "I will reply"),
        L(
          "授权旅人使用公款",
          "Delegate and allow shared spending",
        ),
      ],
      +delegateLetters,
      n=>{delegateLetters=!!n;changedWorld();},
    ),
    field(L("完整旅程 · 调查方针","Full voyage · survey priority"),surveyPolicies(),surveyPriority,
      n=>{surveyPriority=n;changedWorld();}),
    field(L("完整旅程 · 生计","Full voyage · Livelihoods"),[L("沿用原有经济","Classic economy"),L("商铺与商队","Shops and convoys"),L("商队与村庄","Convoys and villages"),L("群岛自治","Island society")],3,n=>{livelihoods=n>0;villages=n>=2;society=n===3;changedWorld();}),
  );
  function showOptions(){
    options.children[3].hidden=!expeditions || !spectate;
    options.children[4].hidden=!expeditions;
    options.children[5].hidden=!expeditions;
    if(!expeditions || !spectate){
      delegateLetters=false;
      options.children[3].lastChild.value=0;
    }
  }
  showOptions();
  const retry=btn(L("重新规划","Recalculate"),schedule);
  const explanation=node("small",L("选旅人修改设定。试试「谨慎」或「勇敢」搭配「赚钱」。更换出身保留手写内容。","Choose a traveler to edit. Try Cautious or Brave with Trade. Changing background preserves custom text."));
  const launchSummary=node("small","");launchSummary.className="launchSummary";launchSummary.role="status";
  const presetsUI=div("startPresets");
  const plans=[
    [L("初次航海","First voyage"),L("只玩剧情，减轻伤害，关键来信由你答复。","Play the story with lighter damage. Answer key letters yourself."),0,false,false],
    [L("群岛生活","Island life"),L("标准难度。亲自决策，管理家庭、贸易与远征。","Standard challenge. Guide decisions, families, trade and raids."),1,true,false],
    [L("观察世界","Watch the world"),L("旅人自动决策。私人委托和公款授权仍需你单独选择。","Automatic choices. Delegating letters and shared spending remains optional."),1,true,true],
    [L("逆潮远征","Against the tide"),L("敌人伤害更高，完整开放群岛自治。","Harder encounters with full island society."),2,true,false]
  ];
  for(const [name,detail,difficulty,full,watch] of plans){
    const pick=btn(name,()=>{
      mode=difficulty;expeditions=full;spectate=watch;delegateLetters=false;
      society=villages=livelihoods=true;surveyPriority=1;
      [Number(full),mode,Number(watch),0,1,3].forEach((n,i)=>{options.children[i].lastChild.value=String(n)});
      edit();showOptions();changedWorld();
    },"startPlan");
    pick.title=detail;
    presetsUI.append(div("startCard",pick,node("small",detail)));
  }
  const randomSeed=btn(L("随机群岛","Random islands"),()=>{
    seed.value=String(Math.floor(Math.random()*4294967296));changedWorld();
  },"rollSeed");
  const review=btn(L("检查并登船 ↓","Review & embark ↓"),()=>{
    if(embark.disabled){status.scrollIntoView?.({block:"center"});return}
    embark.focus?.();embark.scrollIntoView?.({block:"center"});
  },"reviewCrew");
  root.append(node("h3",L("选择开局","Choose a start")),presetsUI,launchSummary,
    div("titleActions",randomSeed,review,btn(L("返回存档","Back to saves"),()=>showDeck(4),"backToSlots")),
    node("h3",L("雾里的约定","Promises in the Mist")),explanation,choices,
    div("crewGrid",details,div("crewRoute",div("crewSeed",seedLabel,retry),chart,plan,conflict,compare,status)),
    options,rules,div("actions",embark,node("small",L("确认后才创建存档。外观留在本机。","Only Embark creates a save. Appearance stays on this device."))));
  page.append(root);
  edit();schedule();
}
function archiveNotice() {
  return L("继续后，中断文件将另存为 preserved 副本，无法再从此菜单直接找回。继续吗？",
    "Continuing archives the interrupted file as a preserved copy. You won't be able to recover it from this menu. Continue?");
}
async function loadSave(slot, backup, offer, skipped) {
  if (skipped && !confirm(archiveNotice())) return;
  if (offer && !confirm(L(
    `找回上次未写完的第 ${offer.tick} 步？游戏会暂停，并保留原存档和中断文件的副本。`,
    `Recover the uncommitted save at step ${offer.tick}? The game will pause and keep copies of the original and interrupted files.`))) return;
  if (
    backup &&
    !confirm(
      L(
        "恢复该备份并将它作为当前进度？",
        "Restore this snapshot as the current save?",
      ),
    )
  )
    return;
  if (await command(offer ? { action: "ResumePending", slot, generation: offer.generation, token: offer.token } : { action: "Load", slot, backup, pause:true })) {
    selected = 0;
    setFollow(true);
    if(game.grotto?.active)showDeck(7);
    else if (surveyWaiting()||game.tactics?.board) showDeck(0);
    else if(game.voyage)showDeck(18);
    else closeDeck();
  }
}
const code = (e) =>
  e > 24 ? L("终章", "End") : "E" + String(e).padStart(2, "0");
const cargo = (c) =>
  Object.entries(c)
    .filter(([, n]) => n)
    .map(([k, n]) => tr(names[k]) + " " + n)
    .join(" · ");
const provision = (v) =>
  cargo(v.ledger) + "   /   " + L("负债 ", "Debt ") + v.debt;
function verdict(v) {
  const f = v.fleet;
  if (!f) return "";
  return (
    [L("药箱", "Medicine"), L("航灯", "Light")]
      .map(
        (name, i) =>
          name +
          " · " +
          (f.on_time
            ? f.on_time[i]
              ? L("准时", "on time")
              : L("迟到", "late")
            : f.delivered[i]
              ? L("已交付", "delivered")
              : f.eta[i] - game.tick + L(" 步", " steps")),
      )
      .join("    /    ") +
    (f.yielded ? L(" · 自愿让船", " · voluntary yield") : "")
  );
}
function tacticsBoard(v,c){
  const t=game.tactics, b=t.board, wolf=c.event===17;
  const key={instance:v.id,event:c.event,generation:game.generation,revision:t.revision};
  const wrap=div("tactic "+(wolf?"forest":"sluice"));
  const frame=div("tacticGrid"), bar=div("tacticControls");
  wrap.id="tacticBox";wrap.tabIndex=0;
  const count=(b.found&1)+((b.found>>1)&1)+((b.found>>2)&1);
  const tide=x=>x===1?"→":x===-1?"←":"·";
  const target=wolf?L("受困者","Stranded"):L("闸锁","Locks");
  const arrows=["↑","→","↓","←",L("等待","Wait")];
  const names=[L("上","Up"),L("右","Right"),L("下","Down"),L("左","Left"),arrows[4]];
  const coord=p=>"ABCDEF"[p%6]+(1+Math.floor(p/6));
  let guard=false,busy=false;
  const status=node("b",target+" "+count+"/3   ·   "+L("余步 ","Moves ")+(b.limit-b.turn)+"   ·   "+L("体力 ","Stamina ")+b.hearts+"   ·   "+(b.bonus?"★":"☆"));
  const note=node("small",L("◆ 是你。到达三个编号地点后抵达旗帜 ⚑。先碰 ★ 再通关可额外获得 3 声望。",
    "You are ◆. Reach all three numbers, then the flag ⚑. Pick up ★ for 3 extra renown on victory."));
  const warning=node("small",L("红色 ! 为本回合危险，虚线框为下一回合。落在危险格扣 1 体力，结算时每次受击扣 4 生命。防护仅一次。","Red ! means danger now. A dashed outline warns of danger next turn. A hit costs one stamina and 4 HP at the end. Guard works once."));
  const info=div("tacticNotes",node("b",wolf?L("林场 · 穿过围猎","Woods · Break the circle"):L("潮闸 · 逆流开锁","Sluice · Against the current")),note,warning);
  if(!wolf)info.append(node("small",L("第 3、5 行先漂移一格再结算。撞墙则停。防护也可定身。水流 本回合 / 下回合　","Rows 3 and 5 drift one space before landing. Walls stop drift. Guard anchors you. Now / next  ")+tide(t.current)+" / "+tide(t.futureCurrent)));
  info.append(node("small",L("方向键移动，空格等待，G 切换防护。每步保存。","Arrows to move, Space to wait, G to toggle guard. Each move saves.")));
  async function act(op){
    if(busy || (op<10 && !t.options[op]))return;
    const top=journal.scrollTop;busy=true;
    const ok=await command({action:"Maneuver",...key,op});
    busy=false;
    if(!ok){await poll();return;}
    draw();
    const el=document.getElementById("tacticBox");
    if(el){el.focus({preventScroll:true});journal.scrollTop=top;}
    else chime();
  }
  function paint(){
    frame.replaceChildren();bar.replaceChildren();
    const offset=guard?5:0;
    for(let p=0;p<36;p++){
      const i=b.targets.indexOf(p), here=p===b.pos, wall=b.walls.includes(p);
      const symbol=here?"◆":wall?"▧":p===t.exit?"⚑":i>=0?((b.found&(1<<i))?"✓":String(i+1)):p===b.star&&!b.bonus?"★":"";
      const now=t.danger.includes(p)&&!wall, soon=t.next.includes(p)&&!wall;
      const water=!wolf&&[2,4].includes(Math.floor(p/6))&&!wall;
      const cell=div("tacticCell"+(water?" drift":"")+(wall?" wall":"")+(now?" danger":"")+(soon?" soon":"")+(here?" pawn":"")+(i>=0?" goal":""));
      cell.append(node("b",symbol|| (water?tide(t.current):"·")),node("small",coord(p)),node("i",now?"!":""));
      frame.append(cell);
    }
    const toggle=btn(!b.guard?L("防护已用","Guard spent"):guard?L("✓ 本步防护","✓ Guard on"):L("防护 ×1","Guard ×1"),()=>{
      guard=!guard;paint();wrap.focus({preventScroll:true});
    },"tacticGuard"+(guard?" primary":""));
    toggle.disabled=!b.guard;
    bar.append(toggle);
    arrows.forEach((mark,i)=>{
      const op=offset+i, plan=t.options[op];
      const suffix=!plan?"×":coord(plan.pos)+(plan.won?" ⚑":plan.lost?" "+L("撤离","Out"):plan.hurt?" −1":"");
      const button=btn(mark+" "+suffix,()=>act(op),"tacticMove"+(plan?.hurt?" hurt":""));
      button.title=names[i]+" · "+suffix;button.ariaLabel=button.title;
      button.disabled=!plan;button.id="maneuver"+op;
      bar.append(button);
    });
    bar.append(btn(L("撤离现场","Withdraw"),()=>{if(confirm(L("撤离后改走备用路线，已受的伤会结算。确定撤离？","Withdraw and take the alternative route? Hits still count.")))return act(10);},"tacticQuit"));
  }
  wrap.onkeydown=ev=>{
    if(ev.ctrlKey||ev.metaKey||ev.altKey)return;
    const k=ev.key.toLowerCase(),i=["arrowup","arrowright","arrowdown","arrowleft"," "].indexOf(k);
    if(i<0&&k!=="g" || k===" "&&ev.target?.tagName==="BUTTON")return;
    ev.preventDefault();ev.stopPropagation();
    if(ev.repeat||busy)return;
    if(k==="g"){if(b.guard){guard=!guard;paint();wrap.focus({preventScroll:true});}return;}
    return act(i+(guard?5:0));
  };
  paint();
  wrap.append(status,div("tacticStage",frame,info),bar);
  page.append(wrap);
}
function encounter(v, c) {
  if(game.tactics && c.tactics){tacticsBoard(v,c);return;}
  const wolf = c.event === 17,
    i = wolf ? 0 : 2,
    a = game.agents[i],
    n = c.plays.length;
  const signs = wolf
    ? [
        L("狼群贴地逼近，留出退路。", "The pack crouches low. Leave a gap."),
        L("幼狼在呼唤，用食物引路。", "A cub calls out. Lead with food."),
        L("头狼扑来，举盾护送。", "The alpha lunges. Guard the escort."),
      ]
    : [
        L("潮位下降，转动绞盘。", "The water falls. Turn the winch."),
        L("横浪袭来，拉紧缆绳。", "A wave hits. Secure the line."),
        L("石臂抬起，躲进拱门。", "The stone arm rises. Take cover."),
      ];
  const moves = wolf
    ? [
        L("让出山道", "Leave a gap"),
        L("抛出诱饵", "Offer bait"),
        L("举盾", "Raise shield"),
      ]
    : [L("转绞盘", "Winch"), L("收绳", "Secure line"), L("躲避", "Take cover")];
  page.append(
    node(
      "p",
      a.persona.name +
        " · HP " +
        a.hp +
        "　" +
        L("进度 ", "Progress ") +
        c.progress +
        " / " +
        c.required +
        "　" +
        L("回合 ", "Round ") +
        (n + 1) +
        " / 4",
    ),
    div("insight", signs[c.pattern[n]]),
    node(
      "small",
      L("判断失误可能损失 ", "A mistake costs up to ") +
        (8 + v.difficulty * 4) +
        L(
          " 生命。撤退仍能走和平或岸修路线。",
          " HP. Retreat leaves a peaceful or shore-repair route.",
        ),
    ),
  );
  [...moves, L("撤退回村", "Retreat")].forEach((name, i) =>
    page.append(
      btn(
        name,
        async () => {
          if (
            await command({
              action: "Respond",
              instance: v.id,
              revision: v.revision,
              round: n,
              play: i,
            })
          ) {
            chime();
            draw();
          }
        },
        "choice",
      ),
    ),
  );
  if(!v.auto && !n){
    const generation=game.generation;
    page.append(div("tacticOffer",btn(wolf?L("战术挑战 · 林场营救","Tactics · Forest rescue"):L("战术挑战 · 潮闸破阵","Tactics · Tidal locks"),async()=>{
      if(await command({action:"Maneuver",generation,instance:v.id,event:c.event,revision:0,op:11})){
        draw();
        document.getElementById("tacticBox")?.focus();
      }
    },"tacticStart"),node("small",L("可选回合制地图。进入后须完成或撤离，不能切换旁观。","Optional turn-based map. Finish or withdraw before switching to Auto."))));
  }
}
function activeRescue() {
  return game?.rescue ? game.voyage.rescues.at(-1) : null;
}
function rescueLocked(i) {
  const r = activeRescue();
  return !!r && (r.scout === i || r.helper === i);
}
function rescueName(r) {
  return {
    8: L("断灯下的求救", "A flare below the beacon"),
    15: L("塌方后的回声", "Echoes under the rubble"),
    22: L("最后一段绳索", "The last rope"),
  }[r.event];
}
function rescueStage(r) {
  return {
    Approach: L("前往险区", "Entering danger"),
    Signal: L("发出求援信号", "Distress signal"),
    Inbound: L("救援在途", "Help on the way"),
    Triage: L("现场救护", "Triage"),
    Carry: L("护送回村", "Returning to port"),
    Ward: L("留院休养", "In recovery"),
  }[r.stage];
}
function careAdvice(c) {
  const reasons = {
    empty:L("队里没有药草，请送医。","We're out of herbs. Escort to the village."),
    unstocked:L("当地没有备好药的诊所，就地包扎。","No stocked clinic there. Treat here."),
    urgent:L("伤势重或会合已迟，送往有药的诊所。","Low HP or a late meeting. Head to the stocked clinic."),
    reserve:L("给候诊者留药，用队伍的药草包扎。","Keep the village supply in reserve. Use a party herb."),
    last:L("只剩一株随队药草，送医留作应急。","One party herb left. Escort and save it for an emergency."),
    recover:L("伤员需要休养，趁诊所有药送医。","The patient needs rest. Escort while the clinic has herbs."),
    fatigue:L("接应者已疲惫，先就地包扎。","Our escort is exhausted. Treat here."),
    rest:L("伤员体力不足，送医休养。","The patient is tired. Escort to the clinic for rest."),
    mobile:L("伤势轻，现场处理后继续赶路。","A minor wound. Treat here and keep moving.")
  };
  return travelerName(c.doctor)+" · "+L("会诊 #","Consult #")+c.tick+" · "+
    L("第 ","Island ")+(c.port+1)+L(" 岛","")+" · HP "+c.hp+
    L(" · 伤员体力 "," · Patient energy ")+c.energy+L(" · 接应者体力 "," · Escort energy ")+c.escort_energy+
    L(" · 候诊 "," · Waiting ")+c.queue+L(" · 港口药草 "," · Port herbs ")+c.stock+
    (c.clinic?"":L("（无诊所）"," (no clinic)"))+L(" · 队伍药草 "," · Party herbs ")+c.party+
    "　"+reasons[c.advice];
}
function rescueResult(r) {
  return [
    travelerName(r.scout) +
      "  ←  " +
      (r.helper == null
        ? L("村民", "Villagers")
        : travelerName(r.helper)),
    [
      L("就地包扎", "Field care"),
      L("同伴护送", "Escort"),
      L("村民接应", "Village rescue"),
    ][r.treatment],
    (r.late ? L("迟到", "Late") : L("准时", "On time")) +
      (r.reached == null ? "" : " #" + r.reached),
    L("生命 ", "HP ") + r.hp_after,
    r.repaid ? L("已还让船人情", "Boat favor repaid") : "",
    r.bill ? L("负债 +", "Debt +") + r.bill : "",
    r.herbs
      ? r.port == null
        ? L("队伍药草 −1", "Party herb −1")
        : L("诊所药草 −1", "Clinic herb −1")
      : "",
    r.food ? L("口粮 −1", "Ration −1") : "",
    L("完成 #", "Finished #") + r.finished,
    r.consultation ? careAdvice(r.consultation) : "",
  ]
    .filter(Boolean)
    .join(" · ");
}
function rescueCard(v, r) {
  const info = game.rescue,
    scout = game.agents[r.scout],
    target = tr(info.village);
  banner(r.event);
  const lines = {
    8: L(
      "浪头掀翻了灯塔外的栈桥。碎木间有人举起一盏灯。",
      "A wave tore out the beacon pier. A lantern lifts above the wreckage.",
    ),
    15: L(
      "废墟的支柱折断，石缝里传来断续的敲击声。",
      "A prop broke in the ruins. Someone is tapping through the stone.",
    ),
    22: L(
      "继任者在归途中滑落石阶。绳子快磨断了。",
      "Your successor slipped on the steps home. The rope is fraying.",
    ),
  };
  page.append(
    node("h3", rescueName(r)),
    node("small", tr(info.site) + " · " + rescueStage(r)),
    node(
      "p",
      r.stage === "Approach"
        ? L("跟随旅人前往现场。", "Follow the traveler to the site.")
        : lines[r.event],
    ),
    div(
      "insight",
      [
        scout.persona.name + " · HP " + scout.hp,
        r.injury ? L("受伤 −", "Injury −") + r.injury : "",
        r.helper != null
          ? L("接应者 ", "Responder ") + game.agents[r.helper].persona.name
          : "",
        r.deadline ? L("会合期限 #", "Meet by #") + r.deadline : "",
        r.ward_until ? L("出院 #", "Release #") + r.ward_until : "",
      ]
        .filter(Boolean)
        .join(" · "),
    ),
    node("small", provision(v)),
  );
  const offer = (title, choice, enabled = true) => {
    const b = btn(
      title,
      async () => {
        if (
          await command({
            action: "Assist",
            instance: v.id,
            event: r.event,
            stage: r.stage,
            choice,
            term: info.offered.find((o) => o.agent === choice)?.term,
          })
        ) {
          chime();
          selected = r.stage === "Signal" && choice < 3 ? choice : r.scout;
          setFollow(true);
          if (!surveyWaiting() && !game.voyage.waiting) closeDeck();
          else showDeck(0);
        }
      },
      "choice",
    );
    b.disabled = !enabled;
    page.append(b);
  };
  if (r.stage === "Signal") {
    const terms = {
      busy: L("已有任务", "On duty"),
      injured: L("伤势过重", "Injured"),
      belief: L("违背信条", "Against beliefs"),
      risk: L("不愿冒险", "Won’t risk it"),
      empty: L("缺少口粮", "No rations"),
      ration: L("需要口粮 ×1", "Costs 1 ration"),
      favor: L("愿意还人情", "Will repay a favor"),
      grateful: L("记得守约，主动接应","Repaying your promise · no ration"),
      amends: L("领队愿弥补失约，及时会合并完成救援可和解","Guide offers amends · meet in time and finish the rescue"),
      volunteer: L("自愿帮忙", "Volunteers"),
    };
    page.append(
      node(
        "p",
        L(
          "选一位接应者。潮汐会影响抵达时间，迟到会降低现场治疗效果。",
          "Choose a responder. Tides can change arrival times. Late field care is less effective.",
        ),
      ),
    );
    for (const o of info.offered) {
      offer(
        [
          game.agents[o.agent].persona.name,
          terms[o.term],
          o.enabled
            ? L("预计 #", "ETA #") +
              o.eta +
              (o.eta > r.deadline ? L("（可能迟到）", " (late risk)") : "")
            : "",
          info.suggested === o.agent ? L("建议", "Suggested") : "",
        ]
          .filter(Boolean)
          .join(" · "),
        o.agent,
        o.enabled,
      );
    }
    offer(
      L("请求村民接应 → ", "Call villagers → ") +
        target +
        L(" · 负债 +", " · Debt +") +
        (9 + 3 * v.difficulty),
      3,
    );
  } else if (r.stage === "Triage") {
    if(info.consultation) {
      const consult=div("insight careNote",
        node("b",careAdvice(info.consultation)),
        node("small",L("你可以改选。护送按抵达时库存结算。","You can choose either available option. Escort uses stock on arrival.")));
      page.append(consult);
    }
    page.append(
      node(
        "p",
        (r.late
          ? L("会合迟了。", "Late rendezvous. ")
          : L("及时会合。", "Help arrived in time. ")) +
          target +
          " · " +
          (info.clinic
            ? L("诊所药草 ", "Clinic herbs ") + info.stock
            : L("尚无诊所", "No clinic")),
      ),
    );
    offer(
      L(
        "就地包扎 · 队伍药草 −1 · 生命至少 ",
        "Field care · Party herb −1 · HP at least ",
      ) +
        (r.late ? 65 : 88) +
        (info.suggested === 0 ? L(" · 建议", " · Suggested") : ""),
      0,
      info.medicine,
    );
    offer(
      L("护送至 ", "Escort to ") +
        target +
        L(
          " · 抵达时诊所有药则耗药 1 并恢复满血，否则需静养",
          " · A stocked clinic uses 1 herb for full HP. Otherwise expect a longer rest.",
        ) +
        (info.suggested === 1 ? L(" · 建议", " · Suggested") : ""),
      1,
    );
  } else
    page.append(
      btn(
        L("跟随救援", "Track rescue"),
        () => {
          selected = r.stage === "Inbound" ? r.helper : r.scout;
          setFollow(true);
          closeDeck();
        },
        "primary",
      ),
    );
}
function surveyWaiting() {
  if (game?.post?.signal) return true;
  if (game?.watch) return true;
  if (["Signal", "Triage"].includes(activeRescue()?.stage)) return true;
  const m = game?.field?.mission;
  return !!m && (m.agent == null || m.arrived != null);
}
function surveyPolicies(){
  return [L("性格优先","Personal style"),L("准时优先","Meet the tide"),L("取证优先","Seek evidence")];
}
function departureText(m) {
  const d=m.departure;
  if(!d)return "";
  return [d.automatic ? surveyPolicies()[d.priority] : L("手动派遣","Manual dispatch"),
    L("出发 #","Left #")+d.tick,
    L("原估 #","Forecast #")+d.expected,
    d.lamp ? L("探灯 −1，预计节省 ","Lamp −1, expected saving ")+d.saved+L(" 步"," steps") : ""
  ].filter(Boolean).join(" · ");
}
function surveyResult(m) {
  return [
    travelerName(m.agent),
    "#" + m.arrived + " / " + m.deadline,
    m.arrived <= m.deadline
      ? L("准时 · 信任 +6，声望 +3", "On time · 6 trust, 3 renown")
      : L("迟到 · 候诊 +1", "Late · one more patient"),
    m.detour ? surveyText(m)[2] : L("直达", "Direct"),
    departureText(m),
    m.rubbing?.solved ? L("拓印已修复","Print restored")+" · "+printTitle(m.id) : "",
  ].filter(Boolean).join("  ·  ");
}
function printTitle(id){
  return [L("绿药签","The green label"), L("塔顶余辉","Lantern at dusk"), L("海关铜印","Customs seal"),
    L("湿泥爪印","Paw in the mud"),L("雾中救护站","Fogbound station"),L("闸门图纸","The sluice plan")][id];
}
function printMessage(id){
  return [
    L("药签背面的十字露了出来。林医师把它别回药箱，往后不识字的船工也能认出它。","A cross emerges. Dr Lin pins it to the chest so every deckhand can recognize the medicine."),
    L("灯罩上刻着一道小小的刻度。守塔人转动铜环，三长一短的光穿透了雾。","A tiny notch marks the shade. The keeper turns the ring. Three long flashes and a short one cut the fog."),
    L("铜印里藏着一圈水纹。桐伯翻到旧账簿最后一页，那儿也有同样的纹样。","Ripples circle the seal. Tong turns to the last page of the old ledger. The marks match."),
    L("泥里的小爪印通向河边。护林人收回了捕兽夹，等母狼把幼崽带走。","Tiny prints lead to the river. The ranger gathers the traps and waits for the mother to return."),
    L("旧门牌显出了屋顶和三扇窗。救援队终于认出雾中那栋一直空着的房子。","A roof and three windows appear on the plaque. The rescuers recognize the empty house in the fog."),
    L("图纸上，两道闸门共用一根门轴。澄把拓印交给工匠，自己留下了一份抄本。","Two gates share a pivot. Cheng hands the print to the builders and keeps a copy."),
  ][id];
}
let printSession="";
function printBoard(v,f) {
  if(!f.print || v.auto)return;
  const m=f.mission, key=v.id+"-"+m.id, n=f.print.size;
  const saved=m.rubbing, revision=saved?.revision??0, solved=!!saved?.solved;
  const cells=saved?.cells??Array(n*n).fill(0);
  const reward=[L("救援索","Rope"),L("探灯","Lamp"),L("护甲","Armor")][f.print.reward];
  const title=printTitle(m.id);
  const panel=div("printPanel");
  const prizes=L("经验 +1 · ","XP +1 · ")+reward+" +1 · "+L("声望 +","Renown +")+(saved?.hints?1:3);
  if(!solved && !saved && printSession!==key){
    panel.append(btn(L("修复拓印 · ","Restore print · ")+title,()=>{printSession=key;draw();},"printOpen"),
      node("small",L("可选挑战。直接提交报告将离开现场。","Optional. Filing the survey leaves this site.")),
      node("small",prizes));
    page.append(panel);
    return;
  }
  panel.append(node("b",title+"　·　"+n+" × "+n),node("small",prizes));
  const grid=div("printGrid");
  grid.style.setProperty("--size",n);
  const mark=btn(L("当前工具 · 涂黑","Tool · Ink"),toggle,"printTool");
  let tool=1;
  function toggle(){
    tool=tool===1?2:1;
    mark.textContent=tool===1?L("当前工具 · 涂黑","Tool · Ink"):L("当前工具 · 排除","Tool · Cross");
    panel.dataset.tool=String(tool);
  }
  const controls=[];
  let busy=false;
  const generation=game.generation;
  async function submit(op,cell=0){
    if(busy || solved)return;
    busy=true;
    const position=journal.scrollTop;
    const ok=await command({action:"RestorePrint",instance:v.id,generation,id:m.id,revision,op,cell});
    busy=false;
    if(!ok){await poll();return;}
    if(game.field?.mission.id!==m.id || game.generation!==generation)return;
    const box=document.getElementById("printWork");
    if(box && !game.field.mission.rubbing?.solved){
      if(tool===2)document.getElementById("printPen")?.click();
      const focus=op<3?"printTile"+cell:op===5?"printCheck":op===4?"printHint":"printPen";
      document.getElementById(focus)?.focus({preventScroll:true});
    }
    journal.scrollTop=position;
    if(game.field?.mission.rubbing?.solved)chime();
  }
  panel.id="printWork";
  mark.id="printPen";
  const clue=(values,index,column)=>{
    const row=Array.from({length:n},(_,j)=>cells[column?j*n+index:index*n+j]);
    const actual=row.map(c=>c===1?"#":" ").join("").split(" ").filter(Boolean).map(s=>s.length);
    const element=node("span",values.length?values.join(column?"\n":" "):"0");
    element.className="printClue"+(values.join()==actual.join()?" matched":"");
    return element;
  };
  grid.append(node("span",solved?"✦":""));
  f.print.columns.forEach((values,i)=>grid.append(clue(values,i,true)));
  for(let r=0;r<n;r++){
    grid.append(clue(f.print.rows[r],r,false));
    for(let c=0;c<n;c++){
      const j=r*n+c;
      const tile=btn(cells[j]===2?"×":cells[j]===1?"◆":"",()=>submit(cells[j]===tool?0:tool,j),
        "printTile "+["blank","ink","cross"][cells[j]]);
      tile.id="printTile"+j;
      tile.disabled=solved;
      tile.title=L("行 ","Row ")+(r+1)+L(" 列 "," Col ")+(c+1)+" · "+
        [L("空白","Blank"),L("已涂","Inked"),L("已排除","Crossed")][cells[j]];
      tile.setAttribute?.("aria-label",tile.title);
      tile.oncontextmenu=(e)=>{e.preventDefault();return submit(cells[j]===2?0:2,j);};
      grid.append(tile);
    }
  }
  if(solved){
    panel.append(div("printDone",grid,node("p",printMessage(m.id))));
  }else{
    panel.append(node("small",L(
      "数字是每行从左至右、每列从上至下的连续黑格数。不同组之间至少留一格。0 表示全空。再点同一格可撤销，右键或切换工具可标 ×。",
      "Numbers give runs of ink from left to right or top to bottom. Leave a gap between runs. A 0 means empty. Tap again to erase. Right-click or switch tools to mark ×.")));
    const reset=btn(L("清空","Clear"),()=>{if(confirm(L("清空图格？提示次数不会重置。","Clear the grid? Hints stay spent.")))return submit(3);},"printReset");
    reset.disabled=!cells.some(Boolean);
    const hint=btn(L("提示 ","Hint ")+(3-(saved?.hints??0))+"/3",()=>submit(4),"printHint");
    hint.id="printHint";
    hint.disabled=saved?.hints>=3 || f.print.rows.every((line,i)=>grid.children[(i+1)*(n+1)].className.includes("matched"))&&
      f.print.columns.every((_,j)=>grid.children[j+1].className.includes("matched"));
    const verify=btn(L("核对拓印","Check print"),()=>submit(5),"printCheck primary");
    verify.id="printCheck";
    controls.push(mark,reset,hint,verify);
    panel.append(grid,div("actions",...controls),
      node("small",L("每次提示修正或揭开一格。使用提示后，声望奖励改为 1。","A hint fixes or reveals one square and reduces the renown bonus to 1.")));
    if(saved?.attempts)panel.append(node("small",L("尚未吻合 · 已核对 ","Still working · Checks ")+saved.attempts));
  }
  page.append(panel);
}
function surveyOrder(v,f,key){
  if (!f.strategy) return;
  const {priority,lamps,revision}=f.strategy;
  const update=async (next,light)=>{
    await command({action:"SurveyPolicy",...key,revision,generation:game.generation,priority:next,lamps:light});
  };
  const bar=div("actions");
  surveyPolicies().forEach((label,i)=>{
    const b=btn(label,()=>update(i,lamps),"policyPick"+(priority===i?" current":""));
    b.disabled=i===priority;
    bar.append(b);
  });
  const note=[
    L("按专长与性格选择。偏爱探索的旅人可能绕路。","Choose by skill and temperament. Explorers may take the long way."),
    L("先找能准时抵达的旅人，同样准时则优先省灯。","Prefer on-time routes and keep the lamp when possible."),
    L("先保准时，能赶上潮窗就绕行取证。","Stay on time. Take the evidence route when it fits."),
  ][priority];
  const card=div("surveyOrder",node("b",L("调查方针 · 沿用至下一季","Survey priority · carries into next season")),bar,node("span",note));
  if(priority!==0)card.append(btn(lamps?L("收回自动点灯授权","Stop automatic lamp use"):L("允许自动点灯","Allow automatic lamp use"),
    ()=>update(priority,!lamps),"lampPolicy"),
    node("small",lamps?L("旁观时，只在能抢回潮窗或保住准时取证时消耗探灯。","In Watch mode, use a charge only to meet a deadline or collect evidence on time."):
      L("旁观不会消耗探灯。你仍可手动点灯。","Automatic surveys conserve lamps. You can still use one manually.")));
  const recommendation=f.estimates[f.suggested];
  const time=recommendation[(f.lamp?"lit_":"")+(f.detour?"detour":"direct")];
  const safe=game.tick+time<=f.mission.deadline;
  if(!safe)card.append(node("strong",priority===0?
    L("性格首选预计迟到。可以换人或改走直路。","The personal choice may be late. Consider a different scout or a direct route."):
    L("按当前方针可能赶不上。仍可取得调查奖励。","This plan may miss the tide. Survey rewards remain available.")));
  else if(f.favorite!==f.suggested || f.preferred!==f.detour)
    card.append(node("strong",L("原先人选 ","Personal pick ")+game.agents[f.favorite].persona.name+
      (f.preferred?L(" · 绕行"," · Detour"):L(" · 直达"," · Direct"))+
      L("。已按方针调整。"," · Changed to fit the priority.")));
  if(v.auto)card.append(node("small",L("旁观将在第 ","Automatic dispatch on step ")+(f.mission.opened+20)+
    L(" 步重新评估。下方按钮会立即派遣。",". The options below dispatch immediately.")));
  page.append(card);
}
function surveyCard(v, f) {
  const m = f.mission,
    text = surveyText(m),
    i = f.suggested,
    a = game.agents[i];
  banner(v.event);
  page.append(node("h3", surveyName(m)), node("p", text[1]));
  const key = { instance: v.id, id: m.id };
  if (m.arrived != null) {
    printBoard(v,f);
    page.append(
      div("insight", surveyResult(m)),
      node("p", text[3]),
      node("small", provision(v)),
    );
    text.slice(4).forEach((title, answer) =>
      page.append(
        btn(
          title +
            (f.answer === answer ? L("  ·  旅人建议", "  ·  Suggested") : ""),
          async () => {
            if (await command({ action: "Report", ...key, answer })) {
              chime();
              if (!game.voyage.waiting) closeDeck();
            }
          },
          "choice",
        ),
      ),
    );
    return;
  }
  page.append(
    div(
      "insight",
      tr(f.destination) +
        "  ·  " +
        L("潮窗截止 ", "Tide deadline ") +
        m.deadline +
        "  /  " +
        L("当前 ", "Now ") +
        game.tick,
    ),
    node("p", L("绕行 ", "Via ") + tr(f.waypoint) + " · " + text[2]),
    node(
      "small",
      L(
        "准时可获当地信任 +6、声望 +3。迟到增加一名候诊者。绕行另获 1 经验。",
        "On time earns 6 trust and 3 renown. A late arrival adds a patient. Detours grant 1 extra XP.",
      ),
    ),
  );
  if (m.agent != null) {
    page.append(
      node("p", a.persona.name + " · " + tr(game.sites[a.dest].name)),
      node("small",departureText(m)),
      btn(
        L("跟随调查员", "Follow scout"),
        () => {
          selected = i;
          setFollow(true);
          closeDeck();
        },
        "primary",
      ),
    );
    return;
  }
  surveyOrder(v,f,key);
  page.append(
    node(
      "p",
      L("推荐 ", "Suggested  ") +
        a.persona.name +
        " · " +
        tr(a.mind.nature) +
        " / " +
        tr(a.mind.aim) +
        " · " +
        (f.detour ? L("绕行", "Detour") : L("直达", "Direct"))+
        (f.lamp?L(" · 探灯 −1"," · Lamp −1"):""),
    ),
    node(
      "small",
      L(
        "预估已计入天气、体力和航灯。途中灯况可能改变。",
        "Forecast includes weather, stamina and beacon status. Lights may change en route.",
      ),
    ),
  );
  f.estimates.forEach((r, agent) => {
    const person = game.agents[agent],
      row = div("goods", node("b", person.persona.name + " · HP " + person.hp+
        (r.charges==null?"":L(" · 探灯 "," · Lamp ")+r.charges)));
    if (!r.free)
      row.append(node("small", L("执行港口委托中", "On a delivery")));
    else
      [[false,false],[true,false],[false,true],[true,true]].forEach(([detour,lamp]) => {
        const normal = detour ? r.detour : r.direct;
        const eta = lamp ? (detour?r.lit_detour:r.lit_direct) : normal;
        if(lamp && (!r.charges || eta>=normal))return;
        const margin=m.deadline-game.tick-eta;
        const selectedRoute=agent===i && detour===f.detour && lamp===!!f.lamp;
        const credentials=f.strategy ? {generation:game.generation,revision:f.strategy.revision} : {};
        row.append(
          btn(
            (selectedRoute?"★ ":"")+(detour ? L("绕行 ", "Detour ") : L("直达 ", "Direct ")) +
              eta +
              L(" 步", " steps") +
              (margin===0?L(" · 准点"," · on time"):margin<0? L(" · 迟到 "," · late by ")+(-margin):L(" · 提前 "," · early by ")+margin)+
              (lamp ? L(" · 探灯 −1，省 "," · Lamp −1, save ")+(normal-eta)+L(" 步"," steps") : ""),
            async () => {
              if (await command({ action: "Scout", ...key, ...credentials, agent, detour, lamp })) {
                selected = agent;
                setFollow(true);
                chime();
                if (!surveyWaiting()) closeDeck();
              }
            },
            selectedRoute ? "primary" : "",
          ),
        );
      });
    page.append(row);
  });
}
function watchText(i) {
  return [
    L(
      "断开的浮桥|桐伯在涨潮前敲响了码头钟。缆桩还在松动，驳船上的孩子正敲打铁盆。|系牢缆桩|所有港口海路每格最多多耗 1 步|抢回绞盘 · 维修 +1|中转仓",
      "The broken pontoon|Tong rings the pier bell. A mooring post is coming loose. Children on the barge are banging a tin pan.|Secure the post|All sea routes take up to 1 extra step per sea tile|Recover winch · +1 repair|Depot",
    ),
    L(
      "药房窗上的霜|林医师把最后一条毯子裹在病床上。守住炉火，或先把雪地里的病人接回来。|封好药炉|立即冻坏至多 4 株药草，每日再损失至多 3 株|救出值班医师 · 开诊|药圃，或有两株药的诊所",
      "Frost on the windows|Dr Lin covers a bed with the last blanket. Save the furnace or carry in the patients outside.|Seal the furnace|Lose up to 4 herbs now and 3 per day|Reach the duty doctor · open clinic|Garden or a clinic with two herbs",
    ),
    L(
      "第三声矿铃|远叔听见矿井深处传来第三声铃。回声来自支柱另一侧，还有人活着。|加固矿柱|每日损失至多 3 铜|拖回矿车 · 公共铜矿 +2|港内木材至少 12 份",
      "The third bell|Yuan hears a third bell deep in the mine. Someone beyond the broken supports is still alive.|Brace the shaft|Lose up to 3 ore a day|Bring back the cart · +2 shared ore|At least 12 local timber",
    ),
    L(
      "根系下的潮水|阿汐看着整排树根露出泥滩。潮水冲向工棚，旧木筏上还有几户人家。|编好护岸篱|每日冲走至多 3 木|回收漂木 · 公共木材 +3|保留林地",
      "Roots in the tide|Axi sees a tangle of roots above the mud. Water pours toward the shed. Families are still stranded on rafts.|Weave a sea fence|Lose up to 3 timber a day|Salvage driftwood · +3 shared timber|Protected woods",
    ),
    L(
      "会移动的礁石|澄的旧图上是一片深水。现在船底却擦着礁石。信号弹照出了另一艘搁浅的船。|安放航标|驶往琥珀村每格海路最多多耗 1 步|取回测深簿 · 线索 +1|至少 3 条线索或修好船坞",
      "The moving reef|Cheng’s old chart shows deep water. The keel scrapes rock instead. A flare reveals another stranded boat.|Set the buoy|Sailing to Amber takes up to 1 extra step per sea tile|Save the soundings · +1 clue|Three clues or a repaired dock",
    ),
  ][i].split("|");
}
const watchCoord = (p) =>
  p === 26
    ? L("补给", "Supply")
    : p === 25
      ? L("撤离", "Leave")
      : "ABCDE"[p % 5] + (Math.floor(p / 5) + 1);
function watchFlags(n) {
  return (
    [
      n & 1 ? L("设施", "Site") : "",
      n & 2 ? L("物资", "Cache") : "",
      n & 4 ? L("居民", "People") : "",
    ]
      .filter(Boolean)
      .join(" + ") || L("无", "None")
  );
}
function watchRisk(v, i) {
  const r = v?.alerts?.[i];
  return r?.closed != null && !(r.secured & 1) && game.tick < r.closed + 720;
}
function watchResult(r) {
  const line = watchText(r.id);
  return [
    r.advisor != null
      ? travelerName(r.advisor) + L(" 指路", " guided")
      : L("亲自指挥", "Your directions"),
    r.moves.at(-1) === 14
      ? L("到达码头", "Pier reached")
      : L("撤离，未能带回成果", "Evacuated empty-handed"),
    r.secured & 1
      ? line[2] + L(" · 信任 +5", " · +5 trust")
      : L("信任 −3，影响至第 ", "−3 trust · disruption ends at step ") +
        (r.closed + 720) +
        L(" 步 · ", " · ") +
        line[3],
    r.loss ? L("已损失药草 ", "Herbs lost ") + r.loss : "",
    r.secured & 4
      ? L(
          "居民获救 · 信任 +5，候诊最多 −2",
          "People safe · +5 trust, up to 2 fewer patients",
        )
      : L("候诊 +1（上限 10）", "Queue +1 (cap 10)"),
    r.secured & 2 ? line[4] : "",
    r.secured && r.advisor != null ? L("指路者经验 +1", "Guide XP +1") : "",
  ]
    .filter(Boolean)
    .join(" · ");
}
function watchCard(v, w) {
  const r = v.alerts.at(-1),
    line = watchText(w.id);
  const title = ["S", ".", "#", "~", "A", "B", "P", "K", "E"];
  const meaning = [
    L("起点", "Start"),
    L("小径", "Path"),
    L("阻断", "Wall"),
    L("潮水", "Tide"),
    line[2],
    line[4],
    L("救人", "Rescue"),
    L("钥匙", "Key"),
    L("码头", "Pier"),
  ];
  const glyph = ["S", "·", "▥", "≈", "A", "B", "P", "K", "E"];
  const move = async (order) => {
    if (
      order === 25 &&
      !confirm(
        L(
          "立即撤离会放弃本次全部目标。仍然撤离？",
          "Withdraw and lose all objectives from this watch?",
        ),
      )
    )
      return;
    if (
      !(await command({
        action: "Direct",
        id: w.id,
        turn: r.moves.length,
        order,
        instance: v.id,
      }))
    ) {
      await poll();
      draw();
      return;
    }
    if (!game.watch) {
      chime();
      closeDeck();
      return;
    }
    tone(order === 26 ? 520 : [294, 330, 392, 440, 494][order % 5], 0.18);
    draw();
  };
  page.append(
    node(
      "small",
      L("值守队  ", "WATCH  ") + (w.id + 1) + " / 5   ·   " + harborName(w.id),
    ),
    node("h3", line[0]),
    node("p", line[1]),
  );
  const grid = div("watchGrid"),
    legend = div("watchKey"),
    wrap = div("watchWrap");
  const cells = [];
  const preview = [];
  const summary = node("small", "");
  function trace(path) {
    cells.forEach((el, j) => el.classList.toggle("proposed", path.includes(j)));
    summary.textContent = path.length
      ? path.map(watchCoord).join(" → ")
      : L("点击相邻亮格前进。", "Pick a lit neighbor to move.");
  }
  [...w.tiles].forEach((key, j) => {
    const t = title.indexOf(key),
      cost = w.costs[j],
      current = j === w.at,
      at = watchCoord(j);
    const tile = btn(
      "",
      () => move(j),
      "watchCell " +
        [
          "start",
          "trail",
          "stone",
          "tide",
          "safe",
          "chest",
          "family",
          "key",
          "exit",
        ][t],
    );
    tile.disabled = cost == null;
    tile.title = at + " · " + meaning[t] + (cost == null ? "" : " −" + cost);
    tile.setAttribute?.("aria-label", tile.title);
    tile.classList.toggle("here", current);
    tile.classList.toggle("taken", r.moves.includes(j));
    tile.append(
      node("span", at),
      node("b", current ? "◆" : glyph[t]),
      node("em", cost == null ? "" : "−" + cost),
    );
    grid.append(tile);
    cells.push(tile);
  });
  grid.onkeydown = (ev) => {
    const d = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -5, ArrowDown: 5 }[
      ev.key
    ];
    if (d == null || ev.repeat || ev.altKey || ev.ctrlKey || ev.metaKey) return;
    ev.preventDefault();
    const p = w.at + d;
    if (w.costs[p] != null) cells[p].onclick();
  };
  trace(preview);
  const terrain = [
    L(
      "系牢 A 后，缆绳让潮格只耗 1 点。",
      "After A, ropes reduce each tide tile to 1.",
    ),
    L(
      "K 有燃料，首次取回恢复 2 点。点燃 A 后冰面只耗 1 点。",
      "K restores 2 once. Light A to cross ice for 1.",
    ),
    L(
      "带矿车 B 穿越碎轨耗 4 点。可先加固 A。",
      "Broken track costs 4 with cart B unless A is braced.",
    ),
    L(
      "先救 P，渔民会铺木板，泥滩只耗 1 点。",
      "Rescue P first. Fishers lay planks to cross mud for 1.",
    ),
    L(
      "向右顺流耗 1 点。安放 A 后，所有方向均耗 1 点。",
      "Eastbound current costs 1. After A all directions cost 1.",
    ),
  ][w.id];
  legend.append(
    node("b", L("余力 ", "Energy ") + w.left + " · " + watchCoord(w.at)),
    node(
      "small",
      L("已到访　", "Visited   ") +
        watchFlags(w.flags) +
        (w.flags & 8 ? L(" + 钥匙", " + key") : ""),
    ),
    node("small", "A　" + line[2]),
    node(
      "small",
      "P　" +
        L(
          "救人 · 信任 +5，候诊最多 −2",
          "Rescue · +5 trust, up to 2 fewer patients",
        ),
    ),
    node("small", "K → B　" + line[4]),
    node(
      "small",
      L(
        "E　抵达码头才结算。≈ 险地通常耗 2 或 3 点。",
        "E   Reach the pier to keep results. Rough ground ≈ normally costs 2 or 3.",
      ),
    ),
    node("small", terrain),
    node(
      "small",
      L(
        "◆ 当前位置 · ▥ 不通 · S 起点 · 聚焦棋盘后可用方向键",
        "◆ Here · ▥ Blocked · S Start · Focus the board to use arrow keys",
      ),
    ),
  );
  wrap.append(grid, legend);
  page.append(
    wrap,
    summary,
    div(
      "insight",
      L("漏掉 A 的后果持续两天　", "Miss A for a two-day penalty   ") +
        line[3] +
        L("。漏掉 P，候诊 +1。", " · Miss P and the queue grows by 1."),
    ),
  );
  page.append(
    node(
      "small",
      (r.prepared
        ? L("已准备 · 余力 +2　", "Prepared · +2 energy   ")
        : L("准备条件　", "Preparation   ")) +
        line[5] +
        L("，或村民支援", " or active local support"),
    ),
  );
  if (!r.moves.length) {
    const material = [
      L("口粮", "food"),
      L("木材", "timber"),
      L("药草", "herbs"),
      L("铜矿", "ore"),
    ][w.material];
    const equip = btn(
      L(
        "行前补给 · 余力 +3，消耗港内 ",
        "Pack supplies · +3 energy, spend local ",
      ) +
        material +
        " ×2 / " +
        w.stock,
      () => move(26),
      "watchPack",
    );
    equip.disabled = !w.equip;
    page.append(equip);
  }
  page.append(
    node(
      "p",
      L(
        "三位旅人通过信号灯为当地值守队指路。可采纳路线走完全程。★ 为旁观模式的选择。",
        "Travelers signal the local crew. Accept a route to finish. ★ marks the automatic choice.",
      ),
    ),
  );
  w.plans.forEach((plan, i) => {
    if (!plan) return;
    const row = div("watchAdvice");
    row.append(
      node("b", game.agents[i].persona.name + (i === w.leader ? " ★" : "")),
      node(
        "small",
        L("优先 ", "Favors ") +
          watchFlags([1, 2, 4][plan.priority]) +
          L(" · 带回 ", " · Saves ") +
          watchFlags(plan.flags) +
          L(" · 剩余 ", " · Left ") +
          plan.left,
      ),
      btn(
        L("预览", "Preview"),
        () => {
          trace(plan.path);
          grid.scrollIntoView?.({ block: "nearest" });
        },
        "watchPreview",
      ),
      btn(L("采纳", "Accept"), () => move(27 + i), "watchAccept"),
    );
    page.append(row);
  });
  if (!w.plans.some(Boolean))
    page.append(
      node(
        "p",
        L(
          "余力已不足以抵达，请撤离。",
          "The pier is out of reach. Withdraw now.",
        ),
      ),
    );
  page.append(btn(L("撤离", "Withdraw"), () => move(25), "watchLeave"));
  if (!v.auto) cells.find((c) => !c.disabled)?.focus?.({ preventScroll: true });
}
const boatLabels = () => [L("药箱先行","Medicine first"), L("灯芯先行","Wick first"),
  L("协商","Negotiate"), L("双船","Two boats")];
function wordStatus(v) {
  const w = v.word, talk = game.crossingTalk;
  if (!w || !talk) return;
  const cargoName = w.courier===1 ? L("药箱","medicine") : L("灯芯","wick");
  const names = w.names.map(tr);
  const result = talk.mended != null ? L("曾误期，领队及时接应，信任 +8","Late, then rescued by the guide. Trust +8 after rescue")
    : talk.kept == null ? L("等候风暴结算","Awaiting the storm")
    : talk.kept ? L("按时抵达，信任 +6","On time · Trust +6") : L("错过风暴期限，信任 −6","Missed the storm deadline · Trust −6");
  const text = talk.mended!=null ? L("我没忘记那次迟到。可我发出信号时，你真的来了。","I remember the delay. I also remember who came when I called.")
    : talk.kept===true ? L("你守住了承诺。若有人遇险，我愿意出力。","You kept your word. I'll help if someone is in danger.")
    : talk.kept===false ? L("说好的时间已经过了。我会记得。","The hour passed without us. I won't forget.")
    : L("我会记得你答应的时间。","I'll hold you to that deadline.");
  page.append(div("wordReceipt",
    node("small",L("码头之约","Dockside promise")+" · E06 #"+w.tick+"　"+names[0]+" → "+names[1]),
    node("b",cargoName+" · "+result),
    node("span",names[1]+L("　「","　“")+text+L("」","”")),
    node("small",(w.deadline==null ? L("分船后核对抵达时间。","Arrival is checked after dispatch.") :
      L("期限 #","Due #")+w.deadline+"　"+L("预计抵达 #","ETA #")+v.fleet.eta[w.courier-1])+
      (talk.mended!=null ? L("　失约 −6，补救 #","　Breach −6 · Rescue #")+talk.mended : "")),
    node("small",L("当前对领队信任 ","Current trust in guide ")+v.people[w.courier].trust[0])));
}
function recoveryPanel(v,offers){
  const job=v.recovery;
  if(!job&&!offers?.length)return;
  const plan=job?.plan||offers[0].plan;
  const title=work=>work==="pier"?L("修复商埠","Rebuild the pier"):
    work==="rounds"?L("流动巡诊","Mobile clinic"):L("不参与","Sits out");
  const panel=div("recoveryPanel",node("strong",L("灾后重建","Storm recovery")+
    (job?" · "+title(plan.work):L(" · 可选"," · Optional"))));
  panel.append(node("small","#"+plan.tick+" · "+(plan.route?L("母港通航","Home route open"):L("母港受损","Home route damaged"))+
    L(" · 候诊 "," · Waiting ")+plan.waiting+L(" · 当地草药 "," · Local herbs ")+plan.stock+
    (plan.clinic?L(" · 诊所已开"," · Clinic open"):L(" · 诊所未开"," · Clinic closed"))),
    node("small",plan.votes.map((vote,i)=>travelerName(i)+" · "+title(vote)).join("　/　")));
  if(job){
    const pier=plan.work==="pier";
    panel.append(node("small",L("公账已付 ","Paid from shared stores ")+cargo(plan.cost)+
      (job.opening?L(" · 完工 #"," · Completed #"):L(" · 预计完工 #"," · Ready at #"))+plan.ready));
    if(job.opening){
      const o=job.opening;
      panel.append(node("b",pier?(o.route?L("航线已通，商埠开始营业。","Route already open. Pier now trading."):
        L("母港航线已恢复。","Home route restored.")):
        o.queue?L("开诊时救治 1 人，候诊 ","First visit treated 1. Queue ")+o.queue+" → "+(o.queue-1):
        L("开诊时无人候诊，随队草药 1 株入库。","No patients at opening. Stored the team's herb.")));
    }
    for(const d of job.days){
      let line="#"+d.tick+" · ";
      if(d.charter)line+=charterReceipt(d.charter)+" · ";
      if(d.ferry)line+=L("已计入药船 ","Ferry accounted for · ")+d.ferry.qty+L(" 株 · "," herbs · ");
      if(pier)line+=L("商埠现金 ","Pier funds ")+d.cash+" → "+(d.cash+d.amount);
      else if(!d.amount)line+=d.stock<=8?L("保留药草储备，未出诊。","Reserve protected. No trip."):
        L("无候诊或补药需求。","No patients or shortages.");
      else{
        line+=(d.queue?L("出诊 · ","Visit · "):L("补药 · ","Restock · "))+
          (d.from===d.to?harborName(d.from):harborName(d.from)+" → "+harborName(d.to))+
          L(" · 携药 "," · Herbs carried ")+d.amount;
        if(d.arrival==null)line+=L(" · 预计抵达 #"," · Due #")+d.eta;
        else{
          const treated=Math.min(d.amount,d.arrival);
          line+=L(" · 抵达 #"," · Arrived #")+d.eta+L(" · 候诊 "," · Waiting ")+d.arrival+" → "+(d.arrival-treated)+
            L(" · 入库 "," · Stored ")+(d.amount-treated);
        }
      }
      panel.append(node("small",line));
    }
    const offset=pier?0:180;
    const next=360*(Math.floor((plan.ready-offset)/360)+1+job.days.length)+offset;
    panel.append(node("small",job.days.length===3?
      (!pier&&job.days[2].arrival==null?L("末班巡诊在途","Last clinic team en route"):L("三次班次已结算","All three shifts settled")):
      L("下一班 #","Next shift #")+next+" · "+job.days.length+" / 3"));
  }else{
    panel.append(node("small",L("一支施工队，只选一项。第十幕结束前可开工，与剧情共用物资。",
      "One crew, one project. Start before E10 ends. Story choices draw on the same supplies.")));
    const actions=div("actions"),epoch=game.generation;
    let pending=false;
    for(const {plan:p,enabled} of offers){
      const row=div("insight",node("b",title(p.work)+" · "+(p.ready-p.tick)+L(" 步"," steps")),
        node("small",p.work==="pier"?L("修通母港航线。随后三个清晨各补商埠现金 6 金，上限 360，不进公账。",
          "Restore the home route. Add up to 6 gold to local trading funds at each of the next three dawns, capped at 360."):
          L("开诊时救治 1 人或将药草入库。随后三班在晨间结算后 180 步出诊。先计入在途药船，优先本港，其次是剩余候诊最多的港口。无人候诊时为库存低于 6 株的港口补药。每班最多带 2 株，供药港留 8 株。",
          "Treat one at opening or store the herb. Three shifts run 180 steps after dawn. After accounting for ferries, serve this port first, then the longest remaining queue. If none, restock a port below 6 herbs. Carry up to 2 and leave 8 behind.")));
      const choose=btn((enabled?L("查看开工费用 · ","Review cost · "):L("物资不足 · ","Need supplies · "))+cargo(p.cost),()=>{
        if(pending)return;
        const ok=btn(L("确认开工","Start work"),async()=>{
          if(pending||epoch!==game.generation||v.id!==game.voyage?.id)return;
          pending=true;
          ok.disabled=true;
          try{
            if(!await command({action:"Recovery",generation:epoch,instance:v.id,revision:v.revision,plan:p}))await poll();
            if(journal.open)draw();
          }finally{pending=false;ok.disabled=false;}
        },"startRecovery");
        actions.replaceChildren(node("b",title(p.work)+L(" · 扣公账 "," · Spend ")+cargo(p.cost)+L(" · 完工 #"," · Ready #")+p.ready),
          ok,btn(L("取消","Cancel"),()=>{if(!pending)actions.replaceChildren();},"cancelRecovery"));
      },"reviewRecovery");
      choose.dataset.work=p.work;
      choose.disabled=!enabled;
      row.append(choose);
      panel.append(row);
    }
    panel.append(actions);
  }
  page.append(panel);
}
function stormStudy(v){
  const log=v.storm_log,routes=game.stormReview,actual=v.history[6].choice;
  const box=div("stormStudy"),body=div("studyBody"),picks=div("studyPicks"),chart=div("studyChart");
  const toggle=btn(L("复盘派船","Compare sailings"),()=>{
    body.hidden=!body.hidden;
    toggle.setAttribute("aria-expanded",String(!body.hidden));
    if(!body.hidden){
      render();
      toggle.scrollIntoView({block:"start"});
    }
  },"studyOpen");
  body.hidden=true;
  toggle.setAttribute("aria-expanded","false");
  box.append(toggle,body);
  const max=log.deadline-log.tick,delay=node("input",""),time=node("span","");
  delay.type="range";delay.min="0";delay.max=String(max);delay.step="1";delay.value="0";
  const label=node("label","");
  label.append(time,delay);
  const at=L("截止 #","Cutoff #")+log.deadline;
  const cargo=[L("药箱","Medicine"),L("灯芯","Wick")];
  let plan=actual;
  const buttons=boatLabels().map((name,i)=>{
    const b=btn(name+(i===actual?L(" · 实际"," · Actual"):""),()=>{
      plan=i;render();
    },"studyPlan");
    b.disabled=!routes[i];
    picks.append(b);
    return b;
  });
  const reset=btn(L("回到实际航次","Reset to actual"),()=>{
    plan=actual;delay.value="0";render();
  },"studyReset");
  chart.setAttribute("aria-live","polite");
  function render(){
    const wait=+delay.value,real=plan===actual&&!wait;
    time.textContent=L("假设晚出发 ","Delay departure by ")+wait+L(" 步 · 出航 #"," ticks · Depart #")+(log.tick+wait);
    buttons.forEach((b,i)=>b.setAttribute("aria-pressed",String(i===plan)));
    const eta=routes[plan].map(n=>n+wait);
    const on=eta.map(t=>t<=log.deadline);
    const result=div("studySummary",node("strong",(real?L("实录","Actual"):L("推演","What if"))+" · "+at+" · "+on.filter(Boolean).length+L("/2 准时","/2 on time")));
    const scale=Math.max(115,Math.max(...eta)-log.tick);
    const locate=t=>(t-log.tick)*100/scale+"%";
    const lanes=eta.map((t,i)=>{
      const margin=log.deadline-t;
      const status=margin===0?L("压线抵达","At cutoff"):margin>0?
        L("提前 ","Early by ")+margin:L("迟到 ","Late by ")+(-margin);
      const track=div("studyTrack",div("studyWake"),div("studyHull"),div("studyCut"));
      track.style.setProperty("--depart",locate(log.tick+wait));
      track.style.setProperty("--arrival",locate(t));
      track.style.setProperty("--cutoff",locate(log.deadline));
      track.setAttribute("aria-hidden","true");
      const line=div("studyLane"+(on[i]?"":" delayed"),
        node("b",cargo[i]+" · #"+t+" · "+status),track);
      if(!real)line.append(node("small",L("实际抵达 #","Actual arrival #")+v.fleet.eta[i]));
      line.append(node("span",i===0?
        (on[i]?L("诊所清空候诊队伍","The clinic clears its queue."):L("岸上支援前，候诊增加 3 人","Three join the queue before shore aid.")):
        (on[i]?L("母港航线畅通","The home route stays open."):L("母港航线受损","The home route takes damage."))));
      return line;
    });
    if(v.word){
      const who=v.word.courier;
      result.append(node("span",travelerName(who)+(on[who-1]?L(" · 守约"," · Promise kept"):L(" · 失约"," · Promise broken"))));
    }
    chart.replaceChildren(result,...lanes);
  }
  delay.oninput=render;
  body.append(node("b",L("快船给谁？","Who gets the fast boat?")),picks,
    node("small",routes[3]?L("双船多用一艘备用船。","The second boat uses up your spare skiff."):L("本次记录无法确认可用备用船。","No usable spare confirmed in this log.")),
    label,chart,node("small",L("虚线是截止时刻。只推算航程与截止影响，沿用出航时的协商结果。岸上救援见实录。拖动不会改变世界。","The dashed line marks the cutoff. Estimates keep the original vote and exclude shore aid. This does not change your world.")),reset);
  return box;
}
function stormReceipt(v){
  const log=v.storm_log, route=v.history[6]?.choice;
  if(!log||route==null)return;
  const r=log.result, labels=boatLabels();
  const panel=div("stormReceipt",node("strong",L("风暴航次 · ","Storm sailing · ")+labels[route]),
    node("small","#"+log.tick+L(" 出航 · 截止 #"," departure · Cutoff #")+log.deadline+
      L(" · 出航时候诊 "," · Waiting at departure ")+log.queue));
  if(r&&game.stormReview)panel.append(stormStudy(v));
  log.voices.forEach((s,i)=>{
    const row=div("insight",node("b",travelerName(i)+" · "+labels[s.plan]+(s.plan===route?
      L(" · 采纳"," · Chosen"):L(" · 未采纳"," · Passed over"))),
      node("small",L("当时对 ","Trust in ")+travelerName(s.peer)+" "+s.trust));
    if(i>0){
      const j=i-1;
      const outcome=!r?L("等待风暴结算","Awaiting cutoff"):v.fleet.on_time[j]?
        L("按时送达，无需补救","On time. No backup needed."):
        !s.willing?L("误期 · 个人禁令，未请求支援","Late · Personal rule prevented a request."):
        !r.used[j]?L("误期 · 当地库存不足","Late · No local stock."):
        j===0?L("误期 · 消耗当地草药 1 株，候诊 ","Late · Used 1 local herb. Queue ")+r.waiting+" → "+(r.waiting-1):
        L("误期 · 当地木材 −1，临时浮标有效至 #","Late · Used 1 local timber. Marker until #")+(log.deadline+180);
      row.append(node("small",L("抵达 #","Arrival #")+v.fleet.eta[j]+" · "+outcome));
    }
    panel.append(row);
  });
  page.append(panel);
}
function shorePreview(v,p,view){
  const storm=game.crossingTalk?.storm;
  if(!storm)return;
  p.on_time.forEach((ok,j)=>{
    if(ok)return;
    const s=storm.voices[j+1], stock=j===0?v.ports[1].stock[2]:v.ports[0].stock[1];
    const action=!s.willing?L("个人禁令，不请求岸上支援。","Personal rule prevents a shore request."):
      j===0?L("若误期，请诊所用 1 株草药先救治 1 人。现有 ","If late, ask the clinic to treat one person with 1 herb. Stock ")+stock:
      L("若误期，请岸上用 1 份木材设浮标，母港 180 步内免航线损坏绕行。现有 ","If late, use 1 local timber for a marker. Avoid home route damage delays for 180 steps. Stock ")+stock;
    view.append(div("shorePreview",node("b",travelerName(j+1)),node("span",action)));
  });
  if(p.on_time.includes(false))view.append(node("small",L("按截止时的当地库存结算，误期仍记入承诺。","Local stock at cutoff applies. Late promises still count as broken.")));
}
function dockVoices(v, inspect) {
  const talk=game.crossingTalk;
  if (!talk?.voices.length) return;
  const board=div("dockVoices"), prompt=div("dockChoice");
  const storm=talk.storm;
  if(storm&&inspect){
    const s=storm.voices[0];
    const reason=v.word?L("我想守住码头的承诺。","I want to keep my word at the pier."):
      s.plan===3?L("启用备用船，保住两趟航次。","Use the skiff to protect both arrivals."):
      s.plan===0?L("诊所等不起了。","The clinic cannot wait."):
      s.plan===1?L("没有候诊者，先守住航道。","No queue. Secure the channel first."):
      L("让两位送货人按约定协商。","Let the couriers negotiate.");
    const lead=div("dockVoice",node("strong",travelerName(0)+L(" · 领队"," · Guide")),
      node("small",L("候诊 ","Waiting ")+storm.queue+L(" · 对送药人信任 "," · Trust in medicine courier ")+s.trust),
      node("span",reason),btn(L("试排 · ","Preview · ")+boatLabels()[s.plan],()=>inspect(s.plan),"guidePreview"));
    lead.style.setProperty("--member",colors[0]);
    board.append(lead);
  }
  const epoch=game.generation;
  let sending=false;
  for (const x of talk.voices) {
    const i=x.agent, who=travelerName(i), med=i===1;
    const cargoName=med ? L("药箱","medicine") : L("灯芯","wick");
    const plea=med ? (x.bid ? L("我答应过林医师。那孩子还在等药。","I gave Dr Lin my word. The child is waiting.")
      : L("天一黑，病人就得再熬一夜。","After dark the patients face another night."))
      : (x.bid ? L("铜都赊来了，可不能让航灯熄灭。","We borrowed copper. We can't let the beacon go dark.")
        : L("风暴一到，暗礁前就只剩这盏灯。","When the storm hits, that light is all the ships have."));
    const opinion=x.plan===3 ? L("用掉备用船，谁都不用等。","Use the skiff. Nobody has to wait.")
      : x.plan===2 ? L("按约定协商，我愿意听听对方的理由。","Let's negotiate. I'll hear the other courier out.")
      : med ? L("快船请留给药箱。","Save the fast boat for the medicine.") : L("先送灯芯，别让商船绕航。","Take the wick first. Spare the convoy a detour.");
    const card=div("dockVoice",node("strong",who+" · "+cargoName),
      node("small",tr(x.nature)+" · "+(x.anxious?L("担忧","Worried"):L("沉着","Steady"))+" · "+L("对领队信任 ","Trust in guide ")+x.trust),
      node("span",plea+" "+opinion));
    card.style.setProperty("--member",colors[i]);
    if(storm)card.append(node("small",L("对同伴信任 ","Trust in fellow courier ")+storm.voices[i].trust));
    if (inspect) card.append(btn(L("试排 · ","Preview · ")+boatLabels()[x.plan],()=>inspect(x.plan),"dockPreview"));
    if (talk.canSign) card.append(btn(L("考虑答应","Consider promising ")+who,()=>{
      if(sending)return;
      const commit=btn(L("确认向","Give my word to ")+who+L("承诺",""),async()=>{
        if(sending || game.generation!==epoch || game.voyage?.id!==v.id || !game.crossingTalk?.canSign)return;
        sending=true;commit.disabled=true;
        const ok=await command({action:"GiveWord",instance:v.id,generation:epoch,revision:v.revision,courier:i});
        if(!ok){sending=false;commit.disabled=false;await poll();}
      },"wordCommit");
      prompt.replaceChildren(node("strong",L("保证","Promise to deliver the ")+cargoName+L("在风暴前抵达"," by the storm")),
        node("small",L("只能向一人承诺，确认后不能撤回。准时信任 +6，迟到 −6。下幕仍可自由分船。",
          "One binding promise. On time +6 trust, late −6. You still choose the boat next scene.")),
        div("actions",commit,btn(L("取消","Cancel"),()=>{if(!sending)prompt.replaceChildren();},"wordCancel")));
    },"wordConsider"));
    board.append(card);
  }
  page.append(node("b",storm?L("风暴前的三种意见","Three voices before the storm"):L("码头上的两种声音","Two voices on the pier")),board,prompt);
  if(talk.canSign)page.append(node("small",L("承诺可选。直接处理下方账目就不作保证。","Optional. Settle the ledger below to continue without a promise.")));
}
function crossingBoard(v) {
  const labels = [L("药箱先行","Medicine"), L("灯芯先行","Wick"),
    L("协商","Negotiate"), L("双船","Two boats")];
  const crew = game.agents.slice(1,3).map(a=>tr(a.persona.name));
  const card = div("crossingBoard"), picks = div("actions"), view = div("crossingView");
  const routes = labels.map((title,i) => btn(title,()=>inspect(i),"routePick"));
  function inspect(i) {
    const {crossing:p,enabled,cost} = game.options[i];
    routes.forEach((b,j) => b.className = i===j ? "routePick current" : "routePick");
    view.replaceChildren();
    for(const [j,t] of p.eta.entries()) {
      const lead = p.deadline-t;
      const cause = j===0
        ? (p.scores[j]>3 ? L("我答应了林医师。","I gave Dr Lin my word.") : L("病人还在等。","Patients are waiting."))
        : (p.scores[j]>3 ? L("我借了铜，得点亮灯。","I borrowed copper to light the way.") : L("船队看不清暗礁。","The reef is hard to see."));
      const outcome = j===0
        ? (p.on_time[j] ? L("诊所开门","Clinic opens") : L("病人 +3","Patients +3"))
        : (p.on_time[j] ? L("航线畅通","Safe passage") : L("商队绕航","Convoy detours"));
      view.append(div(p.on_time[j] ? "berth" : "berth late",
        node("b",crew[j]+" · "+(j===0?L("药箱","Medicine"):L("灯芯","Wick"))+"　"+p.scores[j]),
        node("span",cause),
        node("small","#"+t+" · "+(lead===0?L("准点","on time"):lead>0?
          L("提前 ","early by ")+lead:L("迟到 ","late by ")+(-lead))),
        node("b",outcome)));
    }
    const fast = crew[p.winner], slow = crew[1-p.winner];
    const account = i===2 ? (p.yielded
        ? fast+L(" 将欠 "," will owe ")+slow+L(" 一次人情，信任 +6。"," a favor. Trust +6.")
        : slow+L(" 将向 "," will repay ")+fast+L(" 还一次人情。"," one favor."))
      : i===3 ? L("消耗一艘备用船。","Uses one skiff.")
      : L("直接指定，不增减人情。","Direct order. Favors unchanged.");
    view.append(node("strong",account));
    shorePreview(v,p,view);
    if(v.word && enabled){
      const kept=p.on_time[v.word.courier-1];
      view.append(node("strong",tr(v.word.names[1])+" · "+(kept
        ? L("预计兑现，信任 +6","Expected on time · Trust +6")
        : L("预计失约，信任 −6","Expected late · Trust −6"))));
    }
    if(!enabled) view.append(node("small",i===3&&!v.boats ? L("没有可用的备用船。","No spare skiff.") :
      L("需备齐物资　","Supplies needed　")+cargo(cost)));
  }
  picks.append(...routes);
  card.append(node("b", L("试排航次 · 风暴 #","Compare sailings · Storm #")+game.options[0].crossing.deadline),
    node("small",L("切换预演不消耗物资。在下方正式下令。","Preview freely. Give the actual order below.")), picks,view);
  dockVoices(v, inspect);
  inspect(v.word ? game.recommended : 2);
  page.append(card);
}
function visitKit(i) {
  return [L("照护","Care"),L("送药","Herbs"),L("搭诊棚","Field clinic")][i];
}
function visitLine(r) {
  return game.agents[r.agent].persona.name+" → "+harborName(r.port)+" · "+visitKit(r.kit)+
    L(" · 候诊 "," · Queue ")+r.before+" → "+(r.before-r.served)+
    L(" · 信任 +"," · Trust +")+r.trust+(r.repeat?L(" · 老相识"," · Familiar face"):"")+
    (r.opened?L(" · 诊所开放"," · Clinic open"):"");
}
function roundsPanel(v,info) {
  const {row,plans,returning}=info, turn=row.visits.length, generation=game.generation;
  const paper=div("roundsPaper"), title=div("roundsTitle");
  paper.id="clinicRounds";
  const heading=L("绿太阳巡诊","Green Sun rounds");
  const chapter=[2,10,19].indexOf(v.event);
  const script=[
    L("林医师摊开孩子的画。太阳背面，是三个村子写来的求助。","On the back of a child's green sun, Dr Lin finds requests from three villages."),
    v.fleet?.on_time?.[0]===false
      ?L("药箱晚了一夜，松针湾又来了一位病人。林医师把旧来信也摊开了。","The late medicine means one more patient at Pine Bay. Dr Lin unfolds the old letters.")
      :L("林医师把画裁成三张排班卡。有人还记得上次帮忙的旅人。","Dr Lin cuts the drawing into three shift cards. Some villagers still remember who helped."),
    L("孩子已经能自己写信了。「这次让我给诊棚带路吧。」","The child can write now. “Let me show you the way to the clinic this time.”"),
  ][chapter];
  title.append(node("strong","☀  "+heading+"   "+(chapter+1)+"/3"),node("b",L("排班 ","Shifts ")+turn+"/2"));
  paper.append(title,node("p",script));
  if(info.clinic!=null)paper.append(node("b",harborName(info.clinic)+L(" 的巡诊棚将留到下一季。"," keeps its clinic next season.")));
  if(returning!=null)paper.append(node("b",harborName(returning)+L(" 上次没排上班，这次多一人求助。"," missed the last rota. One more person needs help.")));
  for(const r of row.visits)paper.append(node("small","✓ "+visitLine(r)));
  if(turn===2){
    const missed=row.ports.find(p=>!row.visits.some(r=>r.port===p));
    paper.append(node("strong",harborName(missed)+(chapter===2?L(" 本次未排班，可在集市查看。"," missed this rota. Check the market."):L(" 下次优先来信。"," will write first next time."))));
    page.append(paper);
    return;
  }
  const start=btn(turn?L("第二班安排","Second shift"):L("试排两班 · 可跳过","Plan two shifts · Optional"),()=>{body.hidden=!body.hidden;start.setAttribute?.("aria-expanded",String(!body.hidden));});
  const body=div("roundsBody"), ports=div("roundsPorts"), suggestions=div("roundsAdvice"), options=div("roundsPlans"), review=div("roundsReview");
  body.hidden=!turn;
  start.setAttribute?.("aria-expanded",String(!body.hidden));
  review.setAttribute?.("aria-live","polite");
  body.append(node("small",L("旅人给当地队伍指路。每人、每港限一班。第一次确认时，三港同时登记病人。继续主线会结束排班。","Travelers coordinate local teams. One shift per person and port. Confirming the first shift registers patients at all three ports. Continuing the story ends this rota.")));
  body.append(node("small",L("照护免费，送药耗 1 药，搭棚耗 2 木并开放诊所。原人回访最多多照护 1 人，信任额外 +1。","Care is free. Herbs cost 1 herb. A clinic costs 2 wood and stays open. Returning helpers can see one extra patient and earn 1 more trust.")));
  body.append(node("small",L("同一旅人回访计入盟约援助。搭棚后最先完成这种回访的港口，下季保留诊所，信任 +4。","Repeat visits count toward the alliance. The first field clinic with a returning helper stays open next season with +4 trust.")));
  body.append(ports,node("b",L("旅人的建议","Traveler proposals")),suggestions,options,review);
  let chosen=plans.find(p=>p.recommendation)??plans[0];
  const select=plan=>{chosen=plan;render();};
  function render(){
    ports.replaceChildren();suggestions.replaceChildren();options.replaceChildren();review.replaceChildren();
    row.ports.forEach((p,j)=>{
      const available=plans.filter(x=>x.port===p);
      const used=row.visits.some(r=>r.port===p);
      const el=btn(harborName(p),()=>select(available.find(x=>x.agent===chosen?.agent&&x.kit===chosen?.kit)??available[0]),chosen?.port===p?"picked":"");
      el.append(node("small",used?L("已安排","Assigned"):L("候诊 ","Queue ")+v.ports[p].patients+(turn?"":" + "+row.arrivals[j])));
      el.disabled=!available.length;
      ports.append(el);
    });
    for(const [i,a] of game.agents.entries()){
      const p=plans.find(x=>x.agent===i&&x.recommendation);
      if(!p)continue;
      const el=btn(a.persona.name+" → "+harborName(p.port)+" · "+visitKit(p.kit),()=>select(p),chosen===p?"picked":"");
      el.append(node("small",L("预计照护 ","Can see ")+p.served+L(" 人 · 信任 +"," · Trust +")+p.trust+(p.repeat?L(" · 回访"," · Return visit"):"")));
      suggestions.append(el);
    }
    if(!chosen){review.append(node("small",L("没有可排班的旅人。请检查委托和个人禁令，或继续主线。","No helpers available. Check contracts and personal restrictions, or continue the story.")));return;}
    const helpers=div("roundsOptions"), kits=div("roundsOptions");
    game.agents.forEach((a,i)=>{
      const candidate=plans.find(x=>x.agent===i&&x.port===chosen.port&&x.kit===chosen.kit);
      const b=btn(a.persona.name,()=>select(candidate),i===chosen.agent?"picked":"");
      b.disabled=!candidate;helpers.append(b);
    });
    for(let i=0;i<3;i++){
      const candidate=plans.find(x=>x.agent===chosen.agent&&x.port===chosen.port&&x.kit===i);
      const b=btn(visitKit(i),()=>select(candidate),i===chosen.kit?"picked":"");
      b.disabled=!candidate;kits.append(b);
    }
    options.append(node("b",L("自选协调人和物资","Choose helper and supplies")),helpers,kits);
    const plan=chosen;
    const send=btn(L("确认第 ","Confirm shift ")+(turn+1)+(en?"":" 班")+"  ·  "+(cargo(plan.cost)||L("免费","Free")),async()=>{
      send.disabled=true;
      const ok=await command({action:"Visit",instance:v.id,generation,event:v.event,turn,
        agent:plan.agent,port:plan.port,kit:plan.kit});
      if(ok){chime();document.getElementById("clinicRounds")?.scrollIntoView?.({block:"nearest"});}
      else{send.disabled=false;await poll();}
    },"primary");
    review.append(node("strong",visitLine(plan)),send);
  }
  render();
  paper.append(start,body);
  page.append(paper);
}
function postPrize(k) {
  return ["",L("药草 +2","2 herbs"),L("铜矿 +2","2 ore"),L("木材 +3","3 timber"),L("海图 +1","1 chart")][k];
}
function postDue(e) {return e===1?10:19;}
function postTitle(e) {
  return e===1?L("桐伯的黑蜡封","Tong’s black wax seal"):e===11?L("船底的两行字","Two lines on the hull"):L("指北针的另一端","The other end of the compass");
}
function postReceipt(m) {
  const o=m.second, timely=m.arrived<=m.first.deadline;
  const redirected=m.first.port!==o.port;
  const b=div("postReceipt",node("b",code(m.event)+"　"+postTitle(m.event)+" · "+tr(game.agents[m.agent].persona.name)),
    node("span",harborName(m.first.port)+(redirected?" → "+harborName(o.port):L(" · 按原路"," · Stayed on course"))+
      (o.light?L(" · 信号灯 −1 铜"," · Light −1 ore"):"")+(m.automatic?L(" · 旅人自决"," · Courier’s choice"):"")),
    node("small",L("原估 #","First ETA #")+m.first.eta+L(" · 岸边修订 #"," · Revised #")+o.eta+
      L(" · 实到 #"," · Arrived #")+m.arrived+L(" · 截止 #"," · Due #")+o.deadline),
    node("strong",timely?L("准时 · 信任 +3，计入互助港","On time · +3 trust, counts as a helped port"):
      L("迟到 · 信任 +1，错过回程物资","Late · +1 trust, no return cargo")));
  b.append(node("small",code(postDue(m.event))+"　"+(m.answered!=null?
    (timely?L("回信已到账 · ","Received · ")+postPrize(o.port):L("只收到一张回执。","Only a receipt came back.")):
    (timely?L("决定后将收到 ","After the decision, expect ")+postPrize(o.port):L("等待回执","Awaiting receipt")))));
  if(m.answered!=null){
    const reply=timely?["",
      L("林医师夹了一小枝薄荷。「夜班的人都平安回家了。」","Dr Lin tucked in a mint sprig. “Everyone on the night shift got home.”"),
      L("回信带着矿尘。「钟声响起来的时候，我们刚巧撤完最后一班。」","There’s ore dust on the note. “The last shift got clear just as the bell rang.”"),
      L("阿汐画了三根浮木。「你那张纸，比我们的船先到。」","Axi drew three planks. “Your scrap of paper got here before the boat.”"),
      L("澄把罗盘上的划痕连成航线。「祭坛边还有一条退路。」","Cheng traced the scratches into a route. “There’s another way out by the altar.”")][o.port]:
      L("「船走了。我们把信贴在门口，下一班人也能读到。」","“The boat had sailed. We pinned your letter to the door for the next shift.”");
    b.append(node("span",reply));
  }
  return b;
}
function postPanel(v,p) {
  const m=p.active?v.mail.at(-1):null;
  const paper=div("postPaper");
  const heading=div("postHead",node("small","✉　"+L("潮邮","TIDE POST")+"   /   "+code(v.event)),node("strong",postTitle(v.event)));
  paper.append(heading);
  if(m&&!p.signal){
    const o=m.second??m.first;
    paper.append(node("p",tr(game.agents[m.agent].persona.name)+" → "+harborName(o.port)+
      L(" · 预计 #"," · ETA #")+o.eta+L(" · 截止 #"," · Due #")+o.deadline),
      node("small",m.second?L("信件已封好，抵达后继续主线。","Sealed. The main decision returns on arrival."):
        L("抵达信号点时会再问你一次。","The courier will ask again at the signal post.")),
      btn(L("跟随送信人","Follow courier"),()=>{selected=m.agent;setFollow(true);closeDeck();show();},"primary"));
    page.append(paper);return;
  }
  const body=div("postBody");
  const storyLine=v.event===1?L("桐伯把潮位抄了两遍，却只剩一枚防水蜡封。送往药圃，还是让铜矿队先收工？",
    "Tong copied the tide table twice, but has one waterproof seal left. Warn the herb beds or the copper crews?"):
    v.event===11?L("阿汐从船底揭下一张干燥的货单。木场和药房都在等船，先让哪边备货？",
      "Axi peels a dry manifest from the keel. Should the mill or the dispensary prepare its cargo?"):
      L("失散船员把暗礁方位刻在罗盘背面。送给绘图人，还是先让伐木队认准回港的路？",
        "The survivors scratched a reef bearing on a compass. Send it to the cartographer or guide the timber crew home?");
  if(!m){
    const expand=btn(L("比较送信路线 · 可跳过","Compare routes · Optional"),()=>{
      body.hidden=!body.hidden;expand.setAttribute?.("aria-expanded",String(!body.hidden));
    },"postOpen");
    expand.setAttribute?.("aria-expanded","false");body.hidden=true;
    paper.append(expand);
    body.append(node("p",storyLine),node("small",L("只送一处。占用一名旅人，其他人照常行动。送达后回到这封主线来信。直接选下方主线可跳过。",
      "One destination. Your courier leaves their routine while the others keep working. Return here on delivery, or skip by making the main choice below.")));
  }else{
    body.append(node("p",tr(game.agents[m.agent].persona.name)+L(" 举起信号旗。原定 "," raises a flag. Original destination ")+harborName(m.first.port)+
      L("，原估 #"," · ETA #")+m.first.eta+L("。现在可以转投。"," · You can redirect now.")),
      node("small",L("点亮信号免去余下海路的额外等待，花公用铜矿 1。切换旁观只会选免费路线。",
        "A signal light skips extra sea delays for 1 shared ore. Auto chooses only a free route.")));
  }
  const rows=div("postRoutes"),preview=div("postReview");
  preview.setAttribute?.("aria-live","polite");
  const buttons=[];
  const options=p.offers;
  const label=o=>harborName(o.port)+(o.light?L(" · 点灯"," · Light"):L(" · 常规"," · Plain"));
  function inspect(o) {
    for(const [b,opt] of buttons){
      b.className="postRoute"+(o===opt?" picked":"");
      b.setAttribute?.("aria-pressed",String(o===opt));
    }
    const a=game.agents[o.agent];
    const alternative=options.find(x=>x.agent===o.agent&&x.port!==o.port&&!x.light);
    const lead=o.deadline-o.eta;
    const note=["",L("心愿点名了这里。","My wish names this place."),L("我上次在这里准时交过信。","I made the tide here before."),
      L("我会少走险路，也算上扎营时间。","I weigh rough crossings and rest stops."),
      L("我会先看诊所门口有多少人在等。","I look at the clinic queue first."),
      L("我惦记着矿道和礁石边的线索。","The mines and reefs may hold clues."),
      L("我愿意试险路，尤其是木场那一带。","I’ll risk a hard crossing, especially for the mill."),
      L("我偏爱能带回矿石或木材的航线。","I favor routes that bring ore or timber."),
      L("两条免费路线中，只有这一条预计赶得上。","Only this free route is forecast to make the tide.")];
    const delta=alternative?alternative.eta-o.eta:0;
    const why=o.pick?note[o.reason]:o.light?L("点灯用公仓的铜，可能影响修船。","The light uses ore you may need for repairs."):
      L("这条路线由你指定。","This is your override.");
    const commit=btn(!m?L("交给这位旅人","Hand over the seal"):o.light?L("点灯出发 · 铜矿 −1","Light the way · −1 ore"):
      o.port===m.first.port?L("照原路送达","Stay on course"):L("改送这里","Redirect here"),async()=>{
      commit.disabled=true;
      if(await command({action:"Post",instance:v.id,generation:game.generation,offer:o})){
        selected=o.agent;setFollow(true);
        if(game.post?.signal||game.voyage?.waiting)showDeck(0);else closeDeck();
      }else{commit.disabled=false;await poll();}
    },"postCommit");
    preview.replaceChildren(node("b",tr(a.persona.name)+" → "+label(o)+" · "+L("体力 ","Stamina ")+a.energy),
      node("span",why),node("small",L("剩余路程 ","Distance ")+o.distance+L(" 格 · 海路 "," tiles · Water ")+o.sea+
       L(" · 风雨 "," · Rain ")+o.storms+L(" · 绕航 "," · Detours ")+o.detours+L(" · 扎营 "," · Camps ")+o.camps),
      node("span",L("预计 #","ETA #")+o.eta+L(" / 截止 #"," / Due #")+o.deadline+"　"+
        (lead<0?L("迟到 ","Late by ")+(-lead):lead===0?L("刚好赶上","Just in time"):L("提前 ","Early by ")+lead)),
      node("small",L("准时可获信任 +3，","Timely delivery earns +3 trust. ")+code(p.reply)+L(" 决定后收到 "," returns ")+postPrize(o.port)+
        L("。迟到仅获信任 +1。灯塔变化会影响预计时间。"," after your decision. Late mail gives +1 trust only. Beacon changes can affect timing.")));
    const base=options.find(x=>x.agent===o.agent&&x.port===o.port&&!x.light);
    if(o.light&&base)preview.append(node("strong",L("点灯比原路快 ","Light saves ")+(base.eta-o.eta)+L(" 步"," steps")+
      (lead<0?L("，仍赶不上。"," but still misses the tide."):"")));
    if(o.phase&&!o.light&&o.sea&&v.ledger.ore===0)preview.append(node("small",L("公仓缺铜，不能点灯。","No shared ore for a signal light.")));
    if(alternative)preview.append(node("small",L("相比常规路线去 ","Compared to plain passage to ")+harborName(alternative.port)+" · "+
      (delta===0?L("同时到达","Same arrival"):delta>0?L("快 ","Faster by ")+delta:L("慢 ","Slower by ")+(-delta))+
      (alternative.eta<=alternative.deadline?L(" · 另一港回报 "," · Other return ")+postPrize(alternative.port):L(" · 另一条常规路线预计迟到"," · Other plain route arrives late"))));
    preview.append(commit);
  }
  for(const [i,a] of game.agents.entries()){
    if(m&&m.agent!==i)continue;
    const row=div("postRow",node("strong",tr(a.persona.name)));
    const plans=options.filter(o=>o.agent===i);
    if(!plans.length)row.append(node("small",["",L("正在执行其他任务","On assignment"),L("需要疗伤 · 生命低于 40","Needs care · HP below 40"),
      L("个人禁令不允许助人","Helping is against my orders")][p.refused[i]]));
    for(const o of plans){
      const b=btn((o.pick?"★ ":"")+label(o),()=>inspect(o),"postRoute");
      b.append(node("small","#"+o.eta+"  ·  "+(o.eta<=o.deadline?L("准时","On time"):L("迟到","Late"))));
      buttons.push([b,o]);row.append(b);
    }
    rows.append(row);
  }
  body.append(node("small",L("★ 旅人建议　选路线只看预估","★ Courier’s pick · Select to preview")),rows);
  if(options.length){
    inspect(options.find(o=>o.pick)??options[0]);body.append(preview);
  }else body.append(node("p",L("目前没有人能接信，可继续主线。","No courier is free. Continue the main story.")));
  paper.append(body);
  page.append(paper);
}
let councilView = {key:"", open:[]};
function councilPanel(v, c) {
  const key = JSON.stringify([game.generation,v.id,v.event]);
  if (key !== councilView.key) councilView = {key,open:[]};
  const view = councilView;
  const end = i => endings[i][+en];
  const traits = en ? ["Cautious","Brave","Curious","Kind","Shrewd"] : ["谨慎","勇敢","好奇","仁慈","精明"];
  const panel = div("council");
  const closed = v.ending != null;
  const votes = c.voices.filter(x => x.choice != null);
  const rule = !votes.length ? L("全员保留意见，自动模式沿用回忆","All abstain. Auto keeps a memory")
    : c.split ? L("票数相同，按队伍顺序采纳首个建议","Tie. First vote in crew order wins")
    : votes.length === 1 ? L("唯一建议","Only vote")
    : votes.every(x => x.choice === c.pick) ? L("投票者一致","Unanimous among voters") : L("多数意见","Majority");
  panel.append(node("strong",closed ? L("当晚的三人议事","Council record") : L("灯下议事","Council by lantern light")),
    node("small",rule+" · "+end(c.pick)),
    node("small",closed ? L("最终决定　","Final decision   ")+end(v.ending) :
      v.auto ? L("自动模式将采纳议事结果。","Auto follows the council.") :
        L("听完他们的理由，再选任一已开放的结局。","Hear them out, then choose any available ending.")));
  for (const [i,voice] of c.voices.entries()) {
    const card = node("details","");
    card.open = !!view.open[i];
    card.ontoggle = () => { view.open[i] = card.open; };
    card.className = "councilVoice";
    card.style.setProperty("--member",colors[i]);
    const summary = node("summary",tr(voice.name)+" · "+traits[voice.nature]+"　"+
      (voice.choice == null ? L("保留意见","Abstain") : end(voice.choice)));
    card.append(summary);
    const lines = {
      nature:L("我的性格倾向","My inclination"),
      mobile_care:L("那次轻伤在路上就处理好了。我愿带药远行。","We treated a minor injury in the field. I'll carry herbs on a longer journey."),
      ward_gap:L("上次送医时没用上药。我想守好沿岸的救护线。","There was no treatment on arrival. I want better care along the coast."),
      survey:L("我赶上了潮窗，想去更远的地方。","I made the tide. I want to go farther."),
      delayed:L("我错过了潮窗，想先守好航线。","I missed the tide. Let's secure our routes first."),
      late:L("救援来迟了。沿岸还需要更多灯火。","Help came late. Our shores need more beacons."),
      village:L("村民来接应我。我想留下照料港口。","The village came for me. I want to stay and tend the port."),
      rescued:L("同伴接我回来了。我愿意守住互助的约定。","Someone came back for me. I want to keep that pact."),
      helped:L("我把同伴带了回来。下次也要有人去接应。","I brought a friend home. Everyone deserves that chance."),
      kept:L("我的承诺有了回响，五岛可以彼此托付。","My promise paid off. The islands can count on one another."),
      missed:L("我曾误了约定，想先把航路修好。","I missed a promise. I'd put the routes in order first."),
      honored:L("码头的承诺兑现了，互助值得信赖。","We kept our word at the pier. A pact can work."),
      broken:L("那晚我们误了期，先把航线守好。","We missed our deadline that night. Secure the routes first."),
      reconciled:L("虽然误了期，后来领队赶上了营救。","We missed the crossing, but the guide reached the rescue in time."),
      queue:L("有一港候诊人数达到 ","The longest clinic queue was ")+c.queue+L(" 人，岸上需要人手。",". We need hands ashore.")
    };
    for (const r of voice.reasons) {
      const prefix = ["survey","delayed"].includes(r.kind) ? "S" : ["kept","missed"].includes(r.kind) ? L("信","Letter ") : "E";
      const tag = r.tick ? prefix+String(r.id).padStart(2,"0")+" · #"+r.tick+"　" : "";
      card.append(div("councilReason",node("span",tag+lines[r.kind]),node("b",end(r.path)+" +"+r.weight)));
    }
    card.append(node("small",voice.scores.map((score,p) => end(p)+" "+score+
      (!c.available[p] ? L("（未开放）"," (locked)") : !voice.willing[p] ? L("（违背心愿）"," (ruled out)") : "")).join("　·　")));
    panel.append(card);
  }
  panel.append(node("small",L("展开姓名查看依据。个人同分先看性格，再按结局顺序。","Expand a name for evidence. Personal ties favor temperament, then list order.")));
  page.append(panel);
}
function endingProgress(v,c) {
  if(!c||!Number.isInteger(c.routes))return;
  const title=v.ending==null ? L("结局条件","Ending requirements") : L("做决定时的群岛","Islands at the vote");
  const list=div("endingChecklist",node("b",title));
  const facts=[
    L("通航港 ","Open routes ")+c.routes+"/3 · "+L("诊所 ","Clinics ")+c.clinics+"/1",
    (c.treaty?L("已缔约","Pact signed"):L("未缔约","No pact"))+" · "+L("受援港 ","Ports helped ")+c.helped+"/3",
    L("无需额外条件","Always available")
  ];
  c.available.forEach((ok,i)=>{
    const state=v.ending===i?L("已选择","Chosen"):ok?L("可选","Open"):L("未达成","Locked");
    const row=div("endingProgress",node("strong",endings[i][+en]),node("span",facts[i]),node("b",state));
    row.dataset.available=String(ok);
    list.append(row);
  });
  page.append(list);
}
function seasonNotice(v){
  const s=v.living?.villages?.society;
  if(!s)return "";
  const messages=[];
  const dock=s.mutual?.dock;
  if(dock&&!dock.surveyed.every(Boolean)){
    const n=dock.held.reduce((a,b)=>a+b,0);
    messages.push(L("本轮检修结束，退还各商会押金共 "+n+" 金。已付备料和外聘费用不退，未验收的船队不获奖励。",
      "This survey ends. Carriers recover "+n+" gold in deposits. Materials and hiring costs stay spent. Uninspected fleets earn no reward."));
  }
  if(s.era?.quest?.party)messages.push(L("在外的冒险队会撤回，休整两天。已用补给不退。",
    "The expedition returns and rests for two days. Used supplies stay spent."));
  return messages.length?"\n"+messages.join("\n"):"";
}
function scene(v) {
  if(game.post?.active)return postPanel(v,game.post);
  if (game.watch) return watchCard(v, game.watch);
  if (game.rescue) return rescueCard(v, activeRescue());
  if (game.field) return surveyCard(v, game.field);
  const e = v.event,
    line = story(e),
    f = v.fleet;
  const chapter=[3,9,13,17,25].indexOf(e);
  if(chapter>=0&&v.living?.villages?.society&&game.saveFormat>=51)page.append(sunArt(chapter,game.villageInfo?.sunletters?.stamp));
  else banner(e);
  page.append(
    node(
      "small",
      e > 24
        ? L("结局", "Epilogue")
        : code(e) + "　/　" + chapters[Math.floor((e - 1) / 8)][+en],
    ),
  );
  if(game.villageInfo?.pilotage?.charts.length&&[2,4,7,10,13,15,18,21,23,25].includes(e))page.append(pilotLink(v));
  if(v.living?.villages?.society&&game.saveFormat>=52&&([9,13,17,21,25].includes(e)||game.villageInfo?.wilds?.active))page.append(wildLink(v));
  if([3,9,13,17,25].includes(e)&&v.living?.villages?.society&&game.saveFormat>=51)page.append(sunLink(v));
  if([3,6,9,11,13,16,18,20,24].includes(e)&&v.living?.villages?.society&&game.saveFormat>=50)page.append(lifeboatLink(v));
  if (e === 25) {
    const legacyPanel=game.villageInfo?.stationPlans&&v.living?.villages?.society;
    if(legacyPanel)nextChapter(v);
    page.append(
      v.frontier?.trip?btn(L("先让勘探船返航，再传承","Return the survey ship before succession"),()=>openOuter()):
      btn(L("归档并传承至新一季", "Archive & begin next season"), async () => {
        if (
          !confirm(
            L(
              "将本季归档，在当前槽位开启新一季？",
              "Archive this season and start the next in this slot?",
            )+(game.villageInfo?.wilds?.active?L("\n未完成的潮境远征将结束。已立传统和每人最强的一门专长可传承。","\nThe current Wilds run will end. Traditions and one trained skill per traveler carry over."):"")+(game.villageInfo?.sunletters?.next?L("\n还有《绿色太阳》来信未回。本季信册将关闭，集齐五封才能获得印记。","\nUnanswered Green Sun letters will expire. Reply to all five to earn a seal."):"")+(legacyPanel?"\n"+(v.living.network?.heir!=null?stationGoal(v):L("未选择设施，下一季将不继承五港接力设施。","No port legacy site selected. None will carry over."))+L(" 本季未完成的邀约和在建工程将结束。"," Open letters and construction end here."):"")+seasonNotice(v),
          )
        )
          return;
        if (await command({ action: "Inherit", instance: v.id })) showDeck(0);
      }),
    );
    page.append(
      node("h3", endings[v.ending][+en]),
      node(
        "p",
        [
          L("守灯人留下了维修图。", "The keepers leave a repair plan."),
          L("五岛开始共享救援委托。", "The islands share relief work."),
          L(
            "一段回忆将在下一季陪伴你。",
            "A memory accompanies you into the next season.",
          ),
        ][v.ending],
      ),
      node(
        "p",
        L("继任者　", "Successor   ") +
          game.agents[v.heir].persona.name +
          " · " +
          v.jobs +
          L(" 次行动", " actions"),
      ),
      btn(
        L("继续自由生活", "Continue in free play"),
        async () => {
          if (await command({ action: "Speed", value: 1 })) closeDeck();
        },
        "primary",
      ),
    );
    if (game.council) {endingProgress(v,game.council);councilPanel(v,game.council);}
    guildPanel(v);
    seasonReport(v);
    return;
  }
  page.append(node("h3", line[0]));
  const watch = v.alerts?.at(-1);
  if (watch?.closed != null && watch.opened === v.history.at(-1)?.tick)
    page.append(
      div("insight", watchText(watch.id)[0] + " · " + watchResult(watch)),
    );
  const future = [3, 10, 12, 14, 19].indexOf(e);
  if (v.alerts && future >= 0 && v.waiting) {
    const x = watchText(future);
    page.append(
      div(
        "insight",
        L("值守预警　", "Watch forecast   ") +
          x[0] +
          L(" · 准备可多得 2 点余力　", " · +2 energy for ") +
          x[5] +
          L("或当地村民支援", " or active local support"),
      ),
    );
  }
  const ready = game.milestones?.filter((x) => x.ready).length;
  if (ready)
    page.append(
      btn(L("有待决定的个人心愿 · ", "Personal quests ready · ") + ready, () =>
        showDeck(2),
      ),
    );
  const last = v.rescues?.at(-1);
  if (last?.event === e - 1)
    page.append(div("insight", rescueName(last) + " · " + rescueResult(last)));
  const latest = v.journal?.missions.at(-1);
  if (latest?.closed != null && v.history.at(-1)?.tick === latest.opened)
    page.append(
      div("insight", surveyName(latest) + " · " + surveyResult(latest)),
      node("small", surveyText(latest)[4 + latest.answer]),
    );
  if (v.legacy && e === 1) {
    const l = v.legacy;
    if(l.fair!=null)page.append(div("insight",L("五港灯会 · ","Lantern circuit · ")+harborName(l.fair)+L(" 上季主场，信任 +6，港粮 +8，公仓粮 +2。"," hosted last season. +6 trust, +8 local food, +2 shared food.")));
    if(l.clinic!=null)page.append(div("insight",L("绿太阳诊棚 · ","Green Sun clinic · ")+harborName(l.clinic)+L(" 留下了上季的诊所，信任 +4。"," kept its clinic from last season. Trust +4.")));
    if (l.patron != null)
      page.append(
        div(
          "insight",
          L("上季互助 · ", "Last season’s guild · ") +
            harborName(l.patron) +
            " · " +
            guildGift(l.patron),
        ),
      );
    page.append(
      div(
        "insight",
        L("第 ", "Season ") +
          l.season +
          " · " +
          endings[l.ending][+en] +
          " · " +
          game.agents[l.witness].persona.name +
          " / " +
          story(l.memory)[0],
      ),
    );
  }
  const boss = v.encounters?.find((c) => c.event === e);
  if (boss && !boss.cleared && !boss.retreat) {
    encounter(v, boss);
    return;
  }
  if (boss)
    page.append(
      div(
        "insight",
        (boss.cleared
          ? L("挑战通过 · 声望 +", "Cleared · renown +")+(game.tactics?.board.bonus?7:4)
          : L("已撤离 · 可选择替代路线", "Retreated · fallback available")) +
          " · HP −" +
          boss.damage,
      ),
    );
  const callbacks = {
    7: () =>
      (v.boats
        ? L("备用船已备妥", "Skiff ready")
        : L("缺少备用船", "No spare skiff")),
    8: () => verdict(v),
    9: () =>
      f.on_time[1]
        ? L("商队准时，运费 10 金。", "On time. Freight pays 10 gold.")
        : v.storm_log?.result?.used[1]
        ? L("灯芯误期，运费仍为 3 金。临时浮标只帮助本地通行。","The late wick cut freight to 3 gold. The marker only aids local traffic.")
        : L(
            "灯芯迟到，绕航只剩 3 金运费。",
            "The late light cut freight pay to 3 gold.",
          ),
    10: () =>
      f.on_time[0]
        ? L("当夜诊所正常运行。", "The clinic stayed open.")
        : v.storm_log?.result?.used[0]
        ? L("药箱误期，新增 3 名病人，岸上先救治了 1 人。","Medicine was late. Three joined the queue and the shore crew treated one.")
        : L(
            "药箱迟到，当夜新增 3 名病人。",
            "Medicine arrived late. Three patients joined the queue.",
          ),
    11: () =>
      v.history[6].choice === 3
        ? L("备用船耐久耗尽。", "The spare skiff wore out.")
        : v.boats
          ? L("旧船仍在，甲板受损。", "Your spare skiff has a damaged deck.")
          : L("阿汐找到了残骸。", "Axi found a wreck."),
    12: () =>
      f.yielded
        ? game.agents[f.winner + 1].persona.name +
          (v.rescues?.[0]?.repaid
            ? L(
                " 已在救援中还了让船人情。",
                " repaid the boat favor during the rescue.",
              )
            : L(" 欠下了一次让船人情。", " owes a favor for the boat."))
        : L("无人欠让船人情。", "No favor is owed for the boat."),
    13: () =>
      v.safe_woods
        ? L("山道安全，可取 8 木。", "Safe pass. Recover 8 timber.")
        : L("山道不稳，可取 5 木。", "Risky pass. Recover 5 timber."),
    16: () =>
      v.saved_crew
        ? L("风眼中找回的名单仍在。", "You kept the recovered manifest.")
        : L("需要补录失散者。", "The list must be reconstructed."),
    17: () =>
      v.safe_woods
        ? L("安全山道，预计受伤 10。", "Safe pass. Expected damage 10.")
        : L("正面遭遇，预计受伤 26。", "Exposed. Expected damage 26."),
    22: () =>
      v.mentor
        ? L("导师在场。", "Mentor present.")
        : L("靠笔记自学。", "Study the notes alone."),
    23: () =>
      L("潮汐线索 ", "Tide clues ") +
      v.charts +
      " · " +
      (v.dock ? L("船坞就绪", "Dock ready") : L("无船坞", "No dock")),
  };
  if (callbacks[e]) page.append(div("insight", callbacks[e]()));
  if (e===6 && v.waiting) dockVoices(v);
  if (e>=6 && e<=8 && v.word) wordStatus(v);
  if(e===8 && v.storm_log)stormReceipt(v);
  if(e>=9&&e<=11)recoveryPanel(v,game.recoveryOffers);
  if (v.pledges)
    for (const [id, t] of game.threads.entries()) {
      const r = v.pledges.entries[id];
      const due = r.notice == null ? t.callback : t.returnEvent;
      if (
        !t.opened ||
        !(
          (t.source + 1 === e && t.answer == null) ||
          (due === e && !t.voluntary && (t.answer == null || !t.fulfilled)) ||
          (t.returnEvent === e &&
            !t.voluntary &&
            t.answer === 0 &&
            r.missed == null) ||
          (r.missed != null && !t.fulfilled && due + 1 === e)
        )
      )
        continue;
      page.append(
        div(
          "promiseBox",
          node("b", letterName(id) + " · " + promiseLabel(t)),
          node(
            "small",
            t.state === "missed"
              ? L(
                  "未按期送达。补送可挽回部分信任。",
                  "Deadline missed. A delivery can restore some trust.",
                )
              : t.fulfilled
                ? returnLine(id)
                : L("在确认 ", "Deliver before confirming ") +
                  code(due) +
                  L(
                    " 前送达。未签约可略过。",
                    ". Unsigned letters are optional.",
                  ),
          ),
          btn(
            L("查看私信", "Read letter"),
            async () => {
              await showDeck(2);
              $("promise" + id)?.scrollIntoView?.({ block: "center" });
            },
            "promiseOpen",
          ),
        ),
      );
    }
  if (e === 7 && v.waiting && game.options[0]?.crossing) {
    crossingBoard(v);
  } else if (e === 7 && v.waiting) {
    const deadline = v.opened + 90;
    const eta = (travel) => {
      const d = deadline - game.tick - travel;
      return d >= 0 ? L("提前 ", "early by ") + d : L("迟到 ", "late by ") + -d;
    };
    page.append(
      div(
        "insight",
        L("快船 ", "Fast ") +
          eta(40) +
          " · " +
          L("普通船 ", "Slow ") +
          eta(115) +
          (v.boats ? " · " + L("渔船 ", "Skiff ") + eta(65) : ""),
      ),
    );
  }
  page.append(node("small", provision(v)));
  if (!v.waiting) {
    page.append(
      node(
        "p",
        L(
          "旅人正在行动。可在地图上跟随旅人，或去集市准备物资。",
          "The party is on the move. Follow them on the map or stock up at market.",
        ),
      ),
      btn(L("查看地图", "Watch on map"), closeDeck, "primary"),
    );
    return;
  }
  page.append(node("p", line[1]));
  if(v.living&&!v.auto&&(mentor.task||e<=6&&!mentor.dismissed))page.append(mentorCard(v));
  if(e===24 && game.council){councilPanel(v,game.council);endingProgress(v,game.council);}
  if(game.post)postPanel(v,game.post);
  for(const m of v.mail??[])if(m.arrived!=null&&(m.event===e||postDue(m.event)===e||postDue(m.event)+1===e))page.append(postReceipt(m));
  if(game.rounds?.row?.event===e)roundsPanel(v,game.rounds);
  game.options.forEach(({ cost, enabled }, i) => {
    const pick = btn(
      line[i + 2],
      async () => {
        pick.disabled = true;
        if (
          await command({
            action: "Decide",
            instance: v.id,
            revision: v.revision,
            choice: i,
            command: crypto.randomUUID(),
          })
        ) {
          chime();
          if (e === 7) {
            setFollow(false);
            cx = 40;
            cy = 31;
            scale = 12;
          }
          if (e === 24 || surveyWaiting()) showDeck(0);
          else closeDeck();
        } else {
          pick.disabled = false;
          await poll();
        }
      },
      "choice",
    );
    if (cargo(cost)) pick.append(node("small", cargo(cost)));
    if(e===7 && enabled && v.word && game.options[i].crossing)
      pick.append(node("small",game.options[i].crossing.on_time[v.word.courier-1]?
        L("兑现 +6","Keep +6"):L("失约 −6","Break −6")));
    if (v.auto && game.recommended === i)
      pick.append(node("small", L("自动计划", "Planned")));
    pick.disabled = !enabled;
    page.append(pick);
    if (
      !enabled &&
      Object.keys(cost).some((k) => cost[k] > v.ledger[k] && k !== "gold") &&
      i < 2
    ) {
      page.append(
        btn(
          L("赊借差额物资 · 负债 +", "Borrow missing goods · debt +") +
            Object.entries({ food: 3, wood: 5, herb: 7, ore: 9 }).reduce(
              (n, [k, price]) =>
                n + Math.max(0, (cost[k] || 0) - v.ledger[k]) * price,
              0,
            ),
          async () => {
            if (
              await command({
                action: "Borrow",
                instance: v.id,
                revision: v.revision,
                choice: i,
              })
            )
              draw();
          },
        ),
      );
    }
  });
  if (e === 17 && !game.options[1].enabled)
    page.append(
      node(
        "small",
        L(
          "撤退或领队禁猎时不能武装防守。",
          "Defense is unavailable after retreat or with a non-hunting guide.",
        ),
      ),
    );
}
function harborName(i) {
  return tr(
    game.sites.find((s) => s.kind === "village" && s.island === i + 1).name,
  );
}
function travelerName(i){
  const name=game.agents[i].persona.name;
  return name===["阿岚","小满","岩舟"][i]?L(name,["Lan","Man","Yan"][i]):name;
}
function relayCards(card,v){
  const relay=v.harbors?.relay;
  if(!relay)return;
  const letters=relay.inbox.map((m,i)=>({m,i})).filter(x=>x.m).sort((a,b)=>b.m.read-a.m.read);
  if(!letters.length&&!relay.board.some(Boolean)&&!relay.underway.some(Boolean))return;
  const section=div("relay",node("b",L("港口传闻","Harbor messages")));
  for(const {m,i} of letters){
    const n=m.note, c=m.check;
    const verdict={
      help:L("愿意帮忙","Willing to help"),
      doubt:L("信任不足，先核实","Low trust, will verify first"),
      refuse:L("个人禁令，不参与","Declined due to a personal rule"),
      old:L("消息太旧，不改道","Too old to change course")
    }[m.choice];
    const row=div("insight",node("b",travelerName(n.source)+" → "+travelerName(i)+" · "+harborName(n.port)),
      node("small","#"+n.tick+L(" 亲见 "," observed ")+n.stock+L(" 株，候诊 "," herbs, waiting ")+n.queue),
      node("small","#"+m.read+" · "+harborName(n.via)+(m.direct?L(" 当面转告"," · In person"):n.courier?L(" 读到跨港邮笺"," · Read a mailed note"):L(" 读到短笺"," · Read a note"))+
        L(" · 消息延迟 "," · Delay ")+(m.read-n.tick)+L(" 步"," steps")),
      node("small",L("当时信任 ","Trust at the time ")+m.trust+L(" · 门槛 "," · Needed ")+m.threshold+" · "+verdict));
    if(c){
      const confirmed=c.stock<n.limit||(c.stock<12&&c.queue>=2);
      row.append(node("small","#"+c.tick+(confirmed?L(" 确认仍缺药"," · Shortage confirmed"):L(" 到港时短缺已缓解"," · Shortage eased before arrival"))+
        L(" · 库存 "," · Stock ")+c.stock+L(" · 候诊 "," · Waiting ")+c.queue+L(" · 信任 +"," · Trust +")+c.delta));
    }else if(m.expired)row.append(node("small",L("未核实，现已过期","Expired before verification")));
    else if(m.choice==="help")row.append(node("small",m.stale?
      L("已停止为这条消息改道。","No longer changing course on this tip."):
      L("有药且行程允许时会考虑前往，个人安排优先。","Will consider a visit if carrying herbs and free to travel. Personal plans take priority.")));
    section.append(row);
  }
  for(const n of relay.underway.filter(Boolean)){
    section.append(node("small",travelerName(n.source)+L(" 的邮笺在途 · "," sent a note · ")+harborName(n.port)+" → "+harborName(n.via)+
      L(" · 到港 #"," · Arrives at #")+n.posted));
  }
  for(const n of relay.board.filter(Boolean)){
    section.append(node("small",harborName(n.via)+L(" 留笺 · "," notice · ")+travelerName(n.source)+" → "+harborName(n.port)+
      L(" · 撤下 #"," · Removed at #")+Math.min(n.tick+360,n.posted+90)));
  }
  card.append(section);
}
function reliefCards(card,v,p,submit) {
  const reports=(v.harbors.reports||[]).map((r,i)=>({r,i})).filter(x=>x.r);
  reports.sort((a,b)=>Number(b.r.response.state==="pending")-Number(a.r.response.state==="pending")||b.r.tick-a.r.tick);
  for(const {r,i} of reports){
    const k=r.port, port=v.ports[k], result=r.response, until=r.tick+360;
    const facts=(n,m)=>n+L(" 株，候诊 "," herbs, waiting ")+m;
    const reporter=travelerName(i);
    const reason=r.stock<r.limit?L("库存低于 ","Stock below ")+r.limit:L("候诊积压","Long queue");
    const row=div("insight",node("b",reporter+L(" 的药讯 · "," reported a shortage · ")+harborName(k)+" · "+reason),
      node("small","#"+r.tick+L(" 亲见 "," observed ")+facts(r.stock,r.queue)+
        L("　现有 ","　Now ")+facts(port.stock[2],port.patients)));
    switch(result.state){
      case "pending": {
        const q=p.offers.find(o=>o.to===k);
        row.append(node("small",L("有效至 #","Expires at #")+until));
        if(p.reviewable?.[i]!==k){
          row.append(node("small",L("需求已缓解或旅人不再愿意助人。","Demand eased or the traveler can no longer help.")));
        }else if(p.available&&q){
          const b=btn(L("采纳 · 从 ","Approve · From ")+harborName(q.from)+L(" 调 "," · ")+q.qty+L(" 株"," herbs"),
            ()=>submit({kind:"approve",agent:i,tick:r.tick,offer:q},b),"approveRelief");
          b.dataset.agent=String(i);
          row.append(b,node("small",L("供药港余 ","Donor keeps ")+(q.source-q.qty)));
        }else row.append(node("small",!p.available?L("等待空船或下一班。","Waiting for the next sailing."):
          L("暂无余药可调。","No spare herbs available.")));
        const defer=btn(L("暂缓派船","Defer ferry"),()=>submit({kind:"decline",agent:i,tick:r.tick},defer),"declineRelief");
        defer.dataset.agent=String(i);
        row.append(defer,node("small",L("暂缓期间自动派船会跳过此港，旅人仍可亲自送药。","Auto dispatch skips this port while deferred. Travelers can still bring herbs.")));
        break;
      }
      case "declined":row.append(node("small",L("暂缓自动派船至 #","Auto dispatch deferred until #")+until+
        L("，可在下方手动派船。",". You can still dispatch below.")));break;
      case "sent":row.append(node("small",L("药船已出发","Ferry dispatched")));break;
      case "delivered":row.append(node("small",L("药船送达 ","Ferry delivered ")+result.qty+L(" 株 · 救治 "," herbs · Treated ")+result.treated));break;
      case "expired":row.append(node("small",L("药讯已过期","Report expired")));break;
      case "resolved":row.append(node("small",L("回访时短缺已缓解","Shortage eased on return")));break;
      case "revisited":row.append(node("small",L("亲自回访，赠药 ","Returned in person with ")+result.gifts+L(" 株"," herbs")));break;
    }
    if(r.deferred&&result.state!=="declined"&&game.tick<until)
      row.append(node("small",L("仍暂缓自动派船至 #","Auto dispatch still deferred until #")+until));
    card.append(row);
  }
}
function charterReceipt(c){
  return L("接诊快艇 ","Clinic launch ")+c.fee+L(" 金 · 提前 "," gold · ")+(c.original-c.eta)+L(" 步"," steps saved");
}
function launchControls(box,v,p){
  const used=v.recovery.days.at(-1).charter;
  if(used){box.append(node("b",charterReceipt(used)));return;}
  if(game.speed){
    const pause=btn(L("暂停查看快艇费用","Pause for launch quote"),async()=>{
      await command({action:"Speed",value:0});
      draw();
    },"pauseLaunch");
    box.append(pause);
    return;
  }
  const offer=p.charter;
  if(!offer){
    box.append(node("small",L("剩余路段无法再提速。","No remaining sea leg can be shortened.")));
    return;
  }
  const gold=v.ledger.gold, enough=gold>=offer.fee;
  const price=offer.fee+L(" 金"," gold");
  const balance=enough?L("公账 ","Shared gold ")+gold+" → "+(gold-offer.fee):L("公账还差 ","Short by ")+(offer.fee-gold)+L(" 金"," gold");
  const generation=game.generation;
  const hire=btn(L("雇快艇 · ","Hire launch · ")+price,async()=>{
    if(hire.disabled)return;
    if(!confirm(L("从公账支付 ","Pay ")+price+L("，让巡诊队提前抵达"," from shared funds for earlier arrival at ")+harborName(offer.port)+"?"))return;
    hire.disabled=true;
    if(!await command({action:"Charter",instance:v.id,generation,offer}))await poll();
    draw();
  },"hireLaunch");
  hire.disabled=!enough;
  box.append(node("small",L("快艇只加速剩余海路，不占药船班次。每提前 4 步收 1 金，不足 4 步按 4 步计，上限 6 金。",
    "Sea legs only. No ferry slot used. Each 4 steps saved costs 1 gold, rounded up, capped at 6.")+
    L(" 抵达 #"," Arrival #")+offer.original+" → #"+offer.eta+" · "+balance),hire);
}
function queueNote(q,p){
  const parts=[];
  if(q.rounds)parts.push(L("巡诊预计照护 ","Rounds can treat ")+q.rounds);
  if(q.ferry)parts.push(L("药船预计照护 ","Ferry can treat ")+q.ferry);
  if(q.uncovered){
    const reasons={
      stocked:L("本港药量已达调拨上限，等本地接诊","Stock meets the ferry target. Awaiting local care."),
      no_donor:L("暂无符合条件的供药港","No port can spare herbs."),
      busy:L("药船仍在航行","The ferry is at sea."),
      sailed:L("今日已出航，下个船期 #","Today's sailing is used. Next slot #")+(p.day+1)*360,
      deferred:L("已暂缓，可手动派船","Deferred. Manual dispatch is available."),
      manual:L("可手动派船或开启自动派船","Dispatch manually or enable auto dispatch."),
      threshold:L("未达到自动派船条件，可手动派船","Below the auto threshold. Manual dispatch is available."),
      other_port:L("自动派船优先支援其他港口","Another port has priority."),
      dispatch:L("自动派船下次检查 #","Next auto check #")+(Math.floor(game.tick/30)+1)*30
    };
    parts.push(L("仍需照护 ","Uncovered ")+q.uncovered+" · "+reasons[q.reason]);
  }
  const note=node("small",parts.join(" · "));
  note.className="queueNote";
  return note;
}
function pharmacyBoard(v) {
  const p=game.pharmacy;
  if(!p||!v.harbors)return;
  const s=v.harbors.pharmacy, boat=s?.boat, card=node("article","");
  card.className="pharmacy";
  const key={action:"Pharmacy",instance:v.id,generation:game.generation,revision:p.revision,day:p.day};
  const submit=async(order,b)=>{
    if(b.disabled)return;
    b.disabled=true;
    try {
      if(!await command({...key,order}))await poll();
      if(journal.open && tab===1)draw();
    }finally{b.disabled=false;}
  };
  const mode=btn(p.automatic?L("关闭自动派船","Stop auto dispatch"):L("开启自动派船","Enable auto dispatch"),
    ()=>submit({kind:"automatic",enabled:!p.automatic},mode),"herbAuto");
  card.append(div("stockline",node("b",L("五港药船","Herb ferry")),mode),
    node("small",L("每天最多一班，每船最多 6 株。供药港须无人候诊且留足 8 株。每 30 步检查一次，巡诊后预计库存低于 4 株，或当前至少 2 人候诊且巡诊后仍有人等候时，自动派船优先支援剩余候诊最多的港口。关闭后在途船仍会抵达。",
      "One trip a day, up to 6 herbs. Donors keep 8 and must have no queue. Every 30 steps, auto checks for projected stock below 4 or a queue of at least 2 that rounds cannot clear. The longest remaining queue comes first. Trips in progress will finish.")));
  const inbound=p.coordination;
  if(inbound){
    const k=inbound.port, treated=v.ports[k].patients-inbound.queue;
    const hint=div("clinicTransit",node("b",L("巡诊在途 · ","Clinic en route · ")+harborName(k)+L(" · 预计抵达 #"," · Due #")+inbound.eta),
      node("small",L("携药 ","Carrying ")+inbound.qty+L(" 株 · 预计救治 "," herbs · Est. treated ")+treated+
        L(" · 预计入库 "," · Est. stored ")+(inbound.qty-treated)+L(" · 剩余候诊 "," · Still waiting ")+inbound.queue),
      node("small",L("自动派船按剩余需求排序。手动增援仍按实际抵达顺序结算。","Auto dispatch ranks remaining needs. Actual treatment follows arrival order.")));
    if(p.available&&p.urgent)hint.append(node("b",L("药船优先 · ","Ferry priority · ")+harborName(p.urgent.to)));
    launchControls(hint,v,p);
    card.append(hint);
  }
  reliefCards(card,v,p,submit);
  relayCards(card,v);
  if(boat){
    card.append(div("insight",node("b",harborName(s.manifest.from)+" → "+harborName(boat.to)),
      node("small",boat.qty+L(" 株在途 · 剩余 "," herbs in transit · ")+boat.path.length+
        L(" 格 · 等待 "," tiles · Wait ")+boat.wait+L(" 步"," steps"))));
  }else if(!p.available){
    card.append(node("small",L("今天已出航。下次派船 #","Sailed today. Next departure from #")+(p.day+1)*360));
  }else if(!p.offers.length){
    card.append(node("small",L("暂无可调拨的余药或缺药港。","No eligible donor and destination right now.")));
  }
  for(const [i,place] of v.ports.entries()){
    const q=p.offers.find(x=>x.to===i);
    const row=div("stockline",node("b",harborName(i)),node("span",
      L("药草 ","Herbs ")+place.stock[2]+L(" · 基价 "," · Base price ")+game.prices[i][2]+
      L(" · 候诊 "," · Waiting ")+place.patients+(place.clinic?L(" · 诊所"," · Clinic"):"")));
    if(place.patients&&p.queues?.[i])row.append(queueNote(p.queues[i],p));
    const day=v.harbors.herbs_at_dawn;
    if(day)row.append(node("small",L("早班 #","Dawn #")+day.tick+"　"+day.opening[i]+
      L(" + 产出 "," + produced ")+day.produced[i]+L(" − 耗用及损失 "," − used or lost ")+day.used[i]+" = "+day.closing[i]));
    if(q&&p.available){
      const use=Math.min(inbound?.port===i?inbound.queue:q.queue,q.qty,q.clinic?3:1);
      const b=btn((p.urgent?.to===i?L("优先 · ","Priority · "):"")+L("从 ","From ")+harborName(q.from)+
        L(" 调 "," · ")+q.qty+L(" 株"," herbs"),()=>submit({kind:"dispatch",offer:q},b),"sendHerbs");
      b.dataset.port=String(i);
      row.append(b,node("small",L("发船后供药港余 ","Donor keeps ")+(q.source-q.qty)+
        L(" · 预计照护 "," · Est. treated ")+use+L(" · 入库 "," · Stored ")+(q.qty-use)));
    }
    card.append(row);
  }
  card.append(node("small",L("派船即扣供药港库存，不花公账。按抵达时的候诊人数用药，每人 1 株，诊所最多 3 人，临时救护最多 1 人。余药入库，药价按日更新。",
    "Dispatch draws from the donor port only. At arrival, one herb per waiting patient, up to 3 at a clinic or 1 at first aid. The rest enters stock. Prices update daily.")));
  if(s?.last){
    const r=s.last,o=r.offer;
    card.append(div("insight",node("b",(r.automatic?L("自动到港 #","Auto delivery #"):L("手动到港 #","Manual delivery #"))+
      r.arrived+" · "+harborName(o.from)+" → "+harborName(o.to)),node("small",
      L("送到 ","Delivered ")+o.qty+L(" · 照护 "," · Treated ")+r.treated+
      L(" · 候诊 "," · Queue ")+r.queue_before+" → "+(r.queue_before-r.treated)+
      L(" · 库存 "," · Stock ")+r.stock_before+" → "+(r.stock_before+o.qty-r.treated))));
    card.append(node("small",L("累计发出 ","Shipped ")+s.shipped+L(" · 到港 "," · Received ")+s.received+
      L(" · 照护 "," · Treated ")+s.treated));
  }
  page.append(card);
}
function harborBoard(v) {
  const h = v.harbors;
  if (!h) return;
  const card = node("article", ""),
    day = Math.floor(game.tick / 360),
    phase = game.tick % 360;
  const next = [30, 90, 150, 390].find((t) => t > phase) + day * 360;
  card.append(
    node("b", L("五港粮船", "Island supply boats")),
    node(
      "small",
      L(
        "苇风镇每日 9、13、17 时发船。前两班遇风暴且灯灭会顺延。下个班次在第 ",
        "From Reedwind at 09, 13 and 17. Storms with a dark beacon delay the first two runs. Next slot at step ",
      ) +
        next +
        L(" 步。", "."),
    ),
  );
  for (let i = 0; i < 5; i++) {
    const at = v.ports[i].stock[0],
      ship = h.sailings.find((s) => s.to === i);
    const row = div("stockline");
    row.append(
      node("b", harborName(i)),
      node("span", L("口粮 ", "Food ") + at),
    );
    if (ship)
      row.append(
        node(
          "small",
          "+" +
            ship.qty +
            L(" 在途 · 剩余 ", " en route · ") +
            ship.path.length +
            L(" 格", " tiles left"),
        ),
      );
    else if (h.priority === i)
      row.append(node("small", L("优先靠港", "First call")));
    else if (i > 0 && phase < 30 && at < 40 && h.priority == null) {
      const b = btn(L("优先送达", "Send first"), async () => {
        b.disabled = true;
        if (await command({ action: "Priority", instance: v.id, day, port: i }))
          tone(440, 0.2);
        await poll();
        draw();
      });
      row.append(b);
    }
    card.append(row);
  }
  card.append(
    node(
      "small",
      L(
        "每日 7 至 9 时可指定首班目的地，选定后当天不能更改。保留 8 份，每船最多运 5 份。其余班次优先送往库存低于 16 的缺粮港。",
        "Choose the first stop once a day from 07 to 09. Reedwind keeps 8 rations and ships up to 5 at a time. Other runs favor the lowest stock below 16.",
      ),
    ),
    node(
      "small",
      L("累计捕捞 ", "Landed ") +
        h.catch +
        L(" · 运输 ", " · Shipped ") +
        h.shipped +
        L(" · 延班 ", " · Delays ") +
        h.held,
    ),
  );
  page.append(card);
}
function jobs(v) {
  const card = node("article", ""),
    orders = v.contracts,
    current = orders.current;
  card.append(node("b", L("港口委托", "Harbor contracts")));
  if (v.harbors) {
    const w = v.harbors.staff[port];
    const duty = [
      L("桐伯 · 码头 05–20", "Tong · Pier 05–20"),
      L(
        "林医师 · 诊所 06–18，夜间接急诊",
        "Dr Lin · Clinic 06–18, emergency cover at night",
      ),
      L("远叔 · 矿井 07–17", "Yuan · Mine 07–17"),
      L("阿汐 · 船坞 06–19，风暴停工", "Axi · Yard 06–19, closed in storms"),
      L("澄 · 观测站 17–06", "Cheng · Observatory 17–06"),
    ][port];
    const effect = [
      L("风暴中也按时发粮船", "Keep supply boats departing through storms"),
      L(
        "早班可多用 1 株药草救治 1 人",
        "Treat an extra patient at dawn for 1 local herb",
      ),
      L(
        "早班用 1 铜续点即将熄灭的矿灯",
        "Use 1 local ore at dawn to renew a fading beacon",
      ),
      L("粮船不再受绕行减速", "Supply boats bypass detour delays"),
      L("粮船免受海上风暴减速", "Supply boats avoid storm delays at sea"),
    ][port];
    card.append(
      node("p", duty),
      node("small", L("交付后两日 · ", "Two days after delivery · ") + effect),
    );
    if (w.last != null)
      card.append(
        div(
          "insight",
          L("上次由 ", "Last helped by ") +
            game.agents[w.last].persona.name +
            L(" 送达，已交接 ", " · Handovers ") +
            w.met[w.last] +
            (w.until > game.tick
              ? L(" · 生效至第 ", " · Active until step ") +
                w.until +
                L(" 步", "")
              : L(" · 支援已结束", " · Support ended")),
        ),
      );
    if (game.offers[port].emergency)
      card.append(node("b", L("急诊求援中", "Emergency call")));
  }
  const people = [
    L("桐伯 · 补给码头 · 口粮 2", "Tong · provision the pier · 2 food"),
    L("林医师 · 急诊 · 药草 2", "Dr Lin · urgent care · 2 herbs"),
    L("远叔 · 支撑矿井 · 木材 1", "Yuan · brace the mine · 1 wood"),
    L("阿汐 · 修复甲板 · 铜矿 1", "Axi · refit deck · 1 ore"),
    L("澄 · 夜间测绘 · 药草 1", "Cheng · night survey · 1 herb"),
  ];
  if (current) {
    if (current.deposit)
      card.append(
        div(
          "insight",
          L(
            "押金 4 金 · 送达或召回时退还",
            "4 gold held · refunded on delivery or recall",
          ),
        ),
      );
    card.append(
      node(
        "p",
        game.agents[current.agent].persona.name +
          " · " +
          people[current.island],
      ),
      node(
        "small",
        L("时限 ", "Deadline ") +
          current.due +
          L(" 步 · 超时酬金减半", " steps · late arrivals earn half"),
      ),
      btn(L("召回并退款", "Recall & refund"), async () => {
        await command({
          action: "Recall",
          instance: v.id,
          serial: orders.serial,
        });
        draw();
      }),
    );
  } else {
    const offer = game.offers[port];
    const deposit = offer.deposit?.[selected] ?? 0;
    if (deposit)
      card.append(
        div(
          "insight",
          L(
            "失约后补送需押 4 金。送达或召回时退还。",
            "Missed pledge · hold 4 gold until delivery or recall.",
          ),
        ),
      );
    if (v.people[selected].xp >= 2) {
      const x = game.agents[selected].pos,
        y = offer.position;
      const distance = Math.abs(X(x) - X(y)) + Math.abs(Y(x) - Y(y));
      card.append(
        node(
          "small",
          L("最短距离 ", "Minimum distance ") +
            distance +
            L(" 格，最少 ", " tiles. At least ") +
            (distance + 1) +
            L(" 步", " steps"),
        ),
      );
    }
    card.append(
      node("p", people[port]),
      node(
        "small",
        L("完成次数 ", "Completed ") +
          orders.completed[port] +
          "　" +
          (offer.available
            ? L("在岗", "On duty")
            : !offer.open
              ? L("休息中 · 稍后再来", "Off shift")
              : offer.next > game.tick
                ? L("下次开放于 ", "Reopens at ") + offer.next
                : L("主线期间暂停", "Story lock")),
      ),
    );
    const b = btn(
      L("派遣 ", "Send ") +
        game.agents[selected].persona.name +
        " · +" +
        offer.reward +
        L(" 金", " gold"),
      async () => {
        if (
          await command({
            action: "Dispatch",
            instance: v.id,
            serial: orders.serial,
            port,
            agent: selected,
          })
        ) {
          closeDeck();
          setFollow(true);
        }
      },
    );
    b.disabled =
      rescueLocked(selected) ||
      game.field?.mission.agent === selected ||
      !offer.available ||
      v.ledger.gold < deposit ||
      game.agents[selected].hp < 30 ||
      [
        v.ledger.food < 2,
        v.ledger.herb < 2,
        v.ledger.wood < 1,
        v.ledger.ore < 1,
        v.ledger.herb < 1,
      ][port];
    card.append(b);
  }
  for (const d of orders.past.slice(0, 3))
    card.append(
      node(
        "small",
        people[d.island] +
          " · " +
          (d.canceled ? L("已退还", "Refunded") : "+" + d.reward),
      ),
    );
  page.append(card);
}
function construction(v) {
  const works = v.works?.[port];
  if (!works) return;
  const card = node("article", ""),
    active = works.active;
  const names = [
    L("药圃 · 诊所与供药", "Garden · clinic & herbs"),
    v.harbors
      ? L(
          "中转仓 · 粮木，早班捕捞 3 份，风暴 1 份，船坞另加 1 份",
          "Depot · food & timber. Catch 3 at dawn, 1 in storms, +1 with dock",
        )
      : L("中转仓 · 粮食与木材", "Depot · food & timber"),
    L("夜航灯 · 自动补灯芯", "Night beacon · auto relight"),
    L("船坞 · 恢复航线与铜矿", "Dock · reopen lane & ore"),
  ];
  const build = async (kind) => {
    if (
      kind === 4 &&
      !confirm(
        L(
          "撤销该工程？开工 10 步后只退还一半材料与费用，向下取整。",
          "Cancel construction? After 10 steps only half of each cost is returned, rounded down.",
        ),
      )
    )
      return;
    await command({
      action: "Build",
      port,
      kind,
      revision: works.revision,
      instance: v.id,
    });
    draw();
  };
  card.append(
    node("b", L("港口工程", "Port works")),
    node(
      "p",
      L(
        "生产每日消耗 1 份当地口粮，灯塔需要 1 铜补给。缺货时暂停生产。",
        "Daily production uses one local ration. Beacon refills use one ore. Shortages halt production.",
      ),
    ),
  );
  if (v.harbors)
    card.append(
      node(
        "small",
        L("本地中转仓累计渔获 ", "Local depot catch ") +
          v.harbors.staff[port].fish,
      ),
    );
  if (active)
    card.append(
      div(
        "insight",
        names[active.kind] + " · " + L("完工步数 ", "Due at ") + active.ready,
      ),
      btn(L("撤销工程", "Cancel project"), () => build(4)),
    );
  for (const [i, r] of game.recipes.entries()) {
    if (works.buildings[i] != null) {
      card.append(node("p", "✓ " + names[i] + " · ×" + works.output[i]));
      continue;
    }
    if (active) continue;
    const b = btn(
      names[i] + " · " + r.duration + L(" 步", " steps"),
      () => build(i),
      "choice",
    );
    b.append(node("small", cargo(r.cost)));
    b.disabled = Object.entries(r.cost).some(([k, n]) => v.ledger[k] < n);
    card.append(b);
  }
  page.append(card);
}
function guildGift(i) {
  return (
    L("信任 +5，", "Trust +5, ") +
    [
      L("粮 +4", "food +4"),
      L("药 +2", "herbs +2"),
      L("铜 +2", "ore +2"),
      L("木 +3", "timber +3"),
      L("线索 +1", "clue +1"),
    ][i]
  );
}
let fairPort = 0, fairHost = 1;
function fairPanel(v) {
  const info = game.fair;
  if (!info || v.event !== 25) return;
  const visits = v.fair?.invitations ?? [];
  const title = k => k ? L("义诊夜", "Clinic night") : L("长桌宴", "Long-table feast");
  const supplies = a => L("金 ", "Gold ") + a.gold + L(" · 粮 ", " · Food ") + a.food + L(" · 药 ", " · Herbs ") + a.herb;
  const card = div("fairBoard", div("fairHead",node("h3",L("五港灯会","Lantern circuit")), node("b",visits.length+" / 5")));
  const receipt = o => harborName(o.port)+" · "+title(o.kind)+" · "+tr(game.agents[o.host].persona.name);
  const effect = o => (o.kind ?
    L("开诊 · 接诊 ","Open clinic · Treated ")+o.treated+"/"+o.patients+L(" 人 · 主持人生命 +"," · Host HP +")+o.healed :
    L("港粮 +","Local food +")+o.food+L(" · 主持人体力 +"," · Host energy +")+o.energy)+L(" · 信任 +"," · Trust +")+o.goodwill;
  const ports=div("fairStops");
  for (let k=0;k<5;k++) {
    const done=visits.find(o=>o.port===k);
    const b=btn((done?"✓ ":"◇ ")+harborName(k),()=>{fairPort=k;draw();},"fairStop"+(k===fairPort?" chosen":"")+(done?" lit":""));
    b.title=done?receipt(done):L("候诊 ","Queue ")+v.ports[k].patients+L(" · 港粮 "," · Local food ")+v.ports[k].stock[0];
    ports.append(b);
  }
  card.append(ports);
  if(info.hometown!=null){
    card.append(node("b",L("五盏灯齐亮 · ","Five lights · ")+harborName(info.hometown)+L(" 下季信任 +6、港粮 +8、公仓粮 +2。"," gets +6 trust and +8 local food next season. Shared food +2.")));
  }else{
    card.append(node("p",L("自愿出资，每港限一次。办齐五港，下季主场按接诊数、补粮数、先后顺序选出，同步时港号小者优先。","Optional, once per port. Complete all five. Next season’s host is chosen by patients treated, then food added, earliest step and lowest port number.")),
      node("small",L("主场下季信任 +6，港粮 +8，公仓粮 +2。","Next season the host gains 6 trust and 8 local food. Shared food +2.")));
  }
  const past=visits.find(o=>o.port===fairPort);
  if (past) {
    card.append(node("b","✓ "+receipt(past)+" · #"+past.tick),node("span",effect(past)),
      node("small",L("支出 ","Spent ")+supplies(past.cost)+L("　结余 ","　Left ")+supplies(past.after)));
  } else if(game.speed) {
    card.append(btn(L("暂停，比较灯会方案","Pause to compare fairs"),async()=>{await command({action:"Speed",value:0});await poll();draw();},"primary"));
  } else {
    const p=v.ports[fairPort];
    card.append(node("b",harborName(fairPort)+L(" · 候诊 "," · Queue ")+p.patients+L(" · 港粮 "," · Local food ")+p.stock[0]+L(" · 信任 "," · Trust ")+p.trust),
      node("span",L("公仓 ","Shared ")+supplies(v.ledger)),node("small",L("只动用公仓，至少留下 90 金、24 粮、12 药。可在集市补货。","Uses shared supplies only. Keep 90 gold, 24 food and 12 herbs. Restock at Market.")),
      field(L("主持人","Host"),game.agents.map((a,i)=>tr(a.persona.name)+(info.hosts[i]?"":L(" · 忙碌或拒绝助人"," · Busy or declines helping"))),fairHost,i=>{fairHost=i;draw();}));
    const options=div("fairPlans");
    for (const [k,c] of info.costs.entries()) {
      const plan=div("fairPlan",node("b",title(k)),node("span",L("支出 ","Cost ")+supplies(c)));
      const o=info.offers.find(r=>r.kind===k&&r.port===fairPort&&r.host===fairHost);
      const generation=game.generation;
      if(o) {
        plan.append(node("span",effect(o)),node("small",L("结余 ","Left ")+supplies(o.after)),
          btn(L("点灯 · ","Light · ")+title(k),async()=>{
            if(!confirm(receipt(o)+"\n"+L("支出 ","Spend ")+supplies(c)+"\n"+effect(o)+"\n"+L("本季该港不能再办，确定吗？","Only one fair here this season. Confirm?")))return;
            if(await command({action:"Fair",instance:v.id,generation,offer:o}))tone(659,.22);
            await poll();draw();
          },"fairCommit"));
      }else{
        const gaps=["gold","food","herb"].map((key,j)=>Math.max(0,[90,24,12][j]+c[key]-v.ledger[key]));
        plan.append(node("small",k?L("开诊、接诊至多 12 人，主持人生命最多 +35。","Open clinic, treat up to 12, host HP up to +35."):L("补港粮至多 12 份，主持人体力最多 +35。","Up to 12 local food and 35 host energy.")),
          node("span",info.hosts[fairHost]?L("尚缺 ","Need ")+supplies({gold:gaps[0],food:gaps[1],herb:gaps[2]}):L("请更换主持人","Choose another host")));
      }
      options.append(plan);
    }
    card.append(options);
  }
  page.append(card);
}
let serviceOpen=false;
function harborServices(v) {
  const plan=game.service;
  if(!plan) return;
  const s=v.surplus, focus=s?.focus??5, none=[0,0,0,0,0,0];
  const pending=s?.pending??none, paid=s?.settled??none, receipts=s?.recent??[];
  const money=a=>a[0]+a[3]+a[4]+a[5];
  const text=a=>a[0]+L(" 金 · "," gold · ")+a[1]+L(" 粮 · "," food · ")+a[2]+L(" 药"," herbs");
  const label=i=>i===5?L("按需轮换","Rotate by need"):harborName(i);
  const heading=div("serviceHead",node("h3",L("港务站","Harbor services")),
    node("b",label(focus)));
  const board=div("serviceBoard",heading);
  const current=plan.pilot;
  board.append(node("span",current==null?L("暂无引航","No active pilot"):
    L("正在引航 · ","Pilot on duty · ")+harborName(current)+L(" · 剩 "," · ")+(360-game.tick%360)+L(" 步"," steps left")));
  board.append(node("small",L("收工后，公仓自动收入存到 ","After the ending, passive income fills shared stock to ")+text(plan.target)+
    L("，各人存到 "," and each wallet to ")+plan.target[3]+L(" 金。仅将新增余量用于港务。保留存款、采购和委托酬金。互助会另行结算。"," gold. Only new surplus pays for services. Existing funds, purchases and delivery fees are kept. Guild dues are separate.")));
  const latest=receipts.at(-1);
  if(latest)board.append(node("b",harborName(latest.port)+L(" · 最近补粮 +"," · Last restock +")+latest.stocked+
    L(" · 接诊 "," · Treated ")+latest.treated+L(" · 信任 +"," · Trust +")+latest.trust));
  const toggle=btn(serviceOpen?L("收起港务","Hide details"):L("查看收支与调度","View accounts & assign port"),()=>{
    serviceOpen=!serviceOpen;draw();
  },"serviceToggle");
  toggle.setAttribute?.("aria-expanded",String(serviceOpen));
  board.append(toggle);
  page.append(board);
  if(!serviceOpen)return;
  board.append(node("small",L("每天 07 时结算，有余量时该港信任最多 +1。先看能接诊几人，再看补粮缺口，平手优先较少受助的港口。指定港后保持到更改或换季。","At 07:00 surplus gives up to +1 trust. Rotation favors patients who can be treated, then food needed, then fewer prior visits. A manual assignment lasts until changed or the season ends.")),
    node("small",L("当天合计满 ","At ")+plan.fee+L(" 金，下一天前往该港的旅人、委托和粮船免去风暴额外等待。结余用于当日码头维护。"," gold in a day, a pilot removes storm delays for travelers, deliveries and grain ships heading there for one day. Remaining gold pays for dock upkeep.")));
  const generation=game.generation;
  const options=div("serviceChoices");
  const choose=async i=>{
    if(!confirm(L("港务调度改为","Change assignment to ")+label(i)+L("？不动已有存款。","? Current balances are unchanged.")))return;
    if(await command({action:"HarborService",instance:v.id,generation,revision:plan.revision,choice:i}))tone(440,.12);
    await poll();draw();
  };
  if(game.speed)board.append(btn(L("暂停并调度","Pause to assign"),async()=>{
    await command({action:"Speed",value:0});await poll();draw();
  },"servicePause"));
  else {
    for(const i of [5,0,1,2,3,4]) {
      const b=btn((focus===i?"✓ ":"")+label(i),()=>choose(i),"serviceChoice");
      b.disabled=focus===i;
      if(i!==5)b.append(node("small",L("候诊 ","Queue ")+v.ports[i].patients+L(" · 港粮 "," · Food ")+v.ports[i].stock[0]+L(" · 获助 "," · Visits ")+(s?.visits[i]??0)));
      options.append(b);
    }
    board.append(options);
  }
  const line=(label,a)=>div("serviceRow",node("b",label),node("span",L("公仓来源 ","From shared income ")+text(a)),
    node("small",L("个人来源 · ","From earnings · ")+a.slice(3).map((n,i)=>game.agents[i].persona.name+" "+n).join(" / ")));
  board.append(line(L("待结算 · ","Pending · ")+money(pending)+L(" 金"," gold"),pending),
    line(L("本季已结算 · ","This season · ")+(s?.days??0)+L(" 次"," settlements"),paid));
  board.append(node("small",L("港粮最多补到 40。剩余粮药用于食堂和急救站。下季重新分配，不继承港务账。","Stock up to 40 local food. Extra food and herbs go to the canteen and first aid station. Assignments and accounts reset each season.")));
  for(const r of [...receipts].reverse()){
    const n=money(r.amount);
    const row=line("#"+r.tick+" · "+harborName(r.port),r.amount);
    row.append(node("span",L("入库 ","Stocked ")+r.stocked+L(" · 食堂 "," · Meals ")+(r.amount[1]-r.stocked)+
       L(" · 接诊 "," · Treated ")+r.treated+L(" · 急救站 "," · First aid ")+(r.amount[2]-r.treated)),
       node("small",L("引航 ","Pilot ")+(r.pilot?plan.fee:0)+L(" 金 · 维护 "," gold · Upkeep ")+(n-(r.pilot?plan.fee:0))+L(" 金 · 信任 +"," gold · Trust +")+r.trust));
    board.append(row);
  }
}
function guildPanel(v) {
  const h = v.guild,
    data = game.guild;
  if (!h || !data || v.event !== 25) return;
  fairPanel(v);
  harborServices(v);
  const card = div("guildPanel"),
    day = Math.floor(game.tick / 360);
  const costs = (a) =>
    L("公账 ", "Shared ") +
    a[0] +
    L(" 金 · 粮 ", " gold · food ") +
    a[1] +
    L(" · 药 ", " · herbs ") +
    a[2] +
    " / " +
    a
      .slice(3)
      .map((n, i) => game.agents[i].persona.name + " " + n + L(" 金", " gold"))
      .join(" · ");
  card.append(
    node("h3", L("五港互助会", "Island guild")),
    node(
      "b",
      h.focus == null
        ? L("未扣款 · 选港加入", "Off · Choose a port to join")
        : L("每日支援 · ", "Daily aid · ") + harborName(h.focus),
    ),
    node(
      "p",
      L(
        "继续沙盒后，每天 07 时按当时结余扣款。公账和每人超出保留额的金币取四分之一，口粮和药取三分之一，向上取整。粮用于食堂，信任 +1。每株药可救治一人。互助信任奖励加至 100，已超出时保留原值。",
        "In free play, each day at 07:00 the guild takes a quarter of surplus gold from shared and personal funds and a third of surplus food and herbs, rounded up. Meals give +1 trust. Each herb can treat one patient. Guild trust gains stop at 100. Higher scores are kept.",
      ),
    ),
    node("small", L("保留额 · ", "Reserves · ") + costs(data.reserve)),
    node(
      "small",
      L("按当前余额预计 · ", "Estimate at current balances · ") +
        costs(data.preview),
    ),
    node(
      "p",
      L("每凑齐 ", "Every ") +
        data.cost +
        L(
          " 金完成一期，信任 +3。首个完工港为下一季留下礼物。",
          " gold completes a project for +3 trust. Only the first port to finish leaves a gift for next season.",
        ),
    ),
    node(
      "b",
      h.first == null
        ? L("尚未留下礼物", "No gift earned yet")
        : L("下季礼物 · ", "Next season · ") +
            harborName(h.first) +
            " · " +
            guildGift(h.first),
    ),
  );
  const pick = (i, label) => {
    const b = btn(
      label,
      async () => {
        b.disabled = true;
        if (
          await command({
            action: "Subscribe",
            instance: v.id,
            day,
            revision: h.revision,
            choice: i,
          })
        )
          tone(522, 0.2);
        await poll();
        draw();
      },
      i === 5 ? "guildStop" : "guildJoin",
    );
    b.disabled = i === h.focus;
    return b;
  };
  if (h.focus != null) card.append(pick(5, L("暂停互助", "Suspend aid")));
  const projects = [
    L(
      "接通航线，灯火延长一天",
      "Open the route and extend beacon light by one day",
    ),
    L("开诊，额外治疗两人", "Open clinic and treat two extra patients"),
    L("开设驿站，三人精力 +12", "Rest stop · +12 energy for all"),
    L("派出巡医，三人生命 +8", "Visiting medic · +8 HP for all"),
    L("疏通五港航线", "Open all five routes"),
  ];
  h.funding.forEach((sum, i) => {
    const row = div("guildRow"),
      meter = div("guildMeter", div("guildFill"));
    meter.children[0].style.width = ((sum % data.cost) / data.cost) * 100 + "%";
    row.append(
      node(
        "b",
        harborName(i) +
          " · " +
          Math.floor(sum / data.cost) +
          L(" 期 · ", " done · ") +
          (sum % data.cost) +
          "/" +
          data.cost,
      ),
      meter,
      node(
        "small",
        projects[i] +
          (h.first == null
            ? L(" · 下季 ", " · Next season ") + guildGift(i)
            : ""),
      ),
      pick(i, h.focus === i ? L("支援中", "Active") : L("支援", "Support")),
    );
    card.append(row);
  });
  if (h.days) {
    card.append(node("b", L("累计支出 · ", "Total paid · ") + costs(h.total)));
    for (const r of [...h.recent].reverse())
      card.append(
        node(
          "small",
          L("第 ", "Day ") +
            (1 + Math.floor(r.tick / 360)) +
            L(" 天 · ", " · ") +
            harborName(r.port) +
            " · " +
            costs(r.amount),
        ),
      );
  }
  page.append(card);
}
let shoppingFor = null;
function supplyChoices(v, t) {
  const good = [0, 2, 1, 3, 2][t.port],
    qty = [2, 2, 1, 1, 1][t.port],
    key = ["food", "wood", "herb", "ore"][good];
  const need = Math.max(0, qty - v.ledger[key]);
  const name = [
    L("口粮", "food"),
    L("木材", "wood"),
    L("药草", "herbs"),
    L("铜矿", "ore"),
  ][good];
  const prices=marketOffers(v,good,need);
  return { need, good, name, prices };
}
function marketOffers(v,good,need){
  return v.ports
    .map((p, k) => ({
      k,
      price: game.prices[k][good] + (p.route ? 0 : 3),
      left: p.stock[good],
    }))
    .sort(
      (a, b) =>
        Number(b.left >= need) - Number(a.left >= need) ||
        a.price - b.price ||
        a.k - b.k,
    );
}
let returnToRaid=null;
function buyFromGuide(k,good,raid=false){
  port=k;
  returnToRaid=raid?game.voyage.id:null;
  return showDeck(1).then(()=>{
    const row=$("marketGood"+good);
    row?.scrollIntoView?.({block:"center"});
  });
}
function rescueSupply(v){
  const need=Math.max(0,2-v.ledger.herb);
  const stock=marketOffers(v,2,Math.max(1,need)).find(a=>a.left>0);
  const box=div("socPanel rescueSupply",node("b",L("救援备药","Rescue supplies")+" · "+v.ledger.herb+" / 2"),
    node("small",L("每场可救援一次，消耗公账药草。港仓的药草须先买入。","One rescue per fight uses shared herbs. Buy from a port to add to shared cargo.")));
  if(need)box.append(node("small",L("还缺 ","Short by ")+need+L(" 药草"," herbs")));
  if(stock&&!game.grotto?.active){
    const b=btn(harborName(stock.k)+" · "+stock.left+L(" 份 · 每份 "," in stock · ")+stock.price+L(" 金 · 去市场"," gold each · Market")+" ↗",()=>buyFromGuide(stock.k,2,true),"buyRescueHerbs");
    box.append(b);
  }else if(!stock)box.append(node("small",L("五港均已售罄","All ports sold out")));
  return box;
}
async function openPrivate(id) {
  shoppingFor = null;
  await showDeck(2);
  $("promise" + id)?.scrollIntoView?.({ block: "center" });
}
function supplyPanel(v) {
  if (!shoppingFor || shoppingFor.world !== v.id || !v.pledges) return;
  const id = shoppingFor.id,
    t = game.threads[id];
  if (t.fulfilled || !t.opened) {
    shoppingFor = null;
    return;
  }
  const { need, good, name, prices } = supplyChoices(v, t);
  const head = div(
    "promiseBox",
    node(
      "b",
      letterName(id) +
        " · " +
        (need
          ? L("还缺 ", "Short by ") + need + " " + name
          : L("货物已备齐", "Cargo ready")),
    ),
  );
  if (need) {
    head.append(
      node(
        "small",
        L(
          "按单价排序，足量港口优先。含绕行费。选择港口后点买入，每次一份。",
          "Ports with enough stock first, then unit price including detours. Choose a port, then buy one unit at a time.",
        ),
      ),
    );
    const options = div("actions");
    for (const { k, price, left } of prices) {
      const link = btn(
        harborName(k) +
          " · " +
          left +
          L(" 份 · ", " in stock · ") +
          price +
          L(" 金", " gold"),
        () => {
          port = k;
          draw();
          $("marketGood" + good)?.scrollIntoView?.({ block: "center" });
        },
        k === port ? "on supplyPort" : "supplyPort",
      );
      link.disabled = left === 0;
      options.append(link);
    }
    head.append(options);
  }
  head.append(
    btn(L("回到私信", "Back to letter"), () => openPrivate(id), "supplyReturn"),
  );
  page.append(head);
}
function market(v) {
  page.append(
    node("h3", L("公共物资", "Shared stores")),
    node("p", provision(v)),
    field(
      L("港口", "Port"),
      [1, 2, 3, 4, 5].map((n) =>
        tr(game.sites.find((s) => s.island === n && s.kind === "village").name),
      ),
      port,
      (n) => {
        port = n;
        draw();
      },
    ),
  );
  const p = v.ports[port];
  if(game.climate){
    const s=game.climate.cycle[game.climate.index];
    page.append(node("small",seasonName(s.index)+" · "+cropLine(s)+
      (port===0?L(" · 日产粮 "," · Grain/day ")+s.grain:"")));
  }
  for (const [i, r] of (v.alerts ?? []).entries())
    if (watchRisk(v, i) && (i === 0 || i === port))
      page.append(
        div(
          "insight",
          watchText(i)[0] +
            " · " +
            watchText(i)[3] +
            L(" · 至第 ", " · Ends at step ") +
            (r.closed + 720) +
            L(" 步", ""),
        ),
      );
  page.append(
    div(
      "insight",
      (p.route ? L("通航", "Open") : L("绕行 +3 金", "Detour +3 gold")) +
        " · " +
        (p.clinic ? L("诊所开放", "Clinic open") : L("临时救护", "First aid")) +
        " · " +
        L("候诊 ", "Queue ") +
        p.patients +
        " · " +
        L("信任 ", "Trust ") +
        p.trust + L(" · 累计照护 "," · Care recorded ") + (p.served ?? 0),
    ),
  );
  page.append(
    node(
      "small",
      L(
        "装备交给当前旅人，使用 3 次。交易前请核对价格，库存每日变化。",
        "Gear goes to the selected traveler for 3 uses. Prices follow stock. Check before buying.",
      ),
    ),
    field(
      L("当前旅人", "Traveler"),
      game.agents.map((a) => a.persona.name),
      selected,
      (i) => {
        selected = i;
        draw();
      },
    ),
  );
  supplyPanel(v);
  pharmacyBoard(v);
  guildPanel(v);
  harborBoard(v);
  jobs(v);
  construction(v);
  [
    L("口粮", "Food"),
    L("木材", "Wood"),
    L("药草", "Herbs"),
    L("铜矿", "Ore"),
    L("护甲 · 减伤", "Armor · guard"),
    L("救援索 · 急救", "Rope · rescue"),
    L("探灯 · 寻宝", "Lamp · loot"),
  ].forEach((name, i) => {
    const [k, q, fee] = [
        [0, 1, 0],
        [1, 1, 0],
        [2, 1, 0],
        [3, 1, 0],
        [3, 2, 3],
        [1, 2, 2],
        [2, 1, 4],
      ][i],
      price =
        game.prices[port][k] * q +
        fee +
        (!p.route ? 3 : 0) -
        (i >= 4 && v.people[selected].xp >= 5 ? 2 : 0);
    const buy = btn(
      L("买入  ", "Buy  ") + price + L(" 金", " gold"),
      async () => {
        buy.disabled = true;
        await command({
          action: "Trade",
          instance: v.id,
          port,
          good: i,
          person: selected,
          order: v.supplies,
          quote: price,
        });
        await poll();
        draw();
      },
    );
    buy.disabled =
      rescueLocked(selected) ||
      game.field?.mission.agent === selected ||
      price > v.ledger.gold ||
      p.stock[k] < q ||
      (i > 3 && v.people[selected][["armor", "rope", "lamp"][i - 4]] > 6) ||
      (selected > 0 && (v.event === 7 || (v.event === 8 && !v.waiting))) ||
      v.contracts.current?.agent === selected;
    const row = div(
      "goods",
      node("b", name),
      node("small", L("可售 ", "Available ") + Math.floor(p.stock[k] / q)),
      buy,
    );
    row.id = "marketGood" + i;
    if(i===2&&returnToRaid===v.id&&v.living?.villages?.society){
      row.append(btn(L("返回远征","Back to raids")+" · "+v.ledger.herb+" / 2",()=>{
        returnToRaid=null;
        openCouncil(game.voyage,6);
      },"rescueReturn"));
    }
    if (
      shoppingFor?.world === v.id &&
      v.pledges &&
      game.threads[shoppingFor.id] &&
      supplyChoices(v, game.threads[shoppingFor.id]).good === i
    ) {
      row.className += " shopping";
      row.append(
        btn(
          L("回到私信", "Back to letter"),
          () => openPrivate(shoppingFor.id),
          "supplyReturn",
        ),
      );
    }
    page.append(row);
  });
}
function callingText(role) {
  return [
    [
      L("失落海图", "The lost chart"),
      L("探索不同岛屿的遗迹", "Explore ruins on distinct islands"),
      L("探灯", "Lamp"),
      [
        L("贝壳上的刻度", "Marks on a shell"),
        L("澄的底片", "Cheng’s negative"),
        L("最后一块空白", "The last blank"),
      ],
      [
        L(
          "灯光透过薄壳，照出了潮汐线。要留下它，还是把这条线抄上公图？",
          "Light through the shell reveals a tide line. Keep the shell or trace the line for everyone?",
        ),
        L(
          "澄送来一张怕光的底片。密封起来带走，还是现在就冲洗？",
          "Cheng’s negative will fade in daylight. Carry it sealed or develop it for the survey?",
        ),
        L(
          "岛民等着你标出暗礁。你还想独自去看看礁石后面的海。",
          "The harbor needs a reef chart. You still want to see the sea beyond it.",
        ),
      ],
    ],
    [
      L("巡诊的第二把钥匙", "A second clinic key"),
      L("在不同村庄亲手赠药", "Donate herbs at distinct villages"),
      L("救援索", "Rope"),
      [
        L("门外的药篮", "The basket"),
        L("出诊的雨夜", "Rain rounds"),
        L("值夜人", "Night watch"),
      ],
      [
        L(
          "药篮底下压着一截新绳。带上它，还是把药篮系在窗口供人取药？",
          "A new rope lies under the basket. Carry it or hang the basket at the clinic window?",
        ),
        L(
          "雨夜里有人敲门。你可以背上救援包出诊，也可以请医师留下会诊。",
          "A knock in the rain. Pack for the road or ask the doctor to stay for consultations?",
        ),
        L(
          "林医师把备用钥匙放在你手中。下一班是跟你走，还是守住松针湾？",
          "Dr Lin hands you the spare key. Should the next shift travel or keep Pine Bay open?",
        ),
      ],
    ],
    [
      L("夜航木工坊", "Night shipwrights"),
      L("在不同岛上点灯", "Light towers on distinct islands"),
      L("护甲", "Armor"),
      [
        L("一块旧船板", "Salvaged plank"),
        L("潮水的重量", "Weight of the tide"),
        L("最后一锤", "The last rivet"),
      ],
      [
        L(
          "旧板正好能挡住飞石。码头那条跳板也缺一截。",
          "A plank can block flying stones or patch the pier.",
        ),
        L(
          "船肋被潮水冲上岸。把它弯成护肩，还是撑住引桥？",
          "A curved rib washed up. Make shoulder guards or brace the gangway?",
        ),
        L(
          "阿汐只剩一炉铜钉。打在护甲上，还是留给船坞？",
          "Axi has one batch of rivets. Finish the armor or the dock?",
        ),
      ],
    ],
    [
      L("没有利息的账本", "An interest-free ledger"),
      L(
        "在不同村庄取得交易或赠药收入",
        "Earn village sales or donation pay on distinct islands",
      ),
      L("探灯", "Lamp"),
      [
        L("赊欠的油钱", "Oil on credit"),
        L("夜市的空摊", "An empty stall"),
        L("账页的背面", "The reverse page"),
      ],
      [
        L(
          "账房多出一份灯油。带它去夜航，还是抵掉一笔小债？",
          "Spare lamp oil can light the crossing or settle a small debt.",
        ),
        L(
          "夜市的摊位空了。收下照明器材，还是替摊主还账？",
          "The stall is empty. Keep the lights or settle the vendor’s account?",
        ),
        L(
          "桐伯翻开旧账本。最后一行可以写下自用的物资，也可以划去村债。",
          "Tong opens the old ledger. Claim supplies or strike off a village debt?",
        ),
      ],
    ],
    [
      L("山路上的足印", "Tracks on the ridge"),
      L(
        "在不同岛上驱狼或赠药，禁猎时可只送药",
        "Drive off wolves or donate herbs on distinct islands. Aid alone works.",
      ),
      L("护甲", "Armor"),
      [
        L("碎石坡", "The scree"),
        L("绕路的孩子", "A child’s detour"),
        L("山口的界桩", "The boundary post"),
      ],
      [
        L(
          "碎石擦破了膝盖。用皮革护住自己，还是包扎伤员？",
          "The stones cut deep. Make knee guards or bind the wounded?",
        ),
        L(
          "孩子们要多走一座山。留下护具，还是请人护送他们？",
          "Children face a long detour. Keep the guards or arrange an escort?",
        ),
        L(
          "新的界桩可以隔开兽道和林道。也有人需要这批防具。",
          "Boundary posts can separate the forest path from the animal trail. The patrol also needs armor.",
        ),
      ],
    ],
    [
      L("渔汛日历", "A calendar of shoals"),
      L("在不同岛屿的浅滩捕鱼", "Fish at shoals on distinct islands"),
      L("救援索", "Rope"),
      [
        L("网眼", "The mesh"),
        L("折断的浮标", "A broken buoy"),
        L("晒网的屋檐", "Drying nets"),
      ],
      [
        L(
          "退潮留下了半张好网。拆成救援索，还是标记浅滩入口？",
          "Half a net survived the tide. Make a rope or mark the shoal entrance?",
        ),
        L(
          "系好浮标，渔船就能回来。绳子也可以装进你的行囊。",
          "Secure the buoy for returning boats or pack the line for rescue.",
        ),
        L(
          "苇风镇想把晾网棚改成粮仓。你也可以把余网做成救援索。",
          "Reedwind wants a granary in the net shed. The spare nets could also outfit your rescue kit.",
        ),
      ],
    ],
  ][role];
}
function callingCard(v, i, c) {
  const m = game.milestones[i],
    j = c.story.length,
    r = c.role,
    [title, task, item, titles, body] = callingText(r);
  const card = div("quest"),
    name = game.agents[i].persona.name;
  const place = (k) =>
    tr(
      game.sites.find((s) => s.kind === "village" && s.island === k + 1)
        ?.name ?? "",
    );
  card.append(
    node("b", name + " · " + title + "　" + j + "/3"),
    node("small", task),
  );
  if (c.heirloom != null)
    card.append(
      node(
        "small",
        c.heirloom === 0
          ? L("继承手艺 · 开局经验 +2", "Inherited craft · 2 starting XP")
          : L("继承人脉 · 开局信任 +8", "Inherited ties · 8 starting trust"),
      ),
    );
  const seals = div("stamps");
  c.evidence.forEach((mark, k) =>
    seals.append(
      node(
        "span",
        (mark ? "✓ " : "○ ") + place(k) + (mark ? " · " + mark.tick : ""),
      ),
    ),
  );
  card.append(seals);
  c.story.forEach((d, k) =>
    card.append(
      node(
        "small",
        titles[k] +
          " · " +
          (d.choice === 0 ? item : place(m.home)) +
          " · " +
          code(d.event) +
          " · " +
          d.tick +
          (d.fee ? L(" · 代办 −", " · Hired −") + d.fee : "") +
          (d.auto ? L(" · 自主", " · Auto") : ""),
      ),
    ),
  );
  if (j === 3) {
    card.append(
      node(
        "p",
        L(
          "心愿达成。成为继任者时，最后一次选择将传到下一季。",
          "Complete. The successor carries the last choice into next season.",
        ),
      ),
    );
    return card;
  }
  const n = j + 1;
  card.append(node("p", titles[j] + "　" + body[j]));
  const publicBenefit = [
    L("航图 +1", "Chart +1"),
    L("候诊减少 ", "Queue −") +
      n +
      (j === 2 ? L("，开放诊所", ", clinic opens") : ""),
    L("恢复航线", "Reopen route") +
      (j === 2 ? L("，解锁船坞", ", unlock dock") : ""),
    L("最多抵债 ", "Clear debt up to ") + 2 * n,
    L("候诊减少 ", "Queue −") +
      n +
      (j === 2 ? L("，山道安全", ", safe trail") : ""),
    L("恢复航线", "Reopen route") +
      (j === 2 ? L("，解锁粮仓", ", unlock granary") : ""),
  ][r];
  const available = m.ready || m.sponsor;
  card.append(
    node(
      "small",
      v.event < m.opens
        ? L("开放于 ", "Available at ") + code(m.opens)
        : m.busy
          ? L("旅人执行任务中", "Away on duty")
          : m.ready
            ? L("亲历达标 · 经验 +2", "Earned · 2 XP")
            : L("亲历岛屿 ", "Islands ") +
              m.count +
              "/" +
              n +
              (m.count
                ? L(" · 可在主动模式支付 ", " · Guided play can pay ") +
                  m.cost +
                  L(" 金请人补齐，经验 +1", " gold for help, 1 XP")
                : L(
                    " · 先亲自完成第一站",
                    " · Complete the first stop yourself",
                  )),
    ),
  );
  const choices = div("actions");
  [
    item + " +" + n,
    place(m.home) +
      L(" · 信任最多 +", " · Trust up to +") +
      4 * n +
      " · " +
      publicBenefit,
  ].forEach((label, choice) => {
    const b = btn(label, async () => {
      if (
        m.sponsor &&
        !confirm(
          L("从公账支付 ", "Pay ") +
            m.cost +
            L(
              " 金，请人补齐这一步？",
              " gold from stores to complete this stage?",
            ),
        )
      )
        return;
      b.disabled = true;
      if (
        await command({
          action: "Milestone",
          instance: v.id,
          agent: i,
          stage: j,
          choice,
          sponsor: m.sponsor,
          quote: m.cost,
        })
      )
        chime();
      await poll();
      draw();
    });
    b.disabled = !available;
    choices.append(b);
  });
  card.append(choices);
  return card;
}
function letterName(id) {
  return [
    L("让船的那天", "The crossing"),
    L("海图上的最后一笔", "The missing line"),
    L("第二把钥匙", "A second key"),
    L("谁来掌锤", "The hammer"),
    L("账页的背面", "On the reverse"),
    L("罗盘的主人", "The compass"),
  ][id];
}
function returnLine(id) {
  return [
    L(
      "「这次，我们拉同一条绳。」第二、三位旅人各得 1 根救援索。",
      "“This time we pull together.” Travelers two and three each gain a rope.",
    ),
    L(
      "「我把暗礁描红了。」夜航路线开通，潮汐线索 +1。",
      "“I marked the reefs in red.” Open the night route and gain 1 tide clue.",
    ),
    L(
      "「天亮前，最后一个病人回家了。」诊所开门，病人清零，药草 +2。",
      "“The last patient went home at dawn.” Clinic opens, all patients treated, +2 herbs.",
    ),
    L(
      "「敲三下，听见了吗？」两种修船方案都少用 2 木，另得 1 艘船。",
      "“Three taps. Hear that?” Both refits cost 2 less wood. Gain a boat.",
    ),
    L(
      "「翻到背面，笔迹还在。」偿债方案少付至多 5 金，两种选择都得 2 铜。",
      "“Turn it over. Your name is still there.” Save up to 5 gold on repayment. Gain 2 ore either way.",
    ),
    L(
      "「让学徒来领航吧。」继承人经验 +2，救援索 +1。",
      "“Let the apprentice take the helm.” Your heir gains 2 XP and a rope.",
    ),
  ][id];
}
function promiseLabel(t) {
  if (t.voluntary && t.answer !== 1)
    return t.fulfilled
      ? L("志愿送达", "Volunteer delivery")
      : L("志愿帮忙", "Voluntary");
  return {
    open: L("未答复", "Unanswered"),
    hired: L("已雇人", "Hired help"),
    pledged: L("待送达", "Promised"),
    notice: L("已延期", "Extension granted"),
    kept: L("准时守约", "Kept"),
    extended: L("延期内送达", "Kept after extension"),
    missed: L("失约", "Missed"),
    repaired: L("已补送", "Made amends"),
  }[t.state];
}
function promiseLog(t, r) {
  return [
    [t.tick, r.via_agent ? L("旅人代签", "Agent reply") : L("答复", "Reply")],
    [r.notice, L("延期", "Extension")],
    [r.missed, L("失约", "Missed")],
    [r.arrived, L("送达", "Arrived") + " #" + r.order],
    [r.benefit, L("回礼", "Return")],
  ]
    .filter(([n]) => n != null)
    .map(([n, label]) => label + " · " + n)
    .join("  /  ");
}
function promiseHistory(v) {
  if (!v.pledges) return;
  const lines = [];
  for (const [id, t] of game.threads.entries()) {
    if (t.answer == null) continue;
    const r = v.pledges.entries[id];
    lines.push(
      div(
        "promiseLog",
        node("b", letterName(id) + " · " + promiseLabel(t)),
        node("small", promiseLog(t, r)),
        ...(r.benefit != null ? [node("small", returnLine(id))] : []),
      ),
    );
  }
  if (lines.length)
    page.append(
      div(
        "promiseBox",
        node(
          "b",
          L("私信往来 · 按步数记录", "Correspondence · simulation steps"),
        ),
        ...lines,
      ),
    );
}
function promiseDetail(card, v, t, id, person) {
  const r = v.pledges.entries[id],
    due = r.notice == null ? t.callback : t.returnEvent;
  const cargo = [
    L("口粮 2", "2 food"),
    L("药草 2", "2 herbs"),
    L("木材 1", "1 wood"),
    L("铜矿 1", "1 ore"),
    L("药草 1", "1 herb"),
  ][t.port];
  const lines = div(
    "promiseBox",
    node(
      "b",
      promiseLabel(t) +
        " · " +
        person +
        " → " +
        harborName(t.port) +
        " · " +
        cargo,
    ),
  );
  if (t.answer != null) lines.append(node("small", promiseLog(t, r)));
  else
    lines.append(
      node(
        "small",
        person +
          " · " +
          [
            L("我愿意跑这一趟。", "Let me take it."),
            L("我想花钱请人代办。", "I'd hire help."),
            L("再等等，别急着签。", "Wait before signing."),
          ][game.advice[id]],
      ),
    );
  if (t.answer !== 1) {
    const trip = v.contracts.current;
    const sailing = trip?.agent === t.agent && trip.island === t.port;
    if (sailing && t.answer === 0)
      lines.append(
        node(
          "small",
          L("货已装船 · 订单 ", "Cargo in transit · order ") + trip.serial,
        ),
      );
    if (!t.fulfilled && !sailing) {
      const { need, name, prices } = supplyChoices(v, t);
      if (need) {
        const store = prices.find((x) => x.left > 0);
        lines.append(
          node(
            "small",
            L("公账还缺 ", "Shared stores need ") +
              need +
              " " +
              name +
              " · " +
              (store
                ? harborName(store.k) +
                  L(" 单价 ", " · ") +
                  store.price +
                  L(
                    " 金。可补货、雇人或等候。",
                    " gold each. Restock, hire help or wait.",
                  )
                : L(
                    "五港暂时缺货，等补给或雇人。",
                    "No stock. Wait for supplies or hire help.",
                  )),
          ),
        );
        if (id === 2 && t.answer === null && game.advice[id] !== 1)
          lines.append(
            node(
              "small",
              L(
                "「先把两株药备齐，我再替诊所签字。」",
                "“I'll wait until both herbs are here before I promise the clinic.”",
              ),
            ),
          );
        lines.append(
          btn(
            L("比较五港货价", "Compare five ports"),
            async () => {
              shoppingFor = { world: v.id, id };
              port = store?.k ?? t.port;
              selected = t.agent;
              await showDeck(1);
            },
            "supplyCompare",
          ),
        );
      }
    }
    if (t.voluntary)
      lines.append(
        node(
          "small",
          L(
            "回访已结束。可继续帮忙，无期限和回礼。",
            "The meeting is over. You can still help, without a deadline or follow-up gift.",
          ),
        ),
      );
    else if (r.missed != null)
      lines.append(
        node(
          "small",
          L(
            "失约扣 10 信任。补送需押 4 金，另得 5 信任和 1 经验，原奖励失效。",
            "Missed · −10 trust. Deliver with a refundable 4 gold deposit for +5 trust and +1 XP in place of letter rewards.",
          ),
        ),
      );
    else {
      if (!t.fulfilled)
        lines.append(
          node(
            "small",
            L(
              "先签约，再去集市派遣。确认 ",
              "Promise first, then dispatch at Market. Deliver before confirming ",
            ) +
              code(due) +
              L(
                " 前送达。失约 −10 信任，补送需押 4 金。未签约无惩罚。",
                ". Missing costs 10 trust and adds a 4 gold deposit. No penalty for skipping.",
              ),
          ),
        );
      lines.append(
        node(
          "small",
          code(t.returnEvent) +
            (r.benefit != null
              ? L(" 已收到 · ", " Received · ")
              : L(" 守约回礼 · ", " If kept · ")) +
            returnLine(id),
        ),
      );
    }
    if (t.state === "pledged" && !t.voluntary)
      lines.append(
        btn(
          L(
            "提前告知 · 信任 −2 · 延至 ",
            "Give notice · −2 trust · extend to ",
          ) + code(t.returnEvent),
          async () => {
            if (
              await command({
                action: "Notify",
                instance: v.id,
                id,
                version: v.pledges.version,
              })
            )
              draw();
          },
          "promiseNotice",
        ),
      );
  }
  card.append(lines);
}
function caveName(i){
  return [L("盐晶回廊","Saltglass Gallery"),L("鲸骨沉井","Whalebone Well"),L("鸣潮王座","Throne of the Tides")][i];
}
function caveAction(v,label,order,cls="caveAct"){
  const generation=game.generation;
  const b=btn(label,async()=>{
    if(b.disabled)return;
    b.disabled=true;
    if(order.kind==="forge"){
      const q=order.offer;
      if(!confirm(L("消耗一枚潮核和 ","Spend one core and ")+cargo(q.cost)+L("，为 "," to forge for ")+travelerName(q.owner)+" · "+toolName(q.tool)+L("？锻成后不能改选。","? This choice is permanent."))){
        b.disabled=false;return;
      }
    }
    if(order.kind==="leave"&&!confirm(L("撤回将放弃本次潮珠，口粮不退。确定撤回？","Withdraw and forfeit this run’s pearls and ration?"))){b.disabled=false;return;}
    if(!await command({action:"Dive",instance:v.id,generation,order})){await poll();draw();return;}
    else if(order.kind==="claim"||order.kind==="forge"||game.grotto.runs.at(-1)?.outcome==="won")chime();
    else if(order.kind==="move")tone(order.choice===4?196:330,.13);
    if(game.voyage?.id===v.id)await showDeck(7);
  },cls);
  return b;
}
function diveSkill(k){
  return [
    [L("测绘弱点","Map fault"),L("击 2，挡 2，蓄满力","Hit 2, block 2, full charge")],
    [L("药雾","Herbal mist"),L("恢复 4，挡 2","Heal 4, block 2")],
    [L("撑起闸门","Brace gate"),L("击 2，挡 5，蓄力 1","Hit 2, block 5, charge 1")],
    [L("探宝钩","Salvage hook"),L("击 2，挡 1，取 3 珠","Hit 2, block 1, gain 3 pearls")],
    [L("裂石箭","Stone splitter"),L("击 5，不格挡","Hit 5, no block")],
    [L("借浪","Turn the wave"),L("挡 5，击 1 加本轮冲击","Block 5, hit for 1 plus incoming impact")]
  ][k];
}
function guardian(i){
  return [L("石盐哨兵","Halite Sentinel"),L("潜钟机甲","Diving Bell"),L("逆潮巨像","Undertow Colossus")][i];
}
function caveArt(b,party){
  const art=node("canvas","");
  art.width=320;art.height=92;art.className="caveArt";
  art.ariaLabel=caveName(b.site)+" · "+(b.depth===3?guardian(b.site):L("潮路","Tidal path"));
  const ctx=art.getContext("2d");
  const [sky,stone,water,glow]=[
    ["#11283c","#266074","#32999d","#affdd7"],
    ["#201d3b","#484580","#586fc4","#9dedff"],
    ["#291e35","#804158","#bd675b","#ffe191"]][b.site];
  const ink="#0e1427",sand="#ffcc85",white="#fff3ce";
  const box=(x,y,w,h,a)=>rect(ctx,x,y,w,h,a);
  const pattern=n=>((n*197+b.phase)>>>0)%97;
  box(0,0,320,92,sky);
  for(let i=0;i<44;i++){
    const x=i*8,dy=pattern(i*171)%41;
    box(x,54-dy,9,24+dy,stone);
    box(x,0,9,5+dy%17,ink);
    if(i%3===0)box(x,0,3,18+dy%15,ink);
    box(x+4,24+dy%24,1,2,glow);
  }
  const waterline=70-(b.depth<3?b.tide:b.threat)*2;
  box(0,waterline,320,92-waterline,water);
  for(let i=0;i<76;i++)box((i*89)%320,waterline+pattern(i)%(91-waterline),2+i%10,1,i%4?stone:glow);
  for(const [x,w] of [[0,123],[198,122]]){
    box(x,61,w,13,ink);box(x,59,w,3,glow);box(x,62,w,5,stone);
    for(let i=0;i<w-9;i+=11)box(x+i,67,9,2+i%7,stone);
  }
  for(let i=0;i<3;i++){
    const x=129+i*22,y=55-(i%2)*8;
    box(x,y,15,6,ink);box(x,y,15,2,i<b.depth?sand:glow);
    if(i===b.depth)sprite(ctx,["..o..",".owo.","owwwo",".owo.","..o.."],{w:white,o:sand},x+3,y-15,2);
  }
  hero(ctx,39,59,party[0],2,0,1);
  hero(ctx,77,59,party[1],2,0,1);
  if(b.depth<3){
    for(let i=0;i<3;i++){
      const x=223+22*i,h=14+pattern(i*9)%18;
      for(let y=0;y<h;y++){
        const w=Math.min(y+1,7);
        box(x-w,59-h+y,w,1,glow);box(x,59-h+y,w,1,water);
      }
    }
  }else{
    const shell=[
      [".....g..g....","....gagggg...","..gggaaaaag..","..gahhhaaag..",".ga#######ag.","gag#wwww#aga#","gag######aga#","#aaaggaagaaa#",".#aggggggaag.","..##a##a###..","..#aa..aaa#.."],
      [".....hhh.....",".....#a#.....","...ggaaagg...","..gaahhhaag..",".gahaaaaaaag.",".ga#######ag.","#ga#wowow#ag#","#ga#######ag#",".gaaaaaaaaag.","ggaaahhhaaagg","#aa#######aa#"],
      ["g.....o.....g","ga...owo...ag","gag..owo..gag",".gahhggghhag.",".#a#######a#.","..g#owwow#g..","..g#######g..","gggaahhhaaagg","gaaghohohgaag","#aagggggggaa#","..#aa###aa#..","..aaa...aaa.."]
    ][b.site];
    sprite(ctx,shell,{g:glow,a:water,h:stone,"#":ink,o:sand,w:b.threat>=3?"#ff705f":white},226,59-shell.length*4,4);
    box(212,4,80,4,ink);box(213,5,Math.ceil(78*b.foe/b.max_foe),2,sand);
    for(let i=0;i<b.threat;i++)box(213+i*5,12,3,3,"#ff916e");
  }
  if(b.bell){
    const tint=b.hazard?"#ff8264":sand;
    sprite(ctx,["...ggg...","..gwwwg..",".ggggggg.",".ggg.ggg.",".ggg.ggg.","ggggggggg","...ggg..."],{g:tint,w:white},151,7,2);
    if(b.hazard)for(let j=0;j<=1;j++)for(let i=0;i<4;i++)box(218+j*65+i,29+i*3,2,8,tint);
  }
  for(let i=0;i<10;i++)box(12+i*10,8,8,4,i<b.life?glow:stone);
  for(let i=0;i<b.charge;i++)box(12+i*10,15,8,3,sand);
  return art;
}
function toolName(tool){
  return {plate:L("鳞潮甲","Scale plate"),line:L("浮鲸索","Whale line"),lantern:L("引潮灯","Tide lantern")}[tool];
}
function storyGear(tool){
  return {
    plate:L("护甲 · 受伤时最多减伤 5 点","Armor · prevent up to 5 damage"),
    line:L("救援索 · 受伤后生命低于 30 时回复 25","Rope · heal 25 if below 30 HP after damage"),
    lantern:L("探灯 · 搜索遗迹多得 6 金","Lamp · gain 6 extra gold at ruins")
  }[tool];
}
function toolEffect(q){
  if(q.tool==="plate")return L("首次受到战斗伤害时减免 ","First unblocked hit · prevent up to ")+q.gain;
  if(q.tool==="line")return L("首次潜水时耐力消耗减少 ","Stamina saved on first dive · up to ")+q.gain;
  return L("本次远征初始蓄力 +","Starting charge +")+(q.gain-1);
}
function coreLabel(rare){
  return rare?L("稀有 · 强化潮核","Rare · Brilliant core"):L("潮核","Tide core");
}
function toolIcon(tool,rare){
  const icon=node("canvas","");
  icon.width=16;icon.height=16;icon.className="forgeIcon";
  icon.ariaLabel=toolName(tool);
  const rows={
    plate:["..gg....gg..",".gwhg..ghwg.","gwhhgggghhwg","ghgghhhhgghg",".agghwwhgga.",".aghgwwghga.",".aghhggahga.",".agggghggga.",".ahggghhgga.","..aahhhhaa..","....aaaa...."],
    line:["....gggg....","..ggwhhwgg..",".gwggaaggwg.",".gha.gg.ahg.",".gha.gw.ahg.",".gwggggggwg.","..gahhhhag..","...agggga...",".....gha....","....agwg....","...ggha.....","..ghha......"],
    lantern:["....gggg....","...ga..ag...","...ga..ag...","..gggggggg..",".ghhgggghhg.","..aawwwwaa..","..ahwggwha..","..ahwggwha..","..aawwwwaa..",".ghhgggghhg.","..aaaaaaaa..",".....gg....."]
  };
  sprite(icon.getContext("2d"),rows[tool],{g:rare?"#ffc463":"#80dcca",h:rare?"#db8858":"#379d9d",w:"#fff2bd",a:"#284254"},2,2);
  return icon;
}
function caveForge(v,c){
  const unspent=c.cores.filter(k=>!k.made);
  if(!c.cores.length)return;
  const shop=div("caveSite forgeShop",node("b",L("潮核锻坊","Tide forge")+" · "+unspent.length+L(" 枚可用"," available")),
    node("small",L("每枚潮核只能使用一次。主线装备增加使用次数。持有人再次出发时，全队可选一件装备获得额外效果，不消耗主线次数。",
      "One craft per core. Add gear uses for the story. If the owner joins another expedition, bring one forged item for a bonus without spending those uses.")));
  for(const k of c.cores){
    const name=caveName(c.runs[k.run].site)+" · "+coreLabel(k.rare);
    if(k.made){
      const q=k.made;
      shop.append(div("forgedItem",toolIcon(q.tool,k.rare),node("small",name+" · "+travelerName(q.owner)+" · "+toolName(q.tool)+
        L(" · 已锻造 +"," · Forged +")+q.gain+" · "+toolEffect(q))));
      continue;
    }
    shop.append(node("b",name));
    if(game.speed){
      shop.append(node("small",L("暂停后选定持有人和配方。","Pause to select an owner and recipe.")));
      continue;
    }
    const recipes=div("caveActions");
    const select=i=>{
      recipes.replaceChildren();
      for(const q of k.plans.filter(p=>p.owner===i)){
        const missing=Object.entries(q.cost).filter(([key,n])=>v.ledger[key]<n)
          .map(([key,n])=>tr(names[key])+" "+(n-v.ledger[key])).join(" · ");
        const reason=q.before+q.gain>12?L("超出 12 次上限","Exceeds 12 uses"):
          missing?L("还缺 ","Missing ")+missing:"";
        const label=toolName(q.tool)+" · "+q.before+" → "+(q.before+q.gain);
        const b=caveAction(v,label,{kind:"forge",offer:q},"forgeTool");
        b.disabled=!!reason;
        b.dataset.tool=q.tool;
        recipes.append(div("recipe",div("forgedItem",toolIcon(q.tool,k.rare),b),
          node("small",L("主线 · ","Story · ")+storyGear(q.tool)),
          node("small",L("潮窟 · ","Caves · ")+toolEffect(q)),
          node("small",L("深潮 · ","Elite · ")+gearArt(q.tool,k.rare)[0]+" · "+linkDescription(gearArt(q.tool,k.rare)[1])),
          node("small",L("消耗 ","Cost ")+cargo(q.cost)),node("small",reason)));
      }
    };
    const owner=c.runs[k.run].team[0];
    const picker=field(L("持有人","Owner"),[0,1,2].map(travelerName),owner,select);
    picker.className="forgeOwner";
    select(owner);
    shop.append(picker,recipes);
  }
  page.append(shop);
}
function caveLoadout(v,c,camp){
  const d=c.runs.at(-1),b=c.board;
  const tools=c.cores.filter(k=>k.made&&d.team.includes(k.made.owner));
  if(!tools.length)return;
  if(b.turn===0){
    camp.append(node("small",L("出发前选一件，首次选路后锁定。也可不带装备。","Bring one item or travel light. Locks after the first fork.")));
    for(const k of tools){
      const q=k.made;
      const pick=caveAction(v,travelerName(q.owner)+" · "+toolName(q.tool)+" · "+toolEffect(q),{kind:"equip",run:k.run},"equipTool");
      pick.disabled=d.equipped===k.run;
      camp.append(div("forgedItem",toolIcon(q.tool,k.rare),pick));
    }
    if(d.equipped!=null)camp.append(caveAction(v,L("卸下装备","Unequip"),{kind:"equip",run:null},"unequipTool"));
  }
  if(d.equipped!=null){
    const q=c.runs[d.equipped].craft;
    const applied=b.triggered||b.tool==="lantern";
    camp.append(node("b",toolName(q.tool)+" · "+toolEffect(q)+(applied?L(" · 已生效"," · Applied"):L(" · 待触发"," · Ready"))));
  }
}
function gearArt(tool,rare){
  const n=rare?3:2;
  if(tool==="plate")return [L("鳞盾反冲","Scale bash"),[n,7,0,0,0]];
  if(tool==="line")return [L("鲸索回援","Reel in"),[2,2,n,0,0]];
  return [L("潮火齐明","Flare"),[n+1,1,0,2,0]];
}
function linkDescription(stats){
  const labels=[L("攻击","Hit"),L("格挡","Block"),L("治疗","Heal"),L("蓄力","Charge"),L("取珠","Pearls")];
  return stats.map((n,i)=>n?labels[i]+" "+n:"").filter(Boolean).join(" · ");
}
function eliteRule(site){
  return [L("盐壳 · 冲击大于零时，直击只造成 1 点伤害。","Salt shell · Strike deals only 1 during impacts."),
    L("失谐 · 冲击至少为 3 且实际受伤时，蓄力清空。","Dissonance · taking damage from impact 3 or higher clears charge."),
    L("震潮 · 每第 3 个战斗回合冲击 +2，已计入预告。","Quake · every third combat turn adds 2 to the displayed impact.")][site];
}
function moveName(b,team,id){
  if(id===9)return L("献珠回潮","Offer pearls");
  if(id===8)return gearArt(b.tool,b.rare)[0];
  if(id===7)return L("同心合击","Twin strike");
  if(id===5||id===6)return travelerName(team[id-5])+" · "+diveSkill(b.roles[id-5])[0];
  if(b.exposed&&id===2)return L("破绽直击","Exploit opening");
  return [L("高路","Ridge"),L("潜入潮池","Dive"),L("直击","Strike"),L("格挡","Brace"),L("破甲","Shatter")][id];
}
function showAdvice(c,b,camp){
  if(c.advice==null)return;
  const note=div("caveAdvice");
  const hint=btn(L("听取战术建议","Ask for tactics"),()=>{
    const choice=c.moves.find(m=>m.id===c.advice);
    const result=choice.end==="lost"?L("此招仍会败退，考虑撤回。","This still loses. Consider withdrawing."):
      choice.end==="won"?L("这一击能取胜。","This move wins."):
      L("推演最多三回合，未计算战后收益。","Looks ahead up to three turns. Ignores the reward split.");
    note.replaceChildren(node("b",moveName(b,c.runs.at(-1).team,c.advice)),
      node("small",result+" "+L("剩余耐力 ","Stamina left ")+choice.life+L(" · 守卫 "," · Guardian ")+choice.foe+
      L(" · 蓄力 "," · Charge ")+choice.charge+L(" · 潮珠 "," · Pearls ")+choice.pearls));
  },"askTactics");
  note.append(hint);
  camp.append(note);
}
function caveTurn(v,c,camp){
  const b=c.board;
  camp.append(caveArt(b,c.runs.at(-1).team));
  if(b.turn===0){
    camp.append(caveAction(v,b.bell?L("收钟 · 恢复普通路线","Silence bell · normal route"):L("敲响深潮钟 · 挑战精英","Ring the deep bell · elite"),{kind:"bell",enabled:!b.bell},"bellToggle"),
      node("small",L("守卫强度 +3。胜利时额外 4 颗潮珠计入战利品。首次选路后锁定，失败照常消耗尝试次数。","Guardian strength +3. Win for 4 extra pearls at settlement. Locks at the first fork. Defeat still uses an attempt.")));
  }
  if(b.bell)camp.append(div(b.hazard?"eliteAlert":"eliteRule",
    node("b",L("深潮挑战 · 胜利额外 4 珠","Deep tide · +4 pearls on victory")),
    node("small",bellGoals().join(" · ")),
    node("small",(b.hazard?L("本回合生效 · ","Active this turn · "):"")+eliteRule(b.site))));
  caveLoadout(v,c,camp);
  const dives=c.runs.at(-1).moves.slice(0,3).filter(m=>m===1).length;
  const hint=dives>=2||b.depth===3?"":
    dives+3-b.depth<2?L(" · 本次已无法强化"," · Too few forks left to upgrade"):
    L(" · 潜入潮池两次可强化 "," · Dive twice to upgrade ")+dives+"/2";
  camp.append(node("small",L("胜利掉落 · ","Victory drop · ")+coreLabel(dives>=2)+hint));
  camp.append(node("b",L("队伍耐力 ","Party stamina ")+b.life+"/10 · "+L("潮珠 ","Tide pearls ")+b.pearls));
  if(b.depth<3){
    const room=[L("滴水石门","Weeping arch"),L("蓝火栈桥","Bluefire bridge"),L("涨潮裂隙","Flooded cleft")][b.depth];
    camp.append(node("b",(b.depth+1)+" / 3  "+room),node("small",L("潮力 ","Surge ")+b.tide+
      L(" · 高路恢复 1 点耐力。低路冒险取珠。"," · Rest on the ridge for 1 stamina or brave the tide for pearls.")));
  }
  if(b.depth===3){
    if(b.level===2&&b.site===2)camp.append(node("small",L("王座将在第 8 回合结束时淹没。巨像半血后每次冲击增强 1 点。",
      "The throne floods after turn 8. Below half strength, the Colossus adds 1 to each impact.")));
    if(b.exposed)camp.append(node("b",L("破绽！直击造成 4 点伤害。此时格挡不会反击或蓄力。","Opening! Strike for 4. Bracing now gives no counter or charge.")));
    camp.append(node("b",guardian(b.site)+" · "+b.foe+"/"+b.max_foe),
      node("small",L("下次冲击 ","Next impact ")+b.threat+L(" · 蓄力 "," · Charge ")+b.charge+"/2"+
      L(" · 剩余回合 "," · Turns left ")+b.turns_left),
      node("small",L("直击基础伤害 2。格挡减伤 4，反击 1 并蓄力。满 2 层可破甲，造成 6 点伤害并减伤 1。压制守卫后免受反击。",
       "Strike normally deals 2. Brace blocks 4, counters for 1 and charges up. Spend 2 charges to hit for 6 and block 1. A finishing blow prevents retaliation.")));
  }
  if(b.bell){
    if(b.tool){
      const [title,stats]=gearArt(b.tool,b.rare);
      camp.append(node("small",title+" · "+linkDescription(stats)+(b.invoked?L(" · 已用"," · Spent"):L(" · 每战一次"," · Once per battle"))));
    }
    if(!b.offered)camp.append(node("small",L("献珠 · 花 3 珠，回复 3 耐力，蓄力 +1，击 1 挡 3。每战一次，胜利加成不能预支。","Offer pearls · Spend 3 to heal 3, charge 1, hit 1 and guard 3. Once per battle. Victory pearls arrive later.")));
    const state=b.linked?L("已用","Spent"):b.used.every(Boolean)?L("就绪","Ready"):
      L("双方各用一次职业技后解锁","Use both profession skills to unlock");
    camp.append(node("small",L("同心合击 · ","Twin strike · ")+state+" · "+linkDescription(c.link)));
  }
  if(b.depth===3)b.roles.forEach((k,i)=>{
    const [skill,desc]=diveSkill(k);
    camp.append(node("small",travelerName(c.runs.at(-1).team[i])+" · "+skill+" · "+(b.used[i]?L("已用","Spent"):desc)));
  });
  showAdvice(c,b,camp);
  const actions=div("caveActions");
  for(const m of c.moves){
    const label=moveName(b,c.runs.at(-1).team,m.id);
    const effect=b.depth<3?L(" · 潮珠 "," · Pearls ")+m.pearls:L(" · 守卫 "," · Guardian ")+m.foe+L(" · 蓄力 "," · Charge ")+m.charge+
      (m.pearls!==b.pearls?L(" · 潮珠 "," · Pearls ")+m.pearls:"");
    const action=caveAction(v,label+L(" · 耐力 "," · Stamina ")+m.life+effect+(m.end==="lost"?L(" · 败退"," · Defeat"):""),
      {kind:"move",choice:m.id,turn:b.turn},"caveMove");
    action.dataset.move=String(m.id);
    actions.append(action);
  }
  camp.append(actions);
}
function caveReplay(d,index){
  const panel=div("study");
  const key={generation:game.generation,instance:game.voyage.id,run:index};
  let revision=0;
  function close(){
    revision++;
    panel.replaceChildren(btn(L("逐回合回放","Replay turns"),()=>frame(0),"openReplay"));
  }
  async function frame(step,branch=null,auto=false){
    const id=++revision;
    try{
      const response=await fetch("/cave-study",{method:"POST",headers:{"Content-Type":"application/json"},
        body:JSON.stringify({...key,step,branch,auto})});
      if(!response.ok)throw Error();
      const data=await response.json();
      if(id!==revision)return;
      const b=data.board;
      const nav=div("studyNav");
      if(branch){
        const moves=data.branch;
        if(moves.length)nav.append(btn(L("撤销试招","Undo practice move"),()=>frame(step,moves.slice(0,-1)),"undoPractice"));
        nav.append(btn(L("返回原记录","Original timeline"),()=>frame(step),"exitPractice"));
        if(!data.end && b.depth===3)nav.append(btn(L("自动试打至结束","Simulate battle"),()=>frame(step,moves,true),"autoPractice"));
      }else{
        if(!data.end)nav.append(btn(L("从这里试演","Try another move"),()=>frame(step,[]),"enterPractice"));
        if(step)nav.append(btn(L("上一步","Back"),()=>frame(step-1),"prevReplay"));
        if(data.next!=null)nav.append(btn(moveName(b,d.team,data.next)+" →",()=>frame(step+1),"nextReplay"));
        if(step<d.moves.length)nav.append(btn(L("看结局","Jump to end"),()=>frame(d.moves.length),"lastReplay"));
      }
      nav.append(btn(L("收起","Close"),close,"closeReplay"));
      const title=node("b",branch?L("试演 · 不存档、不发奖","Practice · no saves or rewards"):L("回放 · ","Replay · ")+step+" / "+d.moves.length);
      const status=node("small",L("耐力 ","Stamina ")+b.life+L(" · 潮珠 "," · Pearls ")+b.pearls+
        (b.depth<3?L(" · 潮力 "," · Surge ")+b.tide:L(" · 守卫 "," · Guardian ")+b.foe+
          L(" · 蓄力 "," · Charge ")+b.charge+L(" · 余下回合 "," · Turns left ")+b.turns_left));
      panel.replaceChildren(title,caveArt(b,d.team),status,nav);
      if(data.end==="lost")panel.append(node("b",b.life===0?L("耐力耗尽","Out of stamina"):L("涨潮淹没了战场","The arena flooded")));
      else if(data.end==="won")panel.append(node("b",L("守卫已压制","Guardian subdued")));
      else if(!branch&&data.next==null)panel.append(node("b",L("撤回营地","Withdrew")));
      else if(b.depth===3)panel.append(node("small",L("本轮冲击 ","Incoming impact ")+b.threat+(b.hazard?" · "+eliteRule(b.site):"")));
      if(branch){
        const transcript=data.branch.map((m,i)=>moveName({...b,exposed:false},d.team,m)).join(" → ");
        panel.append(node("small",L("从第 ","From turn ")+(step+1)+" · "+(transcript||L("请选择试招","Pick a move"))));
        if(!data.end){
          const options=div("caveActions");
          for(const m of data.options){
            const choice=btn(moveName(b,d.team,m.id)+L(" · 耐力 "," · Stamina ")+m.life+
              (b.depth===3?L(" · 守卫 "," · Guardian ")+m.foe:L(" · 潮珠 "," · Pearls ")+m.pearls),
              ()=>frame(step,[...data.branch,m.id]),"practiceMove");
            choice.dataset.move=String(m.id);
            options.append(choice);
          }
          panel.append(options);
        }
      }
    }catch{
      if(id===revision)panel.replaceChildren(node("small",L("回放中断，请重新打开年表。","Replay interrupted. Reopen History.")),btn(L("收起","Close"),close));
    }
  }
  close();
  return panel;
}
function bellGoals(){
  return [L("三次潜水","Dive three times"),L("发动合击","Use Twin strike"),L("结算耐力至少 7","Finish at 7+ stamina")];
}
function bellHonors(c){
  const h=c.honors, medals=h.medals.reduce((a,b)=>a+b,0);
  const box=div("bellHonors",node("b",L("深潮勋章","Deep tide medals")+" · "+medals+"/9"),
    node("small",L("精英胜利 ","Elite wins ")+h.clears+"/3 · "+h.points+L(" 分"," points")));
  if(h.clears===3)box.append(node("b",medals===9?L("九星领航员","Nine-star navigator"):L("三钟守望者","Keeper of three bells")));
  box.append(node("small",L("敲钟后击败守卫，每达成一项目标获一枚勋章。普通通关后该处不再开放。","Ring before a win to earn one medal per goal. A normal win also closes that ruin.")),
    node("small",bellGoals().join(" · ")));
  return box;
}
function caveHistory(runs){
  const section=div("cavePlans",node("b",L("潮窟纪事","Cave log")));
  for(const [i,d] of [...runs].reverse().entries()){
    const names=d.team.map(i=>travelerName(i)).join(" + ");
    const outcome={won:L("胜利","Victory"),lost:L("败退","Defeat"),left:L("撤回","Withdrew")}[d.outcome]||L("进行中","In progress");
    section.append(node("small","#"+d.tick+" · "+caveName(d.site)+" · "+names+(d.bell?L(" · 深潮"," · Deep tide"):"")+" · "+outcome+" · "+d.moves.length+L(" 回合"," turns")+
      (d.bonds?L(" · 双方信任 +"," · Trust +")+d.bonds.join(" / +"):"")+
      (d.prize?" · "+prizeLabel(d.prize):d.outcome==="won"?L(" · 待领取"," · Claim pending"):"")+
      (d.craft?" · #"+d.craft.tick+" "+travelerName(d.craft.owner)+" · "+toolName(d.craft.tool)+" −"+cargo(d.craft.cost):"")+
      (d.equipped!=null?L(" · 携带 "," · Equipped ")+toolName(game.grotto.runs[d.equipped].craft.tool):"")));
    const index=game.grotto.runs.length-1-i;
    const result=game.grotto.honors.scores.find(s=>s.run===index);
    if(result){
      const awards=div("bellScore",node("b","+"+result.score+L(" 分"," points")));
      bellGoals().forEach((name,i)=>awards.append(node("small",(result.goals[i]?"★ ":"☆ ")+name)));
      awards.append(node("small",L("余下回合 ","Turns left ")+result.left+L(" · 耐力 "," · Stamina ")+result.life+
        L(" · 剩余潮珠 "," · Pearls left ")+result.pearls));
      section.append(awards);
    }
    if(d.outcome && d.moves.length)section.append(caveReplay(d,index));
  }
  page.append(section);
}
function prizeLabel(p){
  if(p.split==="sell")return L("变卖 · 公账 +","Sell · Shared gold +")+p.gold+L(" 金","");
  if(p.split==="supply")return L("补给 · 铜 +","Supplies · Ore +")+p.ore+L(" · 药草 +"," · Herbs +")+p.herbs;
  return L("捐给","Give to ")+harborName(p.port)+L(" · 港药 +"," · Local herbs +")+p.herbs+L(" · 信任最多 +"," · Trust up to +")+p.trust;
}
function cavePage(v,c){
  page.append(node("h3",L("潮窟远征","Tide caves")),
    node("small",L("每章解锁一处遗迹。错过的洞窟可以回访。","One ruin opens per chapter. Earlier caves remain available.")));
  if(c.active){
    const d=c.runs.at(-1);
    const camp=div("caveSite",node("b",caveName(d.site)+" · "+d.team.map(travelerName).join(" + ")),
      node("small",L("回合制探险，世界暂停。退出不会退回口粮。胜利后相互信任 +2，两人都用过技能则 +3，上限 100。",
        "Turn-based. The world waits. Rations are spent on entry. Win for +2 mutual trust, or +3 if both used a skill, capped at 100.")));
    caveTurn(v,c,camp);
    camp.append(caveAction(v,L("撤回营地","Withdraw"),{kind:"leave"},"caveLeave"));
    page.append(camp);
    return;
  }
  page.append(bellHonors(c));
  if(c.runs.length){
    const last=c.runs.at(-1);
    caveHistory([last]);
    page.append(node("b",caveName(last.site)+" · "+
      (last.outcome==="won"?L("守卫已压制","Guardian subdued"):last.outcome==="lost"?L("败退，可另行组队","Defeated. Regroup at camp."):L("主动撤回","Withdrew"))));
  }
  if(game.speed)page.append(btn(L("暂停并组队","Pause to form party"),async()=>{await command({action:"Speed",value:0});draw();},"cavePause"));
  page.append(node("small",L("每处可尝试 3 次，每次从公账支出 1 份口粮。进行中的任务结束后再出发。","Three attempts per ruin. Spend 1 shared ration per entry. Finish any active mission first.")));
  for(const claim of c.claims){
    const prize=div("caveSite",node("b",caveName(c.runs[claim.run].site)+L(" · 选择一项战利品"," · Choose one reward")));
    if(!game.speed)for(const p of claim.options)prize.append(caveAction(v,prizeLabel(p),{kind:"claim",run:claim.run,split:p.split},"caveClaim"));
    else prize.append(node("small",L("暂停领取","Pause to claim")));
    page.append(prize);
  }
  caveForge(v,c);
  const plans=div("cavePlans",node("b",L("谁愿意同行","Who will join?")));
  const refusals={busy:L("有约在身或正在休息","On duty or resting"),ban:L("不参加探险","Exploration ruled out"),
    weak:L("需要 30 生命、12 体力","Needs 30 HP and 12 energy"),wary:L("心神不宁，先休息","Too wary to leave")};
  c.crew.forEach((person,i)=>{
    const j=person.invite;
    plans.append(node("small",travelerName(i)+" · "+presets[v.callings[i].role][en?5:0]+" · "+diveSkill(v.callings[i].role)[0]+"　"+
      (j==null?(refusals[person.decline]||L("暂无合适同伴","No willing partner")):
      L("邀请 ","Invites ")+travelerName(j)+L(" · 信任 "," · Trust ")+v.people[i].trust[j])));
  });
  plans.append(node("small",L("旅人按信任、性格和职业互补性邀请同伴。任何一方信任低于 −5 都不会结伴。",
    "Travelers weigh trust, temperament and complementary skills. Either side can refuse below −5 trust.")));
  page.append(plans);
  for(const site of c.sites){
    const card=div("caveSite",node("b","0"+(site.id+1)+"  ·  "+caveName(site.id)),
      node("small",harborName(site.island)+L(" · 离港直线格距 "," · Grid distance from port ")+site.distance));
    if(!site.open)card.append(node("small",L("解锁于 ","Unlocks at ")+code(site.chapter)));
    else card.append(btn(L("在地图上定位遗迹","Locate ruin"),()=>{
      closeDeck();closePort();setFollow(false);
      cx=X(site.pos);cy=Y(site.pos);scale=Math.max(24,scale);
    },"caveLocate"));
    if(site.won)card.append(node("b",L("已通关","Cleared")));
    else if(site.open){
      card.append(node("small",L("剩余次数 ","Attempts left ")+(3-site.tries)+" · "+L("公账口粮 ","Rations ")+v.ledger.food));
      if(site.ready)c.crew.forEach(({invite:j},i)=>{
        if(j!=null)card.append(caveAction(v,travelerName(i)+" + "+travelerName(j)+L(" · 出发 −1 粮"," · Enter −1 food"),
          {kind:"enter",site:site.id,team:[i,j]},"caveEnter"));
      });
    }
    page.append(card);
  }
}
function people(v) {
  if(game.grotto?.cores?.some(k=>k.made)){
    const rack=div("caveSite",node("b",L("潮窟装备","Cave gear")));
    for(const {made:q} of game.grotto.cores.filter(k=>k.made)){
      rack.append(div("forgedItem",toolIcon(q.tool,q.gain===3),node("small",travelerName(q.owner)+" · "+toolName(q.tool)+" · "+toolEffect(q))));
    }
    page.append(rack);
  }
  if(v.recovery)recoveryPanel(v);
  if (v.word) wordStatus(v);
  if(v.storm_log)stormReceipt(v);
  if (v.callings && game.milestones) {
    page.append(
      node("h3", L("三个人的心愿", "Personal quests")),
      node(
        "small",
        L(
          "每座岛只记录第一次成功。改写当前指令会改变行动，保留启航时的心愿。",
          "Only the first success per island counts. Editing current orders preserves the original quest.",
        ),
      ),
    );
    v.callings.forEach((c, i) => page.append(callingCard(v, i, c)));
  }
  const arcs = [
    [
      L("同伴 · 让船的那天", "Partners · the day of the crossing"),
      L(
        "「欠过的情可以还，失去的信任呢？」帮工匠送去矿井支架。双方信任各加 6。",
        "“Favors can be repaid. What about trust?” Deliver pit props. Both couriers gain 6 trust.",
      ),
    ],
    [
      L("澄 · 海图上的最后一笔", "Cheng · the missing line"),
      L(
        "「缺的那条线在夜里才看得见。」陪澄夜测，得线索和探灯。",
        "“That line only appears by night.” Survey with Cheng for a tide clue and lamp.",
      ),
    ],
    [
      L("林医师 · 第二把钥匙", "Dr Lin · a second key"),
      L(
        "「如果我出诊了，谁来开门？」亲自送药，解锁诊所与药圃。",
        "“Who opens the door when I’m on rounds?” Hand-deliver herbs to open the clinic and garden.",
      ),
    ],
    [
      L("阿汐 · 谁来掌锤", "Axi · the hammer"),
      L(
        "「上次是我教你，这次你来。」送来铜钉，得木材 2 和护甲 2。",
        "“I taught you last time. Show me.” Deliver ore for 2 wood and 2 armor uses.",
      ),
    ],
    [
      L("桐伯 · 账页的背面", "Tong · on the reverse"),
      L(
        "「我在背面记下了你替谁搬过货。」帮码头补给，抵债 5 金，获铜 1。",
        "“I wrote down everyone you helped.” Supply the pier to clear 5 debt and gain 1 ore.",
      ),
    ],
    [
      L("幸存者 · 罗盘的主人", "Survivors · the compass"),
      L(
        "「送行的那天，把它交给学徒。」送来口粮，解锁导师和救援索。",
        "“Give it to the apprentice when we leave.” Deliver rations for a mentor and rope.",
      ),
    ],
  ];
  page.append(node("h3", L("六封私信", "Six private letters")));
  if (v.pledges)
    page.append(
      node(
        "small",
        v.pledges.delegate
          ? L(
              "旁观时旅人可代签、雇人、延期和派遣。切回主动可接手。",
              "In Watch mode travelers can promise, hire, extend and dispatch. Switch to Guided to take over.",
            )
          : L(
              "私信由你决定，旁观时也一样。",
              "You decide on letters, even in Watch mode.",
            ),
      ),
    );
  if (v.pledges)
    page.append(
      btn(
        v.pledges.delegate
          ? L("收回私信授权", "Revoke letter authority")
          : L("授权旅人处理私信", "Delegate letters"),
        async () => {
          if (
            !v.pledges.delegate &&
            !confirm(
              L(
                "允许旁观时签约、用公款雇人、延期和派单？可随时收回。",
                "Allow pledges, hiring with shared gold, extensions and dispatches in Watch mode? You can revoke at any time.",
              ),
            )
          )
            return;
          if (
            await command({
              action: "Mandate",
              instance: v.id,
              version: v.pledges.version,
              revision: v.pledges.mandate_revision,
              value: !v.pledges.delegate,
            })
          )
            draw();
        },
        "mandate",
      ),
    );
  for (const [id, t] of (game.threads ?? []).entries()) {
    const card = node("article", ""),
      person = game.agents[t.agent].persona.name;
    card.id = "promise" + id;
    card.append(
      node(
        "b",
        arcs[id][0] + "  ·  " + code(t.source) + " → " + code(t.callback),
      ),
    );
    if (!t.opened) {
      card.append(node("small", L("等待 ", "Awaiting ") + story(t.source)[0]));
      page.append(card);
      continue;
    }
    card.append(
      node("p", arcs[id][1]),
      node("small", L("起因  ", "Origin  ") + story(t.source)[2 + t.origin]),
    );
    if (t.outcome != null)
      card.append(
        node(
          "small",
          L("回访  ", "Follow-up  ") + story(t.callback)[2 + t.outcome],
        ),
      );
    if (v.pledges) promiseDetail(card, v, t, id, person);
    const cost = t.fee;
    if (t.answer == null) {
      const reply = async (choice) => {
        if (await command({ action: "Letter", instance: v.id, id, choice }))
          draw();
      };
      const pay = btn(
        L("托人代办 · 信任 +3 · ", "Hire help · trust +3 · ") +
          cost +
          L(" 金", " gold"),
        () => reply(1),
      );
      pay.disabled = v.ledger.gold < cost;
      const pending =
        v.pledges &&
        v.contracts.current?.agent === t.agent &&
        v.contracts.current.island === t.port;
      const sign = btn(
        pending
          ? L("请先结束同路委托", "Finish this trip first")
          : person +
              (t.voluntary
                ? L(" 志愿帮忙", " volunteers")
                : L(" 亲自承诺", " promises")),
        () => reply(0),
        "primary promiseSign",
      );
      sign.disabled = !!pending;
      card.append(div("actions", sign, pay));
    } else if (t.fulfilled && !v.pledges)
      card.append(
        div(
          "insight",
          t.answer === 1
            ? L("已委托完成", "Help arranged")
            : L("已亲自履约", "Promise kept"),
        ),
      );
    else if (!t.fulfilled)
      card.append(
        btn(
          person + L(" · 前往集市派遣", " · Dispatch at market"),
          () => {
            shoppingFor = null;
            port = t.port;
            selected = t.agent;
            return showDeck(1);
          },
          "promiseGo",
        ),
      );
    page.append(card);
  }
  page.append(node("h3", L("旅人记忆", "Traveler memories")));
  for (const [i, p] of v.people.entries()) {
    const a = game.agents[i],
      card = node("article", "");
    card.append(
      node(
        "b",
        a.persona.name +
          " · XP " +
          p.xp +
          " · Lv " +
          [2, 5, 9].filter((n) => p.xp >= n).length,
      ),
      node(
        "small",
        L(
          "2 点预估路程 · 5 点装备便宜 2 金 · 9 点护送海路加速",
          "2 XP estimate distance · 5 XP gear costs 2 less · 9 XP faster sea escorts",
        ),
      ),
      node("p", a.persona.prompt),
      node(
        "small",
        L("护甲 / 救援索 / 探灯  ", "Armor / rope / lamp  ") +
          [p.armor, p.rope, p.lamp].join(" / "),
      ),
    );
    if (game.bans) {
      const flags = div("actions");
      const locked =
        (game.post?.active&&v.mail.at(-1).agent===i) ||
        rescueLocked(i) ||
        game.field?.mission.agent === i ||
        (i > 0 && (v.event === 7 || (v.event === 8 && !v.waiting))) ||
        v.contracts.current?.agent === i;
      [
        L("禁猎", "No hunting"),
        L("禁伐", "No logging"),
        L("禁采矿", "No mining"),
        L("禁渔", "No fishing"),
      ].forEach((name, k) => {
        const on = game.bans[i][k];
        const button = btn(
          (on ? "✓ " : "") + name,
          async () => {
            if (
              await command({
                action: "Ban",
                index: i,
                kind: k,
                enabled: !on,
                revision: a.revision,
                generation: game.generation,
              })
            ) {
              draw();
              if (on && game.bans[i][k])
                $("warning").textContent = L(
                  "原有性格或心愿仍包含这条禁令。",
                  "This rule also appears in the original soul or wish.",
                );
            }
          },
          on ? "on" : "",
        );
        button.disabled = locked;
        flags.append(button);
      });
      card.append(flags);
    }
    for (let j = 0; j < 3; j++)
      if (i !== j)
        card.append(
          node(
            "small",
            game.agents[j].persona.name +
              " · " +
              L("信任 ", "Trust ") +
              p.trust[j] +
              L(" · 欠人情 ", " · Favors owed ") +
              p.favor[j],
          ),
        );
    card.append(
      node(
        "p",
        L("亲历　", "Witnessed   ") +
          p.facts.map((e) => story(e)[0]).join(" · "),
      ),
    );
    for(const m of v.mail??[])if(m.agent===i&&m.arrived!=null)card.append(postReceipt(m));
    card.append(
      btn(L("跟随", "Follow"), () => {
        selected = i;
        setFollow(true);
        closeDeck();
        show();
      }),
    );
    page.append(card);
  }
}
function seasonReport(v) {
  for(const m of v.mail??[])page.append(postReceipt(m));
  if(v.rounds?.length){
    const receipts=v.rounds.flatMap(r=>r.visits), total=receipts.reduce((n,r)=>n+r.served,0);
    const summary=div("roundsPaper",node("strong",L("绿太阳巡诊 · 照护 ","Green Sun rounds · Visits ")+total+
      L(" · 新诊所 "," · New clinics ")+receipts.filter(r=>r.opened).length));
    const staffed=new Set();
    let carried=null;
    for(const r of receipts){
      summary.append(node("small",code(r.event)+"   "+visitLine(r)));
      if(r.repeat&&staffed.has(r.port)&&carried==null)carried=r.port;
      if(r.opened)staffed.add(r.port);
    }
    if(carried!=null)summary.append(node("strong",harborName(carried)+L(" 的巡诊棚下季继续开放，信任 +4。"," keeps its clinic next season. Trust +4.")));
    page.append(summary);
  }
  const rescues = (v.rescues ?? []).filter((r) => r.finished != null);
  const surveys = v.journal?.missions ?? [];
  const lines = game.threads ?? [];
  page.append(
    node("h3", L("这一季，你改变了什么？", "What changed this season?")),
    div(
      "insight",
      [
        L("准时调查 ", "On-time surveys ") +
          surveys.filter((m) => m.arrived != null && m.arrived <= m.deadline)
            .length +
          "/" +
          surveys.length,
        L("同伴接应 ", "Peer rescues ") +
          rescues.filter((r) => r.helper != null).length +
          "/" +
          rescues.length,
        L("完成私信 ", "Letters resolved ") +
          lines.filter((t) => t.fulfilled).length +
          "/" +
          lines.length,
        L("尚欠 ", "Outstanding debt ") + v.debt,
      ].join(" · "),
    ),
  );
  promiseHistory(v);
  const atlas = node("canvas", "");
  atlas.width = map.w * 3;
  atlas.height = map.h * 3;
  atlas.className = "chart";
  const pen = atlas.getContext("2d");
  pen.imageSmoothingEnabled = false;
  pen.drawImage(terrain, 0, 0, atlas.width, atlas.height);
  const list = div("islands");
  for (const [i, p] of v.ports.entries()) {
    const site = game.sites.find(
      (s) => s.kind === "village" && s.island === i + 1,
    );
    if (!site) continue;
    const x = X(site.pos) * 3,
      y = Y(site.pos) * 3;
    rect(pen, x - 8, y - 8, 17, 17, "#092c32");
    pen.fillStyle = p.route ? "#ffdf89" : "#ffac98";
    pen.font = "bold 12px monospace";
    pen.fillText(String(i + 1), x - 3, y + 5);
    const row = node("article", "");
    row.append(
      node("b", i + 1 + " · " + tr(site.name)),
      node(
        "small",
        [
          p.route ? L("通航", "Open") : L("绕行", "Detour"),
          p.clinic ? L("诊所", "Clinic") : L("临时救护", "First aid"),
          L("候诊 ", "Queue ") + p.patients,
          L("信任 ", "Trust ") + p.trust,
        ].join(" · "),
      ),
    );
    if (v.harbors)
      row.append(
        node(
          "small",
          L("收到口粮 ", "Rations received ") +
            v.harbors.staff[i].received +
            L(" · 委托 ", " · Jobs ") +
            v.contracts.completed[i],
        ),
      );
    list.append(row);
  }
  page.append(
    div("atlas", atlas, list),
    node("h3", L("旅人留下的记忆", "What the travelers remember")),
  );
  for (const [i, a] of game.agents.entries()) {
    const card = node("article", "");
    card.append(
      node("b", a.persona.name + " · XP " + v.people[i].xp),
      node("p", a.persona.prompt),
    );
    const witness = v.people[i].facts.filter((n) => n < 24).at(-1);
    const quest = v.callings?.[i];
    if (quest)
      card.append(
        node(
          "small",
          callingText(quest.role)[0] +
            " · " +
            quest.story.length +
            "/3" +
            (quest.story.length === 3
              ? quest.story[2].choice
                ? L(" · 港口人脉", " · Harbor ties")
                : L(" · 随身手艺", " · Personal craft")
              : ""),
        ),
      );
    if (witness)
      card.append(
        node(
          "small",
          story(witness)[0] +
            " · " +
            story(witness)[2 + v.history[witness - 1].choice],
        ),
      );
    for (const r of rescues.filter((r) => r.scout === i || r.helper === i)) {
      card.append(node("small", rescueName(r) + " · " + rescueResult(r)));
    }
    for (const t of lines.filter(
      (t) => t.agent === i && t.opened && t.answer === 0,
    )) {
      card.append(
        node(
          "small",
          story(t.source)[0] +
            " · " +
            (t.fulfilled
              ? L("已兑现承诺", "Promise kept")
              : L("仍在等你履约", "Promise pending")),
        ),
      );
    }
    page.append(card);
  }
}
function routes() {
  const v = game.voyage;
  const r = activeRescue();
  if (r) {
    const [x, y] = point(game.agents[r.scout].pos);
    ctx.save();
    ctx.strokeStyle = "#ffae79";
    ctx.lineWidth = 3;
    ctx.beginPath();
    ctx.arc(x, y, 17, 0, Math.PI * 2);
    ctx.stroke();
    ctx.restore();
  }
  const scout = game.field?.mission.agent;
  if (!r && scout == null && (v?.event !== 8 || v.waiting)) return;
  for (const i of r
    ? [r.scout, r.helper].filter((n) => n != null)
    : scout != null
      ? [scout]
      : [1, 2]) {
    const a = game.agents[i];
    ctx.strokeStyle = colors[i];
    ctx.lineWidth = 3;
    ctx.setLineDash([7, 5]);
    ctx.beginPath();
    ctx.moveTo(...point(a.pos));
    for (const pos of [...a.path].reverse()) ctx.lineTo(...point(pos));
    ctx.stroke();
    ctx.setLineDash([]);
  }
}
let booted = false;
function journalUpdate() {
  if (game.desktop && !booted) {
    booted = true;
    connectDesktop();
    showDeck(4);
  }
  const v = game.voyage,
    e = v?.event;
  $("book").textContent = L("航海日志", "Journal");
  $("back").textContent = L("返回地图", "Map");
  $("edit").disabled =
    (game.post?.active&&v.mail.at(-1).agent===selected) ||
    rescueLocked(selected) ||
    game.field?.mission.agent === selected ||
    !!(selected > 0 && (e === 7 || (e === 8 && !v.waiting))) ||
    v?.contracts?.current?.agent === selected;
  document
    .querySelectorAll("nav button")
    .forEach(
      (b) =>
        (b.disabled = !!(
          (v?.waiting || surveyWaiting()) &&
          !v.auto &&
          +b.dataset.speed
        )),
    );
  updateMentor(v);
  const dock = $("dock");
  $("mission").hidden = !v;
  if (!v) {
    if (!dock.lastChild || stamp !== "sandbox")
      dock.replaceChildren(
        btn(
          L("✦　开启三章航程", "✦　Start campaign"),
          () => showDeck(4),
          "primary",
        ),
      );
    stamp = "sandbox";
    noticed = "";
    return;
  }
  if(game.grotto?.active){
    $("edit").disabled=true;
    document.querySelectorAll("nav button").forEach(b=>{if(+b.dataset.speed)b.disabled=true;});
    $("mission").textContent=L("潮窟远征 · 继续","Caves · Resume");
    $("mission").onclick=()=>showDeck(7);
    if(stamp!=="dive:"+game.generation){
      stamp="dive:"+game.generation;
      dock.replaceChildren(btn(L("继续远征","Resume dive"),()=>showDeck(7),"primary"),
        btn(L("存档","Saves"),()=>showDeck(4)));
      if(journal.open && tab!==4 && tab!==5)showDeck(7);
    }
    return;
  }
  const current =
    JSON.stringify([
      game.rounds ? [game.generation,game.rounds] : null,
      tab===7 && [game.grotto,game.generation,game.speed,v.ledger.food],
      tab===8 && [Math.floor(game.tick/15),game.generation,game.speed,v.event],
      tab===9 && [Math.floor(game.tick/60),game.generation,game.speed],
      tab===12 && [game.tick,game.generation,game.speed,v.frontier?.revision],
      tab===20 && [game.generation,game.speed,Math.floor(game.tick/10),game.villageInfo?.wilds?.revision],
      tab===19 && [game.generation,game.speed,game.villageInfo?.sunletters?.revision],
      tab===18 && [game.generation,game.speed,Math.floor(game.tick/10)],
      tab===17 && [game.generation,game.speed,mentor.task?.receipt?.tick,mentor.task?.settled?.tick,mentor.task?.interrupted,game.cloud?.active],
      tab===16 && [game.generation,game.speed,game.villageInfo?.lifeboat?.revision],
      tab===15 && [game.generation,game.speed,game.villageInfo?.pilotage?.revision],
      (tab===13||tab===14) && [Math.floor(game.tick/20),game.generation,game.speed],
      tab===11 && [Math.floor(game.tick/12),game.generation,game.speed,game.achievements],
      tab===10 && [Math.floor(game.tick/30),game.generation,game.speed],
      game.council,
      game.crossingTalk, v.word,
      v.storm_log, e===7 && [v.ports[1].stock[2],v.ports[0].stock[1]],
      v.recovery,game.recoveryOffers&&[game.generation,game.recoveryOffers],
      game.post ? [game.generation,game.post,v.mail] : null,
      game.fair ? [game.generation, game.fair, v.fair, game.speed] : null,
      game.service ? [game.service,v.surplus,game.speed===0?game.tick:Math.floor(game.tick/12)] : null,
      v.pledges?.version,
      v.pledges?.mandate_revision,
      game.field?.strategy?.revision,
      game.field?.mission.agent==null && game.field ? [game.tick,game.field.estimates] : null,
      tab === 2 && v.pledges
        ? [v.ledger, game.prices, v.ports.map((p) => [p.route, p.stock])]
        : null,
      tab === 2 ? game.advice : null,
      v.guild?.revision,
      v.guild?.days,
      game.guild?.preview,
    ]) +
    JSON.stringify(v.alerts?.at(-1)) +
    JSON.stringify(game.watch) +
    JSON.stringify(game.milestones) +
    JSON.stringify(game.rescue) +
    JSON.stringify(activeRescue()) +
    JSON.stringify(game.field?.mission) +
    v.id +
    "-" +
    v.revision +
    "-" +
    v.waiting +
    "-" +
    v.auto +
    "-" +
    v.supplies +
    "-" +
    v.debt +
    "-" +
    v.fleet?.on_time +
    "-" +
    v.contracts?.current?.serial +
    "-" +
    v.encounters?.at(-1)?.plays.length+"-"+game.tactics?.revision;
  if (tab === 1 && journal.open) {
    const key = JSON.stringify([
      game.climate?.index,
      game.offers[port],
      shoppingFor?.world === v.id
        ? [game.prices, v.ports.map((p) => [p.route, p.stock])]
        : null,
      v.alerts?.map((r, i) => watchRisk(v, i)),
      v.harbors?.staff[port],
      v.harbors?.priority,
      game.pharmacy,
      v.harbors?.reports,
      v.harbors?.relay?.board,
      v.harbors?.relay?.underway,
      v.harbors?.relay?.inbox,
      v.harbors?.reports?.map(r=>r?.deferred && game.tick<r.tick+360),
      v.harbors?.herbs_at_dawn,
      game.pharmacy && [game.generation,game.speed===0,v.ledger.gold,Math.floor(game.tick/30),v.harbors?.pharmacy?.boat?.path.length,
        v.harbors?.pharmacy?.boat?.wait,v.ports.map((p,i)=>[p.stock[2],p.patients,p.clinic,game.prices[i][2]])],
      v.guild?.revision,
      v.guild?.days,
      game.guild?.preview,
      v.harbors?.sailings.map((s) => [
        s.to,
        s.qty,
        Math.ceil(s.path.length / 5),
      ]),
      v.harbors && [
        Math.floor(game.tick / 30),
        v.ports.map((p) => p.stock[0]),
        v.harbors.staff[port].until > game.tick,
      ],
      v.works?.[port]?.revision,
      v.ports[port].served,
      game.fair ? [game.generation,game.fair,v.fair,game.speed] : null,
      game.service ? [game.service,v.surplus,game.speed===0?game.tick:Math.floor(game.tick/12)] : null,
      game.prices[port],
      v.ports[port].stock,
      v.ledger,
      selected,
    ]);
    if (page.marketKey !== key) {
      page.marketKey = key;
      draw();
    }
  }
  const label = e === 25 ? endings[v.ending][+en] : story(e)[0];
  const voyage = e === 8 && !v.waiting;
  if (voyage) {
    const cue = v.fleet.delivered.join("-") + !!v.fleet.on_time;
    if (cue !== lastAudio) {
      if (v.fleet.on_time) tone(196, 1.2);
      else if (v.fleet.delivered[0]) tone(659, 0.8);
      else if (v.fleet.delivered[1]) tone(880, 0.8);
      lastAudio = cue;
    }
  }
  const left = Math.max(0, (v.waiting ? v.opened + 20 : v.due) - game.tick);
  $("mission").textContent =
    code(e) +
    "  " +
    label +
    "　›\n" +
    (voyage
      ? verdict(v) +
        "\n" +
        (v.fleet.on_time
          ? L("风暴已至", "Storm arrived")
          : L("风暴倒计时 ", "Storm in ") + (v.opened + 90 - game.tick))
      : e === 25
        ? L("自由生活", "Free play")
        : v.waiting && !v.auto
          ? L("已暂停 · 打开来信", "Paused · Open letter")
          : (v.waiting
              ? L("自动决定 ", "Auto in ")
              : L("下一封信 ", "Next letter in ")) +
            left +
            L(" 步", " steps"));
  const m = game.field?.mission;
  if (m) {
    const msg =
      m.agent == null
        ? L("选人出发", "Choose scout")
        : m.arrived != null
          ? L("现场决定", "On-site decision")
          : game.agents[m.agent].persona.name +
            " → " +
            tr(game.sites[game.agents[m.agent].dest].name);
    $("mission").textContent =
      surveyName(m) +
      "　›\n" +
      msg +
      " · " +
      (surveyWaiting() && !v.auto
        ? L("暂停", "Paused")
        : L("潮窗 ", "Tide ") + (m.deadline - game.tick));
  }
  const rescue = activeRescue();
  if (rescue) {
    const limit = rescue.ward_until ?? rescue.deadline;
    $("mission").textContent =
      rescueName(rescue) +
      "　›\n" +
      game.agents[rescue.scout].persona.name +
      " · " +
      rescueStage(rescue) +
      (surveyWaiting() && !v.auto
        ? L(" · 暂停", " · Paused")
        : limit != null
          ? " · " + (limit - game.tick)
          : "");
  }
  if (game.watch)
    $("mission").textContent =
      watchText(game.watch.id)[0] +
      "　›\n" +
      L("余力 ", "Energy ") +
      game.watch.left +
      " · " +
      (v.auto ? L("自动指路", "Auto guide") : L("暂停", "Paused"));
  if(game.post?.active){
    const letter=v.mail.at(-1),o=letter.second??letter.first;
    $("mission").textContent=postTitle(e)+"　›\n"+(game.post.signal?L("等待信号","Awaiting signal"):
      tr(game.agents[o.agent].persona.name)+" → "+harborName(o.port)+" · "+(o.deadline-game.tick));
  }
  $("mission").onclick = () => showDeck(0);
  if (stamp !== current) {
    stamp = current;
    dock.replaceChildren(
      btn(L("来信", "Letter"), () => showDeck(0), "primary"),
      btn(L("集市", "Market"), () => showDeck(1)),
      btn(
        L("人物", "People") +
          (game.milestones?.some((m) => m.ready) ? " ✦" : ""),
        () => showDeck(2),
      ),
      game.tactics && !game.tactics.board.won && !game.tactics.board.lost ? node("small",L("战术中","Tactics")) : btn(v.auto ? L("旁观中", "Auto") : L("主动中", "Guided"), () =>
        command({ action: "Auto", instance: v.id, value: !v.auto }),
      ),
      node("small", provision(v)),
    );
    if (journal.open && tab === 0) draw();
    if (journal.open && tab === 1) draw();
    if (journal.open && (tab === 2||tab>=7&&tab!==17)) draw();
    if (journal.open && tab===17 && page.mentorStamp!==mentorStamp())draw();
    const notice =
      v.id +
      "-" +
      e +
      "-" +
      (game.post?.signal?"mail":game.post?.active?"transit":v.mail?.at(-1)?.event===e?"delivered":game.watch
        ? "watch"
        : (rescue?.stage ?? (m ? (m.arrived ?? "choose") : "main")));
    if (
      (((v.waiting || surveyWaiting()) && !v.auto) || e === 25) &&
      noticed !== notice
    ) {
      noticed = notice;
      if ($("almanac").open) $("almanac").close();
      if (!journal.open && !$("editor").open && !$("monitor").open) showDeck(0);
      chime();
    }
  }
  if (dock.lastChild) dock.lastChild.textContent = provision(v);
}
// Character art and receipts are presentation-only. The model and save never see these preferences.
const lookPalettes = [
  ["#ffc956","#ce5a37","#873d2e"], ["#ff93a1","#b64970","#692d52"],
  ["#7bdde2","#2688a0","#255272"], ["#b9eb9e","#478562","#224c43"],
  ["#d2b5ff","#9564c2","#493264"], ["#f3e9ca","#9d8475","#544257"],
];
const skinPairs = [["#ffdfae","#de916c"],["#df9967","#a75b3e"],["#a7684c","#704135"],["#ffedcf","#dfad86"]];
const hairPairs = [["#513633","#955136"],["#222839","#454158"],["#9b5124","#eda63f"],["#827e89","#eee4d4"]];
const styles = [
  ["...#####...","..#llllh#..",".#lhhllhh#.",".#hhhllhh#.",".#hhlhhhl#.","..h.hh..h.."],
  ["....###....","...#hlh#...","...#aaa#...","..#hlhhhl#.",".#lhhlhhh#.",".hh.....hh."],
  ["..###.###..",".#llh#hlh#.",".#ahhhaal#.",".#hhhhlhh#.",".#hhlhhlh#.",".hh.....hh."],
  ["...#####...","..#cccac#..",".#ccaaccc#.",".#accccca#.","#bbbbbbbbb#","..h.....h.."],
];
const lookDefaults = [[3,0,0,0],[1,1,1,1],[0,3,2,2]];
const lookSizes = [styles.length,skinPairs.length,hairPairs.length,lookPalettes.length];
let looks = [], lookSlot = null, recalled = null, receiptStamp = "", wardrobeIndex = -1;
function savedLooks(slot) {
  return lookDefaults.map((fallback,i)=>{
    const values = pref("look."+slot+"."+i,"").split(",").map(Number);
    return values.length === 4 && values.every((v,j)=>Number.isInteger(v) && v>=0 && v<lookSizes[j])
      ? values : fallback.slice();
  });
}
function useLooks() {
  const slot = game.slot ?? 0;
  if (slot === lookSlot) return;
  lookSlot = slot;
  recalled = null;
  receiptStamp = "";
  looks = savedLooks(slot);
  wardrobeIndex=-1;
}
function travelerLook(i) {return looks[i] ?? lookDefaults[i];}
function gearFor(i) {
  const gear = game?.voyage?.people?.[i];
  return [gear?.armor??0,gear?.rope??0,gear?.lamp??0];
}
let restPending=false;
function showFeelings(g,i) {
  const clinic=$("clinicLink"), trip=g.pharmacy?.coordination;
  clinic.hidden=!trip;
  if(trip){
    clinic.textContent=(g.speed?L("暂停查看巡诊","Pause for clinic"):L("查看巡诊","View clinic"))+" · "+harborName(trip.port)+" #"+trip.eta;
    clinic.onclick=async()=>{
      if(game.speed&&!await command({action:"Speed",value:0}))return;
      await showDeck(1);
      page.querySelector?.(".clinicTransit")?.scrollIntoView?.({block:"nearest"});
    };
  }
  const link=$("appealLink"), pending=g.voyage?.harbors?.reports?.filter(r=>r?.response.state==="pending").length||0;
  const heard=g.voyage?.harbors?.relay?.inbox?.filter(Boolean).length||0;
  link.hidden=!pending&&!heard;
  if(pending||heard){
    link.textContent=pending?L("查看药讯 · ","Review shortages · ")+pending:L("港口传闻 · ","Harbor messages · ")+heard;
    link.onclick=async()=>{
      await showDeck(1);
      page.querySelector?.(pending?".pharmacy":".relay")?.scrollIntoView?.({block:"start"});
    };
  }
  const a=g.agents[i], f=a.feelings, m=g.wellbeing?.[i], box=$("feelings");
  box.hidden=!f||!m;
  if(box.hidden)return;
  const taking=m.block==="resting", paused=f.remaining>0 && !taking;
  const title=taking ? L("短休中","Resting") : paused ? L("短休暂缓","Rest on hold")
    : m.wary ? L("心神紧绷","On edge") : m.strain>=35 ? L("有些不安","Uneasy") :
      f.safety>=70 ? L("安心","Reassured") : L("平静","Calm");
  $("feelTitle").textContent=L("心绪 · ","Mood · ")+title+"　"+m.strain+" / "+m.threshold;
  box.classList.toggle("tense",m.wary);
  $("pressureLabel").textContent=L("压力 ","Stress ")+f.pressure;
  $("safetyLabel").textContent=L("安全感 ","Safety ")+f.safety;
  $("pressureMeter").value=f.pressure;
  $("safetyMeter").value=f.safety;
  const messages={
    duty:L("正在执行任务，短休暂不可用。","On assignment. Rest is unavailable."),
    sea:L("到陆地后才能短休。","Rest is available on land."),
    fresh:L("目前精力充足。","No break needed yet."),
    resting:L("剩余 ","Remaining ")+f.remaining+L(" 步。"," steps."),
    cooldown:L("还要等 ","Available in ")+m.cooldown+L(" 步。"," steps.")
  };
  $("feelDetail").textContent=L("紧张程度 / 个人阈值。体力低于 40 会增加紧张感。","Strain / personal threshold. Energy below 40 adds strain.")+" "+
    (m.wary ? L("下次规划可能暂缓狩猎或探险，先回村。","May stop at a village before the next hunt or expedition.") :
    L("不会因压力改变下个目标。","Stress won't change the next goal."))+
    (f.detour==null?"":L(" 上次避险 #"," Last diversion #")+f.detour);
  const names={
    injury:L("受伤","Injury"),storm:L("风浪中航行","Storm crossing"),exhaustion:L("体力耗尽","Exhaustion"),
    meal:L("吃干粮","Meal"),camp:L("扎营","Camp"),port:L("村庄休整","Village stop"),
    help:L("同伴及时接应","Timely rescue"),promise:L("领队守约","Promise kept"),
    breach:L("领队失约","Promise broken"),break:L("短休结束","Rest completed")
  };
  const sign=n=>n>0?"+"+n:String(n);
  $("feelHistory").replaceChildren(...f.recent.map(r=>div("feelEntry",
    node("span","#"+r.tick+"　"+names[r.cause]),
    node("small",L("压力 ","Stress ")+sign(r.pressure)+L(" · 安全感 "," · Safety ")+sign(r.safety)))));
  $("feelHint").textContent=L("每 30 步压力减 1，安全感向 55 靠近 1。","Every 30 steps stress drops by 1 and safety moves 1 toward 55.");
  $("restInfo").textContent=(messages[m.block]||"")+
    (paused? L(" 剩余 "," Remaining ")+f.remaining+L(" 步。"," steps."):"")+
    (!g.speed && f.remaining?L(" 游戏暂停，恢复时间后继续。"," Resume play to continue."):"");
  $("restCost").textContent=L("在陆地停留 18 步。结束时体力 +32、压力 −38、安全感 +16，数值限制在 0 到 100。冷却 180 步。任务优先。",
    "Stay on land for 18 steps. Gain 32 energy and 16 safety, lose 38 stress. Values stay within 0–100. Cooldown 180 steps. Assignments take priority.");
  const rest=$("restNow");
  rest.textContent=taking ? L("短休中 · ","Resting · ")+f.remaining : L("短休 18 步","Rest for 18 steps");
  rest.disabled=!!m.block||restPending;
  const rev=a.revision,epoch=g.generation;
  rest.onclick=async()=>{
    if(rest.disabled||restPending||selected!==i||game.generation!==epoch||game.agents[i].revision!==rev)return;
    restPending=true;
    rest.disabled=true;
    try {
      if(!await command({action:"Rest",generation:epoch,index:i,revision:rev})) await poll();
    } finally {
      restPending=false;
      if(game)showFeelings(game,selected);
    }
  };
}
function activityTitle(kind) {
  const texts={
    idle:["整备","Ready"],walk:["赶路","Walking"],boat:["航行","Sailing"],
    duty:["执行任务","On assignment"],hurt:["等待救助","Awaiting rescue"],
    food:["采摘浆果","Picking berries"],wood:["伐木","Chopping wood"],herb:["采集月光草","Gathering herbs"],
    ore:["开采铜矿","Mining copper"],wolf:["驱赶荒原狼","Driving off wolves"],fish:["钓鱼","Fishing"],
    meal:["吃干粮","Eating a ration"],camp:["扎营休息","Camping"],village:["回村休整","Village stop"],
    ruin:["探索遗迹","Exploring ruins"],tower:["点亮航灯","Lighting a beacon"],shortage:["材料不足","Missing materials"],
  };
  return (texts[kind]??texts.idle)[+en];
}
function activityPose(i) {
  const a=game.agents[i], r=game.activities?.[i]?.[0], rescue=activeRescue();
  if (rescue?.scout===i && rescue.stage!=="Approach") return "hurt";
  if (game.onDuty?.[i]) return "duty";
  if (game.wellbeing?.[i]?.block==="resting") return "camp";
  if (r && game.tick>=r.tick) {
    const age=game.tick-r.tick;
    if (r.kind==="meal" && age<2) return "meal";
    if (r.pos===a.pos && ((r.kind==="camp" && a.tired>0 && age<11) ||
        (r.site!=null && !a.path.length && a.dest==null && age<5))) return r.kind;
  }
  if (a.dest!=null) return map.tiles[a.pos]<2 ? "boat" : "walk";
  return "idle";
}
function poseFrame(pose,now) {
  if (reduced || !game.speed) return 1;
  const rate = pose==="camp" || pose==="idle" ? 410 : pose==="fish" ? 280 : 165;
  return Math.floor(now/rate)%4;
}
function traveler(c,x,y,i,k,pose,frame,facing=0,stride=false,draft=null,previewKit=null) {
  const [cut,skin,dye,coat]=draft ?? travelerLook(i);
  const [armor,rope,lamp]=draft ? [0,0,0] : gearFor(i);
  const kit=previewKit??(draft?null:game?.voyage?.frontier?.gear[i]);
  const walk=pose==="walk", boat=pose==="boat";
  const leg=walk?[0,1,0,-1][frame]:0;
  const wave=[0,1,0,-1][frame];
  const [a,b,d]=lookPalettes[coat], [f,s]=skinPairs[skin], [h,l]=hairPairs[dye];
  const pal={"#":"#172837",a,b,d,f,s,h,l,c:a,w:"#fff5cf",g:"#ffca55",o:"#bc642e",
    t:"#774128",m:"#c5e4eb",v:"#628da1",p:"#f06973",n:"#87ce73",u:"#427352"};
  const mirror=facing===-1, back=facing===2;
  const pixel=(u,v,w,ht,col)=>rect(c,x+(mirror?1-u-w:u)*k,y+v*k,w*k,ht*k,pal[col]);
  const stamp=(rows,u,v)=>sprite(c,mirror?rows.map(r=>[...r].reverse().join("")):rows,pal,
    x+(mirror?1-u-rows[0].length:u)*k,y+v*k,k);
  const down=frame===1 || frame===2;
  const camp=pose==="camp", gathering=["food","herb","ruin"].includes(pose);
  const lean=(camp?3:gathering&&down?2:pose==="hurt"?1:0)-(stride||walk&&leg?1:0);
  if(kit===1){
    pal.z="#48c4a1";pal.j="#a7f679";
    stamp(["...jzzzzz","..jzzuuuz",".jzzuuuuz","jzzuuuuz.","jzzujjz..",".jjj....."],-9,-7+lean+wave);
    pixel(-9,-4+wave,1,1,"j");pixel(-8,-8-wave,1,1,"g");
  }
  // Boots, coat, scarf, skin, hair, equipment and active hand tool.
  if(walk){
    for(const side of [-1,1]){
      const swing=side*leg, u=side<0?-2-leg:1+leg;
      pixel(u,-3,2,3-(swing<0?1:0),"#");
      pixel(u+1,swing<0?-2:-1,2,1,"t");
      if(swing>0)pixel(u,-3,2,1,"v");
    }
  }else{
    pixel(-2,-2,2,2,"#");pixel(stride?2:1,-2,2,2,"#");
    if(stride)pixel(-3,-1,2,1,"t");
  }
  stamp([".#####.","#baabb#","#bbabb#","#bbabb#","#ttgtt#","#bbdbb#",".ddddd."],-3,-8+lean);
  if(armor)stamp([".mmm.","mwvgm","vmmmv",".vvv."],-2,-7+lean);
  if(armor>1)stamp([".mm...mm.","mvvg.gvvm",".v.....v."],-4,-8+lean);
  stamp([".#####.","#fffff#","#fffff#","#sfffs#",".#sss#."],-3,-12+lean);
  if (back) stamp(["hhhhhhh","hlhhhlh",".hhhhh.","..hhh.."],-3,-12+lean);
  else {
    const shift=facing?1:0;
    for (const eye of [-2,1]) {
      pixel(eye+shift,-10+lean,camp?2:1,camp?1:2,"#");
      if(!camp) pixel(eye+shift,-10+lean,.5,.5,"w");
    }
    pixel(-2+shift,-9+lean,1,1,"p");
  }
  stamp(styles[cut],-5,-16+lean);
  if (cut===1) stamp(["lh","hh",".h"],-4,-10+lean);
  if (cut===2) {
    stamp(["hl","hh","lh","aa","hh"],-5,-11+lean);
    stamp(["hl","hh","lh","aa","hh"],3,-11+lean);
  }
  pixel(-3,-8+lean,7,1,"a");
  stamp([".ttt.","tdddt","tgggt","tdddt",".ttt."],-6,-7+lean);
  if(rope)stamp([".gg.","gwog","gttg",".gg.","..o.","..m."],-6,-7+lean);
  if(!back&&pose==="idle"&&frame===3)pixel(-2,-10+lean,5,1,"f");
  if(kit===0){
    stamp([".wmm.....mmw.","wmvvmmgmmvvmw",".mv..v.v..vm.","..v...m...v.."],-6,-8+lean);
    stamp(["..w..",".wmv.","..v.."],-2,-6+lean);
  }
  if(kit===3){
    pal.z="#ff83a5";pal.j="#ffe7aa";
    stamp(["z.......z","j.......j","wz.....zw","j.......j"],-4,-10+lean);
  }
  if(kit===4){
    pal.z="#d8a640";pal.j="#ffffaf";
    stamp(["jzz.....zzj","zvj.....jvz","zz.......zz","wj.......jw"],-5,-7+lean);
  }
  if(kit===5){
    pal.z="#db8bff";pal.j="#8450b6";
    stamp([".z..z...z..","zjzjwj.zwz.","nuzujnnuzun",".nuun.nnun."],-5,-16+lean);
  }
  if(kit===6){
    pal.z="#6cf1ff";pal.j="#23598a";
    stamp(["....g","zzzzm","jwjzm","zwj.m","jj..m","....m","....m","....m","....m","....m","....m"],-9,-17+lean+wave);
  }
  if(kit===2){
    stamp(["....g....","g..gwg..g","ogggpgggo",".ogwwwgo."],-4,-17+lean);
    pixel(5,-16+wave+lean,1,1,"g");
  }
  if(lamp){
    stamp([".t.","twt","tgt",".o."],-5,-4+lean);
    if(frame%2)pixel(-6,-3+lean,1,1,"w");
  }
  if (camp) {
    stamp(["...aaa...","..abbbb..",".abbbdbb.","#ddddddd#"],-4,-3);
    stamp(["...g...","..ggo..","..wgo..",".ogwoo.","ttttttt"],5,-5);
    pixel(8,-7-(frame%3),1,1,"g");
    pixel(5,-13-(frame%2),3,1,"w");pixel(6,-12-(frame%2),1,1,"w");pixel(5,-11-(frame%2),3,1,"w");
    return;
  }
  const hand = (u,v)=>{pixel(3,-7+lean,2,3,"b");pixel(u,v,2,2,"f");};
  if(boat){
    const dip=[-1,0,1,0][frame];
    for(let n=0;n<=7;n++)pixel(2+n,-8+n+Math.round(n*dip*.4),1,2,"t");
    stamp(["oo.","too",".tt"],8,-2+dip*3);
    hand(4,-6+dip);if(dip>0){pixel(11,-1,2,1,"m");pixel(12,-2,1,1,"w");}
  }else if(walk){
    hand(3-leg,-5+lean);
    stamp(["aab","bbd"],-6-wave,-8+lean);
    if(leg)pixel(-4,-1,1,1,"s");
  }else if (["ore","wood","tower","wolf"].includes(pose)) {
    const swing=[0,1,2,1][frame];
    for(let j=0;j<6;j++) pixel(4+Math.round(j*(swing+1)/3),-6+Math.round(j*(swing-1)*.85),1,2,"t");
    const u=4+Math.round(5*(swing+1)/3), v=-6+Math.round(5*(swing-1)*.85);
    if(pose==="wood") stamp(["..#mm#","ttvmmw","..vmmw","...vm#"],u-2,v-2);
    if(pose==="ore") stamp(["..wmv..",".mvttv.","v..t..v"],u-3,v-2);
    if(pose==="tower") stamp([".ggg.","gwowg","gwwgg",".vtv."],u-2,v-3);
    if(pose==="wolf") stamp(["....w","...wm","..wm.",".wm..","gmg..",".g..."],u-1,v-4);
    hand(4,-6+swing);
    if (swing===2) {pixel(8,-6,1,2,"w");pixel(11,-5,2,1,"g");pixel(12,-3,1,1,"w");}
  } else if (pose==="fish") {
    const rise=down?2:0;
    for(let j=0;j<=6;j++) pixel(4+j,-6-j+Math.round(rise*j/6),1,2,"t");
    pixel(10,-11+rise,.5,10-rise,"w");
    pixel(9,-2+rise/2,2,1,"p");pixel(9,-1+rise/2,2,1,"w");
    hand(4,-6);
  } else if (gathering) {
    hand(4,down?-3:-6);
    stamp(pose==="food"?[".n.n.","pp.pp","po.po"]:pose==="herb"?[".p.p.",".pwp.","nunun","..u.."]:[".ggg.","gwmwg",".ogo."],5,down?-4:-9);
  } else if (pose==="meal") {
    stamp([".ggg.","ggwgg","ooooo"],down?1:4,down?-9:-7);hand(4,down?-7:-5);
  } else if (pose==="village") {
    stamp([".gg.","gwog","gogg",".gg."],4,-10-(frame%3));hand(4,-6);
  } else if (pose==="hurt" || pose==="shortage") {
    stamp(pose==="hurt"?[".ppp.","ppwpp","pwwwp","ppwpp",".ppp."]:[".g.",".g.",".g.","...",".g."],4,-15);
    hand(3,-5);
  } else if(pose==="duty") {
    stamp(["wwwww","wpppw","wwpww","wwwww"],3,-7);hand(4,-5);
  } else hand(3,-5+(stride?1:0));
}
let portraitKey="";
function drawPortrait(now) {
  const pose=activityPose(selected), frame=poseFrame(pose,now);
  const key=[selected,pose,frame,...travelerLook(selected),...gearFor(selected),game.voyage?.frontier?.gear[selected]].join("/");
  if (key===portraitKey) return;
  portraitKey=key;
  const c=$("portrait").getContext("2d");
  rect(c,0,0,96,80,"#173739");
  rect(c,0,57,96,23,pose==="boat"?"#267783":"#386054");
  rect(c,0,61,96,19,"#244e48");
  rect(c,13,68,55,4,"#112f31");
  traveler(c,36,68,selected,4,pose,frame,0,pose==="walk"&&!reduced&&!!game.speed&&frame%2);
  if(pose==="boat") {
    rect(c,9,65,60,4,"#ffc972");rect(c,13,69,52,5,"#8b4f32");rect(c,18,74,42,2,"#72d2cc");
  }
}
function receiptText(r) {
  const names = en?["Gold","Food","Wood","Ore","Herbs","Relics","Renown","HP","Stamina"]:
    ["金","口粮","木材","铜矿","药草","遗物","声望","生命","体力"];
  return r.change.flatMap((n,i)=>n?[names[i]+" "+(n>0?"+":"")+n]:[]).join(" · ") || L("无个人收支","No personal change");
}
function lookFields() {
  return [
    [L("发型","Hair"),en?["Short","Bun","Braids","Brimmed hat"]:["短发","发髻","双辫","宽檐帽"]],
    [L("肤色","Skin"),en?["Honey","Amber","Umber","Ivory"]:["蜜色","琥珀","棕褐","象牙"]],
    [L("发色","Hair color"),en?["Chestnut","Midnight","Copper","Silver"]:["栗棕","墨黑","赤铜","银灰"]],
    [L("外衣","Coat"),en?["Sun","Rose","Sea","Moss","Lilac","Ivory"]:["暖阳","蔷薇","海蓝","青苔","丁香","月白"]],
  ];
}
function drawDresser() {
  const i=selected, box=$("dresser");
  wardrobeIndex=i;
  box.replaceChildren();
  const labels=lookFields();
  function apply(values) {
    if (i!==selected) return;
    looks[i]=values;
    keep("look."+lookSlot+"."+i,values.join(","));
    portraitKey="";
    show();
    drawPortrait(performance.now());
  }
  labels.forEach(([label,options],j)=>box.append(field(label,options,travelerLook(i)[j],value=>{
    if (!Number.isInteger(value) || value<0 || value>=options.length) return;
    const values=travelerLook(i).slice();values[j]=value;apply(values);
  })));
  box.append(btn(L("恢复默认外观","Reset look"),()=>{apply(lookDefaults[i].slice());drawDresser();}),
    node("small",L("外观按本机槽位和队伍位置保留，新旅程沿用。","Looks stay on this device by save slot and party position, including new journeys.")));
}
function updateActivities() {
  useLooks();
  const a=game.agents[selected], pose=activityPose(selected);
  $("doing").textContent=game.wellbeing?.[selected]?.block==="resting" ? L("短休中","Resting") : activityTitle(pose);
  const equipment=gearFor(selected);
  const gear=equipment.flatMap((n,j)=>n?[(en?["Armor","Rope","Lamp"]:["护甲","救援索","探灯"])[j]+" ×"+n]:[]);
  const item=game.voyage?.frontier?.gear[selected];
  if(item!=null)gear.push(relicName(item));
  $("loadout").textContent=gear.join(" · ") || L("未携带特殊装备","No special gear");
  $("wardrobe").textContent=L("更换外观","Appearance");
  if (!$("dresser").hidden && wardrobeIndex!==selected) drawDresser();
  const rows=game.activities?.[selected]??[];
  $("recent").textContent=L("行动回看","Activity")+" · "+rows.length+" / 5";
  if (recalled && (recalled.owner!==selected || !rows.some(r=>r.tick===recalled.tick && r.kind===recalled.kind && r.pos===recalled.pos))) recalled=null;
  if ($("receipts").hidden) return;
  const key=JSON.stringify([game.generation,game.slot,selected,rows]);
  if(key===receiptStamp) return;
  receiptStamp=key;
  const box=$("receipts");
  box.replaceChildren(node("small",rows.length?
    L("本次游玩的个人变化。点击定位，时间照常推进。","Personal changes this session. Click to locate without pausing."):
    L("等待首次行动。读档后重新记录。","Waiting for an action. Resets on load.")));
  for(const r of rows) {
    const site=game.sites[r.site];
    const title=activityTitle(r.kind)+" · "+(site?tr(site.name):"X "+X(r.pos)+" Y "+Y(r.pos));
    const item=btn("",()=>{
      if(key!==receiptStamp) return;
      closePort();setFollow(false);
      recalled={...r,owner:selected};
      cx=X(r.pos);cy=Y(r.pos);
      scale=Math.max(26,scale);
    });
    item.append(node("strong",title),node("small","#"+r.tick+" · "+clock(r.tick)),node("span",receiptText(r)));
    if(r.market)item.append(node("small",marketImpact(r.market)));
    box.append(item);
  }
  if(rows.length) box.append(btn(L("回到旅人","Follow traveler"),()=>setFollow(true)));
}
$("receipts").hidden=$("dresser").hidden=true;
for(const [button,box] of [["recent","receipts"],["wardrobe","dresser"]]) {
  $(button).onclick=()=>{
    if(!game) return;
    $(box).hidden=!$(box).hidden;
    if (box==="receipts" && $(box).hidden && recalled) setFollow(true);
    $(button).ariaExpanded=String(!$(box).hidden);
    updateActivities();
  };
}
let inspected = -1, trailOn = pref("trail","off")==="on";
function drawTrail(a) {
  const history = a.history ?? [];
  if (history.length < 2) return;
  ctx.save();
  ctx.lineWidth = 3;
  ctx.strokeStyle = "#113745";
  ctx.beginPath();
  let previous;
  for (const p of history) {
    if (previous==null || Math.abs(X(p)-X(previous))+Math.abs(Y(p)-Y(previous))!==1)
      ctx.moveTo(...point(p));
    else ctx.lineTo(...point(p));
    previous=p;
  }
  ctx.stroke();
  ctx.strokeStyle = "#69ffdd";
  ctx.lineWidth = 1.5;
  ctx.stroke();
  const k = scale<12 ? 1 : 2;
  for(let i=history.length-1;i>=0;i-=5) {
    const [x,y] = point(history[i]);
    rect(ctx,x-k-1,y-k-1,2*k+2,2*k+2,"#164651");
    rect(ctx,x-k,y-k,k*2,k*2,"#95ffe3");
  }
  ctx.restore();
}
function updateTrail(a) {
  $("trail").textContent = trailOn ? L("隐藏足迹","Hide trail") : L("足迹与计划","Trail & plan")+"  ·  "+keyFor("t");
  $("trail").ariaPressed=String(trailOn);
  $("trailInfo").hidden=!trailOn;
  if (!trailOn) return;
  const count = a.history?.length ?? 0;
  const dest = game.sites[a.dest];
  $("trailInfo").textContent = L("实线 · 最近 ","Solid · Last ")+count+L(" 个位置"," locations")+"\n"+
    (dest ? L("虚线 · ","Dashes · ")+tr(dest.name)+L("，还剩 ",", ")+a.path.length+L(" 格"," tiles left")
          : L("当前没有指定目的地","No current destination"));
}
$("trail").onclick=()=>{
  trailOn=!trailOn;
  keep("trail",trailOn?"on":"off");
  if(game) updateTrail(game.agents[selected]);
};
const clampMap = (v, limit) => Math.max(0, Math.min(limit-1, v));
function hitMap(x,y) {
  const name = portHits.find(p=>p.i>=0 && p.i<5 && p.nameBox &&
    x>=p.nameBox[0] && y>=p.nameBox[1] && x<=p.nameBox[2] && y<=p.nameBox[3]);
  const near = actorHits.filter(a=>Math.abs(x-a.x)<=6*a.k && y>=a.y-(scale<12?7:16)*a.k && y<=a.y+(scale<12?7:4)*a.k);
  if (near.length && (!name || scale>=12)) {
    const distance = a=>Math.hypot(a.x-x,a.y-y-5*a.k);
    near.sort((a,b)=>distance(a)-distance(b));
    return {traveler:true, i:near[0].i};
  }
  if (name) return name;
  const isle=outerHit(x,y);
  if(isle)return isle;
  return portHits.find(p=>p.i>=0 && p.i<5 &&
    Math.abs(x-p.x)<=Math.max(10,10*p.k) && y>=p.y-16*p.k && y<p.y+6);
}
function closePort() {
  inspected = -1;
  $("portCard").hidden = true;
  $("ports").classList.toggle("on",false);
}
function updatePortCard() {
  $("ports").textContent = L("五港","Ports");
  $("ports").title = L("巡看五港","Inspect ports")+" ("+keyFor("p")+")";
  if (inspected<0) return closePort();
  const town = game.sites.find(s=>s.kind==="village" && s.island===inspected+1);
  if (!town) return closePort();
  const p = game.voyage?.ports?.[inspected];
  $("portCard").hidden=false;
  $("ports").classList.toggle("on",true);
  $("portTitle").textContent = tr(town.name)+"  ·  "+(inspected+1)+" / 5";
  $("portClose").ariaLabel = L("关闭港口","Close port");
  $("portPrev").ariaLabel = L("上一港","Previous port");
  $("portNext").ariaLabel = L("下一港","Next port");
  $("portMarket").textContent = p ? L("前往集市","Open market") : L("返回旅人","Follow traveler");
  $("portStatus").textContent = p ?
    [p.route?L("通航","Open"):L("绕行 +3 金","Detour +3 gold"), p.clinic?L("诊所","Clinic"):L("临时救护","First aid"),
     L("候诊 ","Queue ")+p.patients].join(" · ") :
    L("村庄获赠药草 ","Herbs received ")+(town.level??0);
  $("villageOpen").hidden=!game.voyage?.living;
  $("villageOpen").textContent=L("村庄","Village");
  const census=game.voyage?.living?.villages;
  if(census)$("portStatus").textContent+=L(" · 居民 "," · Residents ")+game.voyage.living.towns[inspected].residents+"/"+game.villageInfo.beds[inspected];
  $("portStock").textContent = p ?
    L("口粮 ","Food ")+p.stock[0]+L(" · 药草 "," · Herbs ")+p.stock[2]+L(" · 信任 "," · Trust ")+p.trust :
    L("开启三章航程后可交易","Start a campaign to trade");
}
function inspectPort(i) {
  recalled=null;
  const town=game?.sites.find(s=>s.kind==="village" && s.island===i+1);
  if (!map || !town) return;
  inspected=i;
  setFollow(false);
  $("tip").hidden=true;
  cx=X(town.pos); cy=Y(town.pos);
  scale=Math.max(scale,24);
  updatePortCard();
}
$("ports").onclick=()=>inspected<0 ? inspectPort(0) : closePort();
$("portClose").onclick=closePort;
$("portPrev").onclick=()=>inspectPort((inspected+4)%5);
$("portNext").onclick=()=>inspectPort((inspected+1)%5);
$("villageOpen").onclick=()=>{
  if(inspected<0||!game.voyage?.living)return;
  villageFocus={id:game.voyage.id,k:inspected,person:null};
  closePort();
  return showDeck(9);
};
$("portMarket").onclick=()=>{
  if (inspected<0) return;
  if (!game.voyage) return setFollow(true);
  port=inspected;
  shoppingFor=null;
  closePort();
  return showDeck(1);
};
document.addEventListener?.("keydown", (event) => {
  const key=mapKeys[controls.indexOf(mapKeyCode(event.key))];
  if (inspected>=0 && !document.querySelector("dialog[open]") && event.key==="Escape") {
    closePort();
    return;
  }
  if (
    !game ||
    !key || event.isComposing || event.defaultPrevented || event.target.isContentEditable ||
    event.repeat ||
    event.altKey ||
    event.ctrlKey ||
    event.metaKey ||
    document.querySelector("dialog[open]") ||
    (event.target.closest("button,input,select,textarea") &&
      !(inspected>=0 && ["ports","portPrev","portNext","portMarket","portClose","villageOpen"].includes(event.target.id)
        && ["arrowleft","arrowright","p"].includes(key)))
  )
    return;
  event.preventDefault();
  if (key === "j") $("book").onclick();
  if (key === "c") $("weather").onclick();
  if (key === "t") $("trail").onclick();
  if (key === "p") $("ports").onclick();
  if(key==="o"&&game.voyage?.frontier&&game.outer&&!game.grotto?.active)openOuter();
  if (key === "g" && game.voyage) showDeck(11);
  if (key === "h" && game.voyage) showDeck(3);
  if (key === "f") setFollow(!follow);
  if (key === "m" && map) {
    recalled=null;
    closePort();
    setFollow(false);
    cx = (map.w - 1) / 2;
    cy = (map.h - 1) / 2;
    scale = Math.max(
      1,
      Math.min(ctx.canvas.clientWidth / map.w, ctx.canvas.clientHeight / map.h),
    );
  }
  if (["arrowleft", "arrowright"].includes(key)) {
    event.preventDefault();
    if (inspected>=0) return inspectPort((inspected+(key==="arrowleft"?4:1))%5);
    selected = (selected + (key === "arrowleft" ? 2 : 1)) % 3;
    setFollow(true);
    show();
  }
  if (["+", "=", "-"].includes(key)) zoom(key === "-" ? -4 : 4);
  if ([" ", "1", "3", "8"].includes(key)) {
    event.preventDefault();
    if ((game.voyage?.waiting || surveyWaiting()) && !game.voyage.auto) return;
    command({
      action: "Speed",
      value: key === " " ? (+(document.querySelector("nav button.on")?.dataset.speed ?? game.speed) ? 0 : 1) : +key,
    });
  }
});

function lifeGoods(){
  return [L("粮","Grain"),L("木","Wood"),L("药","Herbs"),L("铜","Ore")];
}
const careerKeys=["scout","heal","build","trade","supply","fish","rest"];
function vocationLabel(key){
  return [L("寻访遗迹","Explore ruins"),L("送药入村","Supply medicine"),L("点亮灯塔","Light beacons"),
    L("盈利交易","Profitable trade"),L("采集原料","Gather materials"),L("出海捕鱼","Fish"),L("休整","Rest")][careerKeys.indexOf(key)];
}
function lifeCard(v,i){
  const l=v.living.people[i], person=game.agents[i];
  const reasons=[L("暂时休养","Resting"),L("港口缺药","Medicine shortage"),L("积蓄不足","Low savings"),
    L("航线中断","Route closed"),L("出身所长","Background"),L("性格偏好","Temperament"),
    L("曾获资助","Past funding"),L("心愿与过往经历","Wishes and experience")];
  const waits=[L("等待下一次报价","Checking quotes"),L("商队在途","Convoy at sea"),L("忙碌或需休养","Busy or resting"),
    L("本人拒绝经商","Trade ruled out"),L("避开风暴","Waiting out storm"),L("预留生活费","Keeping a reserve"),
    L("暂无合适订单","No suitable orders")];
  const icon=node("canvas","");
  icon.className="lifePortrait";icon.width=54;icon.height=54;
  hero(icon.getContext("2d"),25,49,i,3,0,1);
  const goals=l.honors.map((n,k)=>n?vocationLabel(careerKeys[k])+" ×"+n:"").filter(Boolean);
  const marks=div("lifeMarks");
  for(let j=0;j<3;j++)marks.append(node("b",j<l.milestones?"◆":"◇"));
  const target=[2,3,1,2,4,4,0][careerKeys.indexOf(l.goal)];
  const card=div("lifeCard",div("lifeHead",icon,div("lifeLines",node("b",travelerName(i)+" · "+presets[v.callings[i].role][en?5:0]),
    node("small",L("个人存款 ","Purse ")+person.bag.gold+L(" 金"," gold")))),
    node("strong",L("志向 · ","Ambition · ")+vocationLabel(l.ambition)),marks,
    node("small",L("当前 · ","Now · ")+vocationLabel(l.goal)+(target?" "+l.progress+"/"+target:"")+" · "+reasons[l.motive]),
    node("small",L("已达成 · ","Honors · ")+(goals.join(" / ")||"—")),
    node("b",l.stall==null?L("流动经营","Itinerant"):harborName(l.stall)+L(" · 商铺"," · Shop")),
    node("small",waits[l.reason]+L(" · 歇业次数 "," · Closures ")+l.closures),
    node("small",L("入账 ","Receipts ")+l.earned+L(" · 支出 "," · Outflow ")+l.spent+L(" · 工资收入 "," · Wages earned ")+l.wages),
    node("small",L("货款收入 ","Net sales ")+l.sales+L(" · 进货 "," · Purchases ")+l.purchases+L(" · 雇工 "," · Payroll ")+l.paid+L(" · 开店与租金 "," · Shop costs ")+l.rent),
    node("small",L("已送达 ","Delivered ")+l.trips+L(" · 亏损 "," · Losses ")+l.losses+L(" · 上趟净额 "," · Last margin ")+l.last),
    node("small",L("遇风暴 ","Storm trips ")+l.storm_trips+L(" · 途中等待 "," · Transit waits ")+l.delayed+L(" 步"," steps")));
  return card;
}
function tradeJournal(v){
  const signed=n=>(n>0?"+":"")+n;
  const lane=r=>harborName(r.from)+" → "+harborName(r.to)+" · "+lifeGoods()[r.good];
  const note=t=>node("small",t);
  const book=div("routeBook",node("h3",L("商路手记","Trade journals")));
  book.append(note(L("比较不参考经验的原计划与出航选择。口信两天后失效，只有亲自运过同一种货，才能核验消息。","Compare the initial quote with the chosen route. Reports expire after two days. Only shipping the same cargo on that route verifies one.")));
  v.living.journals.forEach((j,i)=>{
    const c=j.choice,t=j.tip;
    const row=div("routeRecord",div("routeAuthor",node("b",travelerName(i)),note(L("改变计划 ","Replans ")+j.changed),note(L("发出 / 收到 ","Sent / heard ")+j.sent+" / "+j.heard)));
    const why=div("lifeLines");
    if(c){
      const changed=lane(c.lane)!==lane(c.baseline);
      why.append(node("strong",lane(c.lane)),note(L("预计净额 ","Forecast ")+signed(c.margin)+L(" 金 · "," gold · ")+(c.result==null?L("在途","At sea"):L("实际 ","Settled ")+signed(c.result)+L(" 金"," gold"))));
      if(changed)why.append(note(L("原计划 ","Original plan ")+lane(c.baseline)));
      why.append(note(L("经验分 ","Experience ")+signed(c.personal)+(c.peer==null?"":" · "+travelerName(c.peer)+L(" 的建议 "," report ")+signed(c.shared))));
    }else why.append(note(L("等待第一次派船。","Waiting for the first shipment.")));
    if(t){
      const remaining=t.tick+720-game.tick;
      const state=remaining<=0?L("已过期","Expired"):v.people[i].trust[t.peer]<0?L("缺乏信任","Distrusted"):L("剩余 ","Valid for ")+remaining+L(" 步"," ticks");
      why.append(note(travelerName(t.peer)+" · "+lane(t.lane)+(t.positive?L(" 曾盈利"," paid off"):L(" 未盈利"," broke even or lost money"))+" · "+state));
    }
    const facts=div("lifeLines",note(L("口信核验吻合 ","Reports confirmed ")+j.correct+"/"+j.checked));
    for(const m of j.lessons.slice(0,2))facts.append(note(lane(m.lane)+" ×"+m.count+L(" · 上次 "," · Last ")+signed(m.last)+(m.rough?L(" · 风暴"," · Storm"):"")));
    row.append(why,facts);book.append(row);
  });
  return book;
}
function lifeLedger(v){
  const l=v.living;
  const panel=div("lifeLedger",node("b",L("五港供需","Port markets")),
    node("small",L("各格显示库存与商队基础收购价。下行是最近一天新增工坊的产量和本地消耗。","Stock and base convoy bid. The second line shows last day’s workshop output and local use.")));
  for(const [k,t] of l.towns.entries()){
    const p=v.ports[k];
    const row=div("lifeTown",div("lifeLines",node("b",harborName(k)),
      node("small",L("居民 ","Residents ")+t.residents+L(" · 繁荣 "," · Prosperity ")+t.health+"/100"),
      node("small",L("候诊 ","Waiting ")+p.patients+L(" · 断粮天数 "," · Hungry days ")+t.hungry+
        (p.route?"":L(" · 封航"," · Closed"))+(t.nursery?L(" · 应急药圃"," · Herb nursery"):""))));
    lifeGoods().forEach((name,n)=>row.append(div("lifeStock",node("b",name+" "+p.stock[n]),
      node("small",t.bids[n]+L(" 金"," gold")),node("small","+"+t.output[n]+" / −"+t.consumed[n]))));
    panel.append(row);
  }
  return panel;
}
function lifeContracts(v){
  const l=v.living;
  const box=div("lifeLines",node("b",L("合约与牵挂","Agreements and ties")));
  if(l.inherited){
    const [a,b,k,shared]=l.inherited;
    box.append(node("small",L("上季留下 · ","Last season · ")+travelerName(a)+" / "+travelerName(b)+" · "+harborName(k)+
      (shared?L(" · 信任 +4，港口信任 +4，药草 +2"," · Trust +4, port trust +4, herbs +2"):L(" · 信任 −4，继承商铺"," · Trust −4, inherited shop"))));
  }
  for(const p of l.pacts){
    const card=div("lifePact",node("b",code(p.event)+" · "+travelerName(p.owner)+(p.shared?L(" 与 "," & "):L(" 竞争对手 "," vs "))+
      travelerName(p.partner)+" · "+harborName(p.port)),
      node("small",L("当前双方信任 ","Current mutual trust ")+v.people[p.owner].trust[p.partner]+" / "+v.people[p.partner].trust[p.owner]+
        L(" · 履约 "," · Deliveries ")+p.deliveries+(p.shared?L(" · 搭档分红 "," · Partner dividends "):L(" · 公账回款 "," · Shared returns "))+p.returned));
    if(p.shared)card.append(node("small",p.household!=null?
      L("结为家人于 #","Household since #")+p.household+L(" · 接济 "," · Support ")+p.aid:
      L("两日后送达三次，双方信任至少 5 且愿意互助时，有机会结为家人。","After two days and three deliveries, mutual trust of 5 and willingness to help can lead to a household.")));
    else card.append(node("small",L("竞争者向同一港口发货 ","Rival shipments to this port ")+p.contests));
    box.append(card);
  }
  return box;
}

function lifeFunding(v){
  const box=div("lifeFunding");
  if(v.living?.villages?.mode===0){box.append(node("small",L("正在观察，可在议会切换权限。","Observing. Change permissions in Council.")));return box;}
  const generation=game.generation, tick=game.tick;
  const send=async (b,order,text)=>{
    if(b.disabled)return;
    b.disabled=true;
    if(!confirm(text)){b.disabled=false;return;}
    if(!await command({action:"Enterprise",instance:v.id,generation,order}))await poll();
    if(game.voyage?.id===v.id)draw();
  };
  if(game.grotto.active){
    box.append(node("small",L("远征结束后可调整生计。","Finish your expedition to make changes.")));
  }else if(!v.living||v.event<=24&&!v.living.pacts.some(p=>Math.ceil(p.event/8)===Math.ceil(v.event/8))){
    if(game.speed){
      box.append(btn(L("暂停查看经营选择","Pause for business decisions"),async()=>{
        await command({action:"Speed",value:0});draw();
      },"lifePause"));
    }else if(!v.living){
      const b=btn(L("开启自主生计","Enable livelihoods"),()=>send(b,{kind:"enable"},
        L("今后旅人可用自己的钱开店和雇人。五港将增加人口、生产与消耗。此存档无法再关闭。","Travelers may spend personal gold on shops and hiring. Ports will gain residents, production and consumption. Permanent for this save.")),"lifeEnable");
      box.append(b);
    }else{
      const names=[0,1,2].map(travelerName);
      let owner=1,partner=0,k=4;
      const preview=div("lifeLines");
      const update=()=>{
        const blocked=owner===partner?L("请选两名不同的旅人","Choose two different travelers"):
          !game.merchantAllowed[owner]?L("经营者拒绝经商","The owner refuses trade"):
          v.ledger.gold<6?L("公账不足 6 金","Requires 6 shared gold"):"";
        const refuses=v.people[partner].trust[owner]<-5||!game.merchantAllowed[partner];
        const summary=travelerName(owner)+" · "+harborName(k)+" · "+travelerName(partner);
        preview.replaceChildren(node("small",blocked||summary+L(" · 当前双方信任 "," · Mutual trust ")+v.people[owner].trust[partner]+" / "+v.people[partner].trust[owner]));
        const options=div("lifeOptions");
        for(const shared of [true,false]){
          const label=shared?L("支持互助","Fund partnership"):L("支持独家经营","Fund exclusivity");
          const description=shared?
            L("双方信任 +5。优先邀请搭档，送达时最多分给搭档 1 金，供药可救治一人。","Mutual trust +5. Prefer the partner for hires, pay them up to 1 gold per delivery and help one patient with herbs."):
            L("双方信任 −6。指定港口多运 1 件，最多返公账 2 金。对手可能来抢生意。","Mutual trust −6. One extra cargo slot to this port and up to 2 gold back to shared funds per delivery. Your rival may compete.");
          const b=btn(label,()=>send(b,{kind:"back",owner,partner,port:k,shared,event:v.event,tick},
            label+" · "+summary+"\n"+description+"\n"+L("从公账转出 6 金给经营者？本章只能选一次。","Transfer 6 shared gold to the owner? One choice per chapter.")),shared?"lifeShare":"lifeExclusive");
          b.disabled=!!blocked||(shared&&refuses);
          options.append(div("lifeLines",b,node("small",shared&&refuses?L("搭档拒绝合作。","The partner declines."):description)));
        }
        preview.append(options);
      };
      const inputs=div("lifeOptions",
        field(L("经营者","Owner"),names,owner,i=>{owner=i;update();}),
        field(L("另一位旅人","Counterpart"),names,partner,i=>{partner=i;update();}),
        field(L("目标港","Destination"),[0,1,2,3,4].map(harborName),k,i=>{k=i;update();}));
      inputs.className="lifePickers";
      box.append(node("b",L("本章资助 · 公账 ","Chapter funding · Shared gold ")+v.ledger.gold),
        node("small",L("可不资助。花 6 金支持一人，每章一次。经营者优先考虑目标港，缺货、封航或资金不足会改变计划。新约取代同一经营者今后的发货偏好，旧约仍留档。",
          "Optional. Spend 6 shared gold once per chapter. Supply, closures or scarce funds may change the route. A new agreement replaces the owner’s routing preference.")),
        inputs,preview);
      update();
    }
  }else box.append(node("small",v.event>24?L("旅程已结束，店铺和商队仍在运转。","The story has ended. Shops and convoys continue."):L("本章已资助，下章可再次选择。","Funded this chapter. Choose again next chapter.")));
  return box;
}
function lifeBook(v){
  const l=v.living;
  const panel=div("lifeBook",node("h3",L("五港生计","Livelihoods")+" · "+L("第 ","Day ")+(1+Math.floor(game.tick/360))+L(" 天","")));
  page.append(panel);
  if(!l){
    panel.append(node("small",L("当前沿用原有经济。开启后旅人会选择长期志向，经营自己的商铺并投资跨岛商队。","Classic economy. Enable long-term ambitions, personal shops and trade convoys.")),lifeFunding(v));
    return;
  }
  panel.append(node("small",L("完成三次与志向相同的目标，旅人获得额外经验，家乡信任 +3。开店需存款 12 金，付 6 金，每天租金 1 金，低于 3 金会歇业。",
    "Meet a matching goal three times for bonus XP and +3 hometown trust. Shops need 12 gold in savings, cost 6 to open and 1 daily, and close below 3.")),
    div("lifeCards",...[0,1,2].map(i=>lifeCard(v,i))),lifeFunding(v));
  if(l.journals)panel.append(tradeJournal(v));
  if(l.pacts.length||l.inherited)panel.append(lifeContracts(v));
  const fleet=div("lifeLines",node("b",L("在途商队","Convoys in transit")+" · "+l.convoys.length));
  for(const c of l.convoys){
    fleet.append(div("lifeShip",node("b",travelerName(c.owner)+" · "+harborName(c.from)+" → "+harborName(c.to)),
      node("small",lifeGoods()[c.good]+" ×"+c.qty+L(" · 成本 "," · Cost ")+(c.paid+c.fee)+
        (c.helper==null?"":L(" · 雇用 "," · Hired ")+travelerName(c.helper))+L(" · 余下路程 "," · Tiles left ")+c.path.length+
        L(" · 风暴海格 "," · Storm tiles ")+c.storms)));
  }
  panel.append(fleet,lifeLedger(v));
  const events=[L("达成目标","Goal met"),L("开店","Opened shop"),L("歇业","Closed shop"),L("受雇","Hired"),
    L("发货","Dispatched"),L("送达净额","Delivery margin"),L("互助资助","Partnership"),L("独家资助","Exclusive backing"),
    L("实现志向","Ambition met"),L("结为家人","Formed household"),L("接济家人","Family support"),L("竞争发货","Rival shipment")];
  const log=div("lifeLines",node("b",L("生计手记 · 最近 36 条","Livelihood log · latest 36")));
  for(const e of [...l.journal].reverse()){
    const who=travelerName(e.actor)+(e.other==null?"":" / "+travelerName(e.other));
    const value=e.kind===0||e.kind===8?vocationLabel(careerKeys[e.value]):e.kind===9||e.kind===2?"":e.value+(e.kind===11?L(" 件"," units"):L(" 金"," gold"));
    log.append(node("small","#"+e.tick+" · "+who+" · "+events[e.kind]+" "+value+" · "+harborName(e.port)));
  }
  panel.append(log);
}

let villageFocus={id:null,k:0,person:null};
function censusId(i){
  return game?.voyage?.living?.villages?.society?.memorial?.ids?.[i]??i;
}
function villagerName(i){return registryName(censusId(i));}
function registryName(i){
  const first=["林","苏","白","唐","余","周","顾","沈","江","陆","秦","云"];
  const last=["禾","舟","清","岚","宁","桥","秋","川","柳","灯"];
  if(i>=120)return registryName(i%120)+L('·第',' · ')+(1+Math.floor(i/120))+L('支','');
  const n=Math.floor(i/10),m=i%10;
  return L(first[n]+last[m],["He","Zhou","Qing","Lan","Ning","Qiao","Qiu","Chuan","Liu","Deng"][m]+" "+
    ["Lin","Su","Bai","Tang","Yu","Zhou","Gu","Shen","Jiang","Lu","Qin","Yun"][n]);
}
function villageSprites(c,d,x,y,k,night){
  const ink="#302f36",warm=night?"#ffef98":"#426579";
  const put=(dx,dy,rows,roof)=>sprite(c,rows,{b:ink,r:roof,w:"#ffe1a4",l:warm,s:"#8c553a",g:"#75b961",a:"#ace281",f:"#f8c66a"},
    Math.round(x+dx*k),Math.round(y+dy*k),k);
  for(let i=0;i<d.built[0];i++)put(-15+i*6,-13-i%2*4,["...b...","..brb..",".brrrb.","brrrrrb","bwwwwwb","blwswlb","bbbbbbb"],["#dc7044","#ca9352","#51a3a1"][i]);
  if(d.built[1])put(-16,-5,[".f.f.f.","fafafaf","ggggggg","sssssss"],ink);
  if(d.built[2])put(10,-4,[".r..r.r","agaagag","ggggggg","bsssssb"],"#eea5bb");
  if(d.built[3])put(8,-13,["...brrr.","...b....","..brb...",".brrrb..","brrrrrb.","bwwwwwb.","blwlwlb.","bwwswwb.","bbbbbbb."],"#4ab1a0");
  if(d.site)siteStage(c,x+11*k,y-3*k,k,d.site,game.speed&&!reduced?game.tick*130:0);
}
function villagePortrait(id,job){
  const pic=node("canvas",""); pic.width=36;pic.height=36;pic.className="settlerFace";
  const hats=[["...gggg..","..gggggg.",".yyyyyyyy"],["..aaaa...","..aaaaa..","..aaaaaa."],["...g.gg..","..gggggg.","..awwwaa."],["...bbb...","..bbybb..",".bbbybbb."]];
  sprite(pic.getContext("2d"),[...hats[job],"..assssa.","..sbsbss.","..sssssa.","...wssw..","..rrwwrr.",".rrryyrrr","..rrwwrr."],
    {b:"#25313c",a:["#714638","#302932","#825030","#b2b7a7"][id%4],w:"#f7e2b6",y:"#f5bc52",g:"#71b577",
      s:["#ffc78f","#edaf80","#b87b5e"][Math.floor(id/4)%3],r:["#e4923d","#cd6a4e","#449c92","#6f93b9"][job]},4,3,3);
  return pic;
}
function villageBook(v){
  const l=v.living,c=l.villages,info=game.villageInfo;
  if(villageFocus.id!==v.id)villageFocus={id:v.id,k:0,person:null};
  const tick=game.tick,generation=game.generation,locked=game.grotto.active||game.speed!==0;
  function act(label,cls,order,message,disabled=false){
    const b=btn(label,async()=>{
      if(b.disabled||!confirm(message))return;
      b.disabled=true;
      if(!await command({action:"Enterprise",instance:v.id,generation,order:{tick,...order}}))await poll();
      if(game.voyage?.id===v.id)draw();
    },cls);
    b.disabled=disabled||locked||c?.mode===0||(c?.mode===1&&order.kind!=="invite");
    return b;
  }
  const box=div("villageBook");page.append(box);
  if(game.grotto.active)box.append(node("small",L("结束远征后可安排村务。","Finish the expedition to manage villages.")));
  else if(game.speed)box.append(btn(L("暂停后安排建设与搬迁","Pause to build or invite"),async()=>{
    await command({action:"Speed",value:0});draw();
  },"villagePause"));
  if(!c){
    box.append(node("h3",L("五港户籍","Port census")),
      node("small",L("保留各港现有人口。启用后村民将工作、建造、交友和迁居，工程会使用港口库存。","Keep existing populations. Residents will work, build with port stocks, make friends and move.")),
      act(L("启用村庄生活","Enable village life"),"villageEnable",{kind:"organize"},
        L("将现有人口登记为居民？此旅程无法再关闭。","Register all current residents? Permanent for this voyage.")));
    return;
  }
  const jobs=[L("渔农","Fisher"),L("木匠","Carpenter"),L("药师","Herbalist"),L("矿工","Miner")];
  const plans=[L("民居","Homes"),L("梯田","Terraces"),L("药圃","Herb garden"),L("会馆","Guildhall")];
  const effects=[L("增加 4 个床位","Adds 4 beds"),L("有渔农时每天多产 2 粮","Fishers produce 2 extra food daily"),
    L("有药师时每天多产 2 药","Herbalists grow 2 extra herbs daily"),L("每天可向异港好友寄 1 份短缺物资","Send one needed supply to a friend overseas each day")];
  const k=villageFocus.k,d=c.districts[k],town=l.towns[k],p=v.ports[k];
  const residents=c.residents,here=residents.map((r,i)=>!r.dead&&r.home===k?i:-1).filter(i=>i>=0);
  if(villageFocus.number!=null)villageFocus.person=c.society?.memorial?.ids.indexOf(villageFocus.number)??villageFocus.number;
  if(!here.includes(villageFocus.person))villageFocus.person=here[0];
  const person=villageFocus.person,r=residents[person];
  villageFocus.number=censusId(person);
  function focus(h,i=null){villageFocus={id:v.id,k:h,person:i};draw();}
  const totalFriends=residents.filter(q=>q.rapport>=3).length/2;
  box.append(div("villageTop",node("h3",L("群岛村庄","Island villages")),
    node("b",residents.filter(r=>!r.dead).length+L(" 名居民 · "," residents · ")+totalFriends+L(" 对邻里伙伴"," neighbor pairs"))),
    div("villagePorts",...l.towns.map((a,h)=>btn(harborName(h)+"  "+a.residents+"/"+info.beds[h],()=>focus(h),k===h?"on":"chooseVillage"))));
  if(info.wilds?.state.charters[k]){
    const s=info.wilds.state,w=wildWords(),n=s.levels[k],j=s.charters[k]-1;
    box.append(btn("✦ "+w.villages[n]+" · "+w.powers[j]+L("　每两日 "," · Every two days ")+w.goods[j]+" +"+(n===3?2:1)+(n>=2?L(" · 健康 +1"," · Health +1"):"")+" ↗",()=>showDeck(20),"wildLink"));
  }
  const header=div("villageHero");
  const panorama=node("canvas","");panorama.width=320;panorama.height=120;panorama.className="villageScene";
  panorama.title=harborName(k)+" · "+[L("潮汐磨坊","Tide mill"),L("温室穹顶","Glasshouse"),L("双炉","Twin furnaces"),L("船台","Shipyard"),L("钟塔","Clock tower")][k];
  const paintVista=(time)=>{
    const hour=(Math.floor(game.tick/15)+7)%24;
    harborVista(panorama.getContext("2d"),k,d,town,c.society?.era,hour,game.climate?.index,game.storm,time);
  };
  paintVista(0);
  if(!reduced&&game.speed){
    let previous=0;
    const animate=time=>{
      if(!panorama.isConnected||!game.speed||reduced)return;
      if(time-previous>=100){paintVista(time);previous=time}
      requestAnimationFrame(animate);
    };
    requestAnimationFrame(animate);
  }
  header.append(panorama,div("lifeLines",node("strong",harborName(k)+" · "+L("繁荣 ","Prosperity ")+town.health+"/100"),
    node("small",jobs.map((job,n)=>job+" "+here.filter(i=>residents[i].age<64&&residents[i].job===n&&residents[i].child==null).length).join(" · ")),
    node("small",L("定居 ","Settled ")+d.newcomers+L(" · 迁入 "," · In ")+d.arrivals+L(" · 迁出 "," · Out ")+d.exits+
      L(" · 寄出 "," · Sent ")+d.sent+L(" · 收到 "," · Received ")+d.received),
    node("small",lifeGoods().map((name,n)=>name+" "+p.stock[n]).join(" · "))));
  box.append(header);
  if(d.site){
    const s=d.site;
    const progress=node("progress",""); progress.max=s.ready-s.start;progress.value=tick-s.start;
    box.append(div("villageProject",node("b",plans[s.plan]+(s.guided?L(" · 玩家安排"," · Commissioned"):L(" · 村民自建"," · Local initiative"))),
      progress,node("small",effects[s.plan]+" · "+(s.ready-tick)+L(" 步后完工"," ticks left"))));
  }else box.append(node("small",L("清晨村民会自动开工，也可暂停指定工程。材料从本港扣除，完工后生效。","Locals build at dawn. Pause to start a project using this port’s stock. Benefits begin on completion.")));
  box.append(div("villagePlans",...plans.map((name,n)=>{
    const [wood,ore,days]=info.cost[n],full=d.built[n]>=info.limit[n],short=p.stock[1]<wood||p.stock[3]<ore;
    const cost=wood+L(" 木 · "," wood · ")+ore+L(" 铜 · "," ore · ")+days+L(" 整天"," full days");
    const b=act(full?L("已建成","Built"):d.site?L("施工中","Busy"):short?L("缺少材料","Need supplies"):L("开工","Build"),"startVillage",
      {kind:"construct",port:k,plan:n},harborName(k)+" · "+name+"\n"+cost+"\n"+L("立即扣除本港材料，开工后无法撤销。","Use local materials now? Construction cannot be undone."),full||!!d.site||short);
    return div("villagePlan",node("b",name+" "+d.built[n]+"/"+info.limit[n]),node("small",effects[n]),node("small",cost),b);
  })));
  const detail=div("settlerInfo",div("lifeHead",villagePortrait(censusId(person),r.job),
    div("lifeLines",node("b",villagerName(person)+" · "+(r.child!=null?L("孩子","Child"):r.age>=64?L("退休","Retired"):jobs[r.job])),node("small",(r.child!=null?L("成长 ","Growing ")+r.child+"/18":r.experience>=10?L("熟练","Skilled"):L("学徒","Apprentice"))+
      L(" · 经验 "," · XP ")+r.experience+L(" · 家乡 "," · Hometown ")+harborName(r.origin)+L(" · 搬迁 "," · Moves ")+r.moves))));
  if(c.society)detail.append(btn(L("查看家庭与人际关系","View family and relationships"),()=>openCouncil(v,2,person),"seeFamily"));
  if(r.friend!=null){
    const f=residents[r.friend];
    detail.append(btn((r.rapport>=3?L("好友 ","Friend "):L("相识 ","Met "))+villagerName(r.friend)+" · "+harborName(f.home)+" · "+r.rapport+"/10 ↗",()=>focus(f.home,r.friend),"visitFriend"));
  }else detail.append(node("small",L("还没有熟识的邻居","Getting to know the neighbors")));
  const contacts=r.clients.map((n,i)=>n?travelerName(i)+" "+n+"/10"+(n>=3?" ★":""):"").filter(Boolean);
  detail.append(node("small",L("商队往来 ","Trade contacts ")+(contacts.join(" · ")||"—")));
  if(!locked&&r.age<64&&r.child==null){
    const reasons=["",L("已在本港","Already here"),L("住满三日再考虑","Needs three days here"),L("封航","Route closed"),L("床位已满","No beds"),
      L("粮食或繁荣不足","Low food or prosperity"),L("家乡缺人","Needed at home"),L("舍不得好友","Staying with a friend"),L("更愿留在家乡","Prefers home"),L("与家人或伴侣同住","Lives with family or partner")];
    const choices=info.offers[person];
    detail.append(node("small",L("邀请搬家 · 公账 ","Invite to move · Shared gold ")+v.ledger.gold+L(" · 成行付 2 金"," · Fare 2")),
      div("moveChoices",...choices.map((reason,h)=>h===k?null:act(harborName(h)+" · "+(reasons[reason]||(v.ledger.gold<2?L("资金不足","Low funds"):L("愿意前往","Willing"))),"moveResident",
        {kind:"invite",port:h,resident:person},villagerName(person)+" → "+harborName(h)+"\n"+L("从公账付给出发港 2 金，立即搬迁？","Pay the departure port 2 shared gold and move now?"),!!reason||v.ledger.gold<2)).filter(Boolean)));
  }
  box.append(node("h4",L("居民名册","Resident directory")),div("villageSocial",div("settlerList",...here.map(i=>{
    const b=btn(villagerName(i)+" · "+(residents[i].child!=null?L("孩子","Child"):residents[i].age>=64?L("退休","Retired"):jobs[residents[i].job]),()=>focus(k,i),i===person?"on":"chooseResident");
    return b;
  })),detail));
  const events=[L("村民开工","Locals started"),L("指定开工","Commissioned"),L("完工","Finished"),L("结为好友","Became friends"),
    L("迁往更兴旺的港口","Moved for prosperity"),L("新居民定居","New arrival"),L("寄粮","Sent food"),L("寄药","Sent herbs"),
    L("结识商队","Trade contact"),L("好友团聚","Reunited"),L("迁居求职","Moved for work"),L("受邀搬迁","Invited to move"),
    L("师友指点出师","Learned a trade"),L("迁居补缺","Moved to meet demand"),L("寄木材","Sent wood"),L("寄铜矿","Sent ore")];
  const logs=div("villageLog",node("b",L("群岛纪事 · 最近 48 条","Island news · Latest 48")));
  for(const e of [...c.stories].reverse()){
    const a=e.kind,n=e.detail;
    const other=a<3?plans[n]:a===3||a===12?villagerName(n):a===5?jobs[n]:a===8?travelerName(n):harborName(n);
    const place=harborName(e.port),pair=[4,9,10,11,13].includes(a)?other+" → "+place:[6,7,14,15].includes(a)?place+" → "+other:place+" · "+other;
    const b=btn("#"+e.tick+" · "+events[a]+" · "+(e.person==null?"":villagerName(e.person)+" · ")+pair,()=>e.person==null?focus(e.port):focus(residents[e.person].home,e.person),"villageEvent");
    logs.append(b);
  }
  box.append(logs);
}

let islandView={id:"",section:0,index:0};
function openCouncil(v,section,index=0){
  islandView={id:v.id,section,index};
  return showDeck(10);
}
function islanderName(i){
  return L(["海棠","青屿","柏舟","飞燕","初阳","云帆","明月","砚秋","南星"][i],
    ["Haitang","Qingyu","Baizhou","Feiyan","Chuyang","Yunfan","Mingyue","Yanqiu","Nanxing"][i]);
}
function drawIslanders(now,w,h,occupied=[]){
  const s=game.voyage.living.villages.society;
  drawRuinFight(now,w,h);
  const paint=["#8bebb5","#fdc572","#b5b1ff"];
  for(const f of s.fleet){
    const [p,q]=[f.from,(f.from+1)%5].map(k=>game.sites.find(a=>a.kind==="village"&&a.island===k+1).pos);
    const ratio=Math.min(1,(game.tick-f.start)/Math.max(1,f.eta-f.start));
    const [sx,sy]=point(p),[tx,ty]=point(q),x=sx+(tx-sx)*ratio,y=sy+(ty-sy)*ratio;
    sprite(ctx,["..ba...","..baa..","..baaa.","..ba...","bbbbbba",".brrrb."],{a:paint[f.firm],b:"#203238",r:"#b97447"},Math.round(x-6),Math.round(y-8),scale>=18?2:1);
  }
  s.heroes.forEach((hero,i)=>{
    const a=hero.agent,[px,y]=point(a.pos);
    const team=s.era.quest.party,slot=team?.members.indexOf(i)??-1;
    const x=px+(slot>=0&&!a.path.length?(slot-1)*(scale>=20?25:15):0);
    if(x<0||y<0||x>w||y>h)return;
    const k=scale>=20?2:1;
    const ink="#142f33",cloth=paint[hero.party];
    const step=game.speed&&!reduced&&a.path.length?Math.floor(now/200+i)%2:0;
    const sea=map.tiles[a.pos]<2;
    const rows=["..bbb..",".bhhhb.","bhhhhhh",".bwawb.",".bwwsb.","..bgb..",".bgggb.",".bgggb.",
      sea?"rrrrrrr":step?".bb..b.":"..b.bb.",sea?".bbbbb.":"......."];
    sprite(ctx,rows,{b:ink,h:["#e1a05a","#6d544f","#e4dfb7"][i%3],w:"#ffd2ad",g:cloth,s:"#96624c",a:ink,r:"#e0ae62"},
      Math.round(x)-3*k,Math.round(y)-8*k,k);
    if(k===2&&!sea){
      const kit=s.era.quest.academy?.kits[i];
      const tool=hero.brain.gear>=4?"#ffca50":hero.brain.gear?"#c9e3f3":"#a87646";
      const stance=slot>=0||[0,3].includes(hero.purpose);
      const hat=[["..aaa..",".aaaaa.","aaaaaaa"],["...b...","..bbb..",".abbba."],["..bbb..",".abbba.","..bbb.."]][Math.floor(i/3)];
      sprite(ctx,hat,{a:cloth,b:"#573547"},Math.round(x)-3*k,Math.round(y)-10*k,k);
      if(kit?.role){
        const gear=[[],["...s","..ss",".ss.","gs..",".g..","w..."],[".ggg.","gsssg","gswsg","gsssg",".gsg.","..g.."],[".sss.","ssrss","srrrs","ssrss",".sss.","..w.."],[".ggg.","sswss","..w..","..w..","..w..","..w.."]][kit.role];
        sprite(ctx,gear,{s:kit.role===3?"#ffefd5":["#a6b3bb","#96eee6","#bca7ff","#ffe078"][kit.grade],w:"#784125",g:"#ffd466",r:"#ce413c"},Math.round(x)+4,Math.round(y)-9-step*2,k);
      }else sprite(ctx,stance?["..t","..t",".t.","bbb",".b."]:[".tt","tt.",".b.",".b.",".b."],{b:"#754026",t:tool},Math.round(x)+5,Math.round(y)-9-step*2,k);
    }
    if(k===2&&sea){
      const wave=game.speed&&!reduced?Math.floor(now/230+i)%2:0;
      sprite(ctx,["w.......w","bwwwwwwwb",".brrrreb.","..bbbbb.."],{w:"#fff1ad",r:"#b3623e",b:ink,e:cloth},Math.round(x)-8,Math.round(y)-2+wave,k);
    }else if(k===2){
      const rank=hero.brain.gear;
      const t=game.speed&&!reduced?Math.floor(now/155+i)%4:1;
      if(rank>0){
        const edge=rank>=4?"#ffd759":"#ccdce6";
        sprite(ctx,["m.g.m","vmmmv",".v.v."],{m:edge,g:cloth,v:"#54698d"},Math.round(x)-4,Math.round(y)-7,k);
        if(rank>=4)rect(ctx,x-3,y-20,8,2,edge);
      }
      if(slot>=0&&team.round%3===slot&&!a.path.length){
        for(let j=0;j<4;j++)rect(ctx,x+(slot-1)*(j+4),y-16-t*3-j*2,2,2,j%2?"#ffdb79":"#fff6cc");
      }
    }
    if(scale>=22 && slot<0){
      const name=islanderName(i);
      ctx.font="bold 12px Microsoft YaHei UI, sans-serif";
      const width=ctx.measureText(name).width+14;
      if(!occupied.some(([u,v,pw])=>Math.abs(x-u)<(pw+width)/2+3&&Math.abs(y-27-v)<23)){
        label(x,y-27,name,cloth);
        occupied.push([x,y-27,width]);
      }
    }
  });
}
// Silhouettes for the four trades. Signs distinguish individual shops.
function shopPicture(n,stage){
  const tile=node("canvas","");tile.width=48;tile.height=36;tile.className="shopArt";
  const c=tile.getContext("2d"),group=Math.floor(n/6),shape=n%6;
  const ink="#142d31",light="#ffe0a0",timber="#ae6c46",dark="#724534";
  const [roof,shine]=[["#ce6446","#f09f53"],["#497d64","#85be79"],["#65538e","#a68fd3"],["#4f769b","#84beca"]][group];
  const b=(x,y,w,h,color)=>{c.fillStyle=color;c.fillRect(x,y,w,h)};
  b(4,30,41,4,ink);b(7,29,35,3,"#597e61");b(3,32,7,1,"#98b673");
  b(9,27,31,4,"#597372");b(10,27,29,2,"#adbfaa");
  if(stage===0){
    for(const x of [11,22,36])b(x,10,2,18,timber);
    for(let i=0;i<11;i++)b(11+i,24-i,2,2,light);
    for(const y of [11,20])b(8,y,33,2,dark);
    b(35,4,2,8,light);b(37,4,6,4,roof);b(12,26,16,3,timber);
  }else{
    const top=[15,12,14,11,13,14][shape];
    b(10,top,29,14,ink);b(12,top,25,27-top,"#efbd7b");
    b(14,top+1,3,26-top,timber);b(31,top,3,28-top,timber);
    b(20,20,8,9,dark);b(21,21,6,8,ink);b(24,22,1,6,timber);
    if(shape===0||shape===3||group===3){
      b(32,3,5,12,dark);b(31,3,7,2,light);b(33,6,1,6,timber);
      if(stage===5){b(33,0,3,2,"#accac0");b(36,1,3,1,"#cbe5d4")}
    }
    for(let i=0;i<9;i++){
      const w=Math.min(18,2+i*(shape%2?3:2));
      b(24-w,top-9+i,w*2,2,ink);b(25-w,top-9+i,2*w-2,1,i%3?roof:shine);
    }
    b(5,top,38,2,ink);b(6,top,36,1,shine);b(22,top-10,5,2,light);
    for(const x of [13,31]){
      b(x,19,5,6,dark);b(x+1,20,3,4,stage===6?ink:stage===5?"#fff6bc":"#67a5a0");
    }
    if(group===0){b(5,24,6,5,timber);b(4,24,8,1,light);b(3,33,39,1,"#56ada9")}
    if(group===1){for(let i=0;i<3;i++){b(4+i,28-i*2,9-i,2,timber);b(4+i,28-i*2,2,2,light)}}
    if(group===2){for(const x of [4,7,10,30]){b(x,25,2,4,"#58895b");b(x,24,2,2,x%2?light:"#e699ac")}}
    if(group===3){b(4,20,10,9,"#617678");b(6,22,6,7,ink);if(stage!==6){b(7,25,4,3,"#f67741");b(8,24,2,3,"#ffd471")}}
  }
  b(37,21,2,10,dark);b(32,15,13,13,ink);b(33,16,11,11,timber);b(34,17,9,9,dark);
  const signs=[
    "0010000/0111010/1111110/0111010/0010000","0100010/0101010/0011100/0001000/0011100","0001000/0001100/0001110/1111111/0111110",
    "0010100/0000000/1111111/0111110/0011100","0011100/1111111/0101010/0011100/0011100","1010101/0111110/0011100/0111110/1001001",
    "1000000/1111111/0101010/0000000/0111110","1010100/1010100/1111111/0011100/1111111","1001001/1101011/0111110/0001000/0011100",
    "0001000/0011100/0110110/1101011/0111110","0100010/1111111/0100010/1111111/0100010","0111110/0010100/0111110/1010101/0100010",
    "1100011/0110110/0001000/0001000/0111110","1111111/1100011/1011101/1000001/1111111","0001000/0001000/1111111/0001000/0001000",
    "0101010/1010100/0000000/1111111/0111110","1000001/0100010/1111111/0111110/0011100","0011100/0001000/0011100/0111110/0111110",
    "0001000/0101100/0111010/1111111/0111110","0000110/0011110/0000110/1111111/0111110","0001000/0011100/0101010/0011100/0001000",
    "1111111/1100011/1101011/1100011/1111111","0011110/0011111/0010111/0010000/0010000","0001000/0001000/0010100/0111110/1111111"
  ];
  signs[n].split("/").forEach((r,y)=>[...r].forEach((s,x)=>{if(s==="1")b(35+x,19+y,1,1,light)}));
  return tile;
}
const tradeNames=[
  ["烟熏棚","熏鱼师","Smokehouse","Fish smoker","粮食低于安全线时，熏制 5 粮","Below the food target, smoke 5 food"],
  ["海藻田","藻农","Kelp beds","Kelp grower","存粮低于安全线加 12 时收获 2 粮","Harvest 2 food below target + 12"],
  ["渡粮站","运粮人","Grain ferry","Ferryman","给口粮缺口最大的通航港送 1 粮","Ship 1 food to the open port most short of food"],
  ["粥铺","粥铺厨师","Soup kitchen","Soup cook","繁荣低于 65 时恢复 12 点","Restore 12 prosperity below 65"],
  ["旅人食堂","行军厨师","Mess hall","Camp cook","本港旅人体力低于 80 时补充 20，远征中除外","Restore 20 energy to a home traveler below 80, off raid"],
  ["海宴长桌","宴席师","Feast hall","Feast host","偶数日化解港口怨气，负信任时增加 5","Every second day add 5 trust if negative"],
  ["水力锯场","锯木工","Water mill","Sawyer","木材不足 16 时锯出 4 木材","Saw 4 wood below 16"],
  ["放排码头","放排工","Log chute","Log driver","向最缺木材的通航港漂送 1 木材","Float 1 wood to the open port most short of timber"],
  ["船坞","船匠","Drydock","Shipwright","修复关闭的航路，战时封锁除外","Reopen a closed route outside blockades"],
  ["民居修缮所","屋匠","Repair yard","Roofer","繁荣低于 85 时修缮房屋，恢复 5 点","Repair homes for 5 prosperity below 85"],
  ["临时病舍","担架工","Field ward","Stretcher bearer","至少 3 人候诊时救治 1 人","Treat 1 patient when 3 or more await care"],
  ["木偶剧场","木偶师","Puppet stage","Puppeteer","每三天演出一次，信任低于 30 时增加 3","Every third day add 3 trust below 30"],
  ["育苗圃","育苗师","Seed nursery","Propagator","药草不足目标时培育 3 药草","Grow 3 herbs below target"],
  ["药驿","送药人","Remedy post","Medicine courier","给最缺药的通航港送 1 药草","Send 1 herb to the open port most short of herbs"],
  ["疗养院","理疗师","Infirmary","Therapist","本港旅人生命低于 80 时治疗 20，远征中除外","Heal a home traveler below 80 HP for 20, off raid"],
  ["浴场","浴场侍者","Bathhouse","Bath attendant","繁荣低于 95 时开放药浴，恢复 3 点","Herbal baths add 3 prosperity below 95"],
  ["义诊堂","诊疗师","Dispensary","Physician","有候诊者时救治最多 2 人","Treat up to 2 waiting patients"],
  ["香草坊","调香师","Scent workshop","Perfumer","每五天举行熏香礼，信任低于 60 时增加 1","Every fifth day add 1 trust below 60"],
  ["熔炉","冶炼工","Smelter","Smelter","铜矿不足 12 时提炼 3 铜矿","Refine 3 ore below 12"],
  ["驳运港","驳船工","Ore wharf","Barge pilot","给最缺矿的通航港运送 1 铜矿","Ship 1 ore to the open port most short of ore"],
  ["测绘台","勘测员","Survey post","Surveyor","远征队空闲时增加 1 份首领情报，最多补到 2","While no raid is active, add 1 boss intel up to 2"],
  ["模具间","制模师","Die shop","Die maker","本港特产待售不足 2 批时增产 1 批","Produce 1 specialty batch when fewer than 2 await export"],
  ["斧具铺","制斧师","Axe forge","Axe smith","木材不足 8 时提供利斧，回收 2 木材","Recover 2 wood below 8 with new axes"],
  ["铜蒸房","蒸馏师","Copper still","Distiller","药草不足 6 时蒸馏回收 2 药草","Recover 2 herbs below 6 through distillation"]
];
const benchBook=[
  ["双层熏架","Double smoke rack","多熏 2 粮","Smoke 2 extra food"],
  ["浮绳网","Float net","多收 1 粮","Harvest 1 extra food"],
  ["隔潮粮舱","Sealed grain hold","可加运 1 粮","Carry 1 more food"],
  ["蓄热砂锅","Firepot","多恢复 5 繁荣。有候诊者或人口达 48 时，开工线提高至 84","Add 5 more prosperity. Work below 84 with a patient or 48 residents"],
  ["行军蒸笼","Trail steamer","多补 10 体力，上限 100","Restore up to 10 more energy, capped at 100"],
  ["分席盘","Serving tray","多增 2 信任","Add 2 more trust"],
  ["联动锯","Gang saw","多锯 2 木材","Saw 2 more wood"],
  ["束排钩","Raft hook","可加运 1 木材","Carry 1 more wood"],
  ["可拆船模","Hull jig","修航时重复使用 1 木材","Reuse the timber when reopening a route"],
  ["升梁绞盘","Beam winch","多恢复 3 繁荣","Add 3 more prosperity"],
  ["双床担架","Tandem litter","多救治 1 人","Treat 1 more patient"],
  ["皮影灯","Shadow lantern","多增 2 信任","Add 2 more trust"],
  ["分苗板","Dibbling board","多育 2 药草","Grow 2 more herbs"],
  ["冷藏药篮","Cool hamper","可加运 1 药草","Carry 1 more herb"],
  ["牵引床","Traction bed","多恢复 10 生命，上限 100","Restore up to 10 more HP, capped at 100"],
  ["循环水轮","Bath wheel","多恢复 2 繁荣，最高 100","Add up to 2 more prosperity, capped at 100"],
  ["分诊屏","Triage screen","多救治 1 人","Treat 1 more patient"],
  ["凝香盏","Incense cup","多增 1 信任","Add 1 more trust"],
  ["脚踏风箱","Treadle bellows","多炼 2 铜矿","Refine 2 more ore"],
  ["配重吊臂","Counterweighted boom","可加运 1 铜矿","Carry 1 more ore"],
  ["测角镜","Sextant","多取 1 情报，可达 3","Gain 1 more intel, up to 3"],
  ["双腔模","Twin mold","多产 1 批待售特产","Make 1 more export batch"],
  ["定角磨架","Honing guide","多回收 1 木材","Recover 1 more wood"],
  ["回流冷管","Reflux coil","多回收 1 药草","Recover 1 more herb"]
];
function toolSpec(n,b){
  const [zh,enName,zhEffect,enEffect]=benchBook[n];
  const [w,m,_,life]=game.villageInfo.toolPlans[n];
  const tool=b?.tool,left=tool?tool.batches*life-tool.used:0;
  const goods=lifeGoods(),cost=goods[1]+" ×"+w+" · "+goods[3]+" ×"+m;
  const cargo=[2,7,13,19].includes(n);
  const culture=[5,11,17].indexOf(n);
  const cultureGain=[7,5,2][culture],limit=[0,5,8][culture];
  const detail=L(zhEffect,enEffect)+(culture>=0?L("。若港口信任已达标，转为改善邻里关系。最低单向信任低于 ",". If port trust is met, help neighbors instead. Lowest trust below ")+limit+" → +"+cultureGain:"")+
    ([13,23].includes(n)?L("。按诊疗需要备药，目标为 14 加每 4 位居民 1 份、每位候诊者 3 份，最多计 5 人"," Use a clinic target of 14 plus 1 per 4 residents and 3 per waiting patient, up to 5 patients"):"")+(cargo?L("，仅在余料和对岸缺口都够时多扣 1 件。"," · One extra unit of stock if surplus and need allow."):"");
  return {w,m,life,left,tool,cost,title:L(zh,enName),detail};
}
function tradeLabel(n){
  const a=tradeNames[n];
  return [L(a[0],a[2]),L(a[1],a[3]),L(a[4],a[5])];
}
function hazardArt(n){
  const a=node("canvas","");a.className="hazardArt";a.width=a.height=28;a.setAttribute("aria-hidden","true");
  const c=a.getContext("2d"),r=(x,y,w,h,color)=>{c.fillStyle=color;c.fillRect(x,y,w,h)};
  const ice="#e0ffff",blue="#69b2c8",sea="#316380",red="#ed8561",gold="#ffcf77";
  r(0,0,28,28,"#102d35");
  if(n===0||n===2){
    if(!n){r(8,11,11,9,gold);r(10,14,4,6,"#885645");for(let y=0;y<6;y++)r(13-y,6+y,2*y+1,1,red)}
    else {r(6,9,12,6,red);r(8,7,8,10,red);r(10,10,2,2,"#43272f");for(let y=0;y<6;y++)r(18+y,11-y,1,1+2*y,gold)}
    for(let j=0;j<3;j++)for(let x=2;x<26;x++)r(x,17+3*j+Math.round(Math.sin(x*.65+j)),1,3,[n?red:ice,blue,sea][j]);
  }else if(n===1){
    for(const [x,y,h] of [[6,12,11],[10,6,18],[14,10,14],[18,14,9]]){r(x,y,4,h,red);r(x+1,y-3,2,4,red)}
    r(10,16,7,7,gold);r(12,12,3,12,gold);r(12,19,3,5,ice);
  }else if(n===3){
    for(let i=-10;i<=10;i++){r(13+i,13,1,2,blue);r(13,13+i,2,1,blue);if(Math.abs(i)<8){r(13+i,13+i,2,2,ice);r(13+i,13-i,2,2,ice)}}
    r(11,11,6,6,ice);
  }else{
    r(5,4,2,21,gold);r(7,5,15,8,red);r(14,12,10,4,"#b84e48");
    for(let i=0;i<4;i++)r(9+4*i,19,3,4,ice);r(8,20,17,2,gold)
  }
  return a
}

const depotBook=[
  ["地窖","Root cellar","干粮箱","Ration crate","粮低于两天口粮或 12，补 2 粮","Add 2 food below two days of meals or 12 food"],
  ["木料堆栈","Timber yard","榫卯包","Joint kit","木少于 5，补 2 木","Add 2 wood below 5"],
  ["草药冷库","Cold room","冷藏药材","Chilled herbs","药少于 5，补 2 药","Add 2 herbs below 5"],
  ["铜料库","Copper vault","铜坯","Copper blank","铜少于 4，补 2 铜","Add 2 ore below 4"],
  ["浮桥站","Pontoon yard","浮桥节","Pontoon","抢通非战区关闭的航路","Reopen a closed route outside a war zone"],
  ["隔离站","Isolation ward","防疫箱","Sanitary kit","至少 3 人待诊时接诊 3 人","Treat 3 when at least 3 are waiting"],
  ["暖屋","Winter lodge","炭火盆","Brazier","冬季繁荣低于 95 时恢复 9","Restore 9 prosperity below 95 in winter"],
  ["复模房","Pattern shop","替换模具","Spare die","半成品耗尽时生产 1 件","Make 1 intermediate when none remain"],
  ["林下果园","Berry nursery","果苗盘","Berry tray","野果低于 80%，恢复 12 点","Restore 12 wild berries below 80%"],
  ["护林站","Ranger post","树苗束","Saplings","森林低于 75%，恢复 18 点","Restore 18 timber below 75%"],
  ["野种库","Seed bank","药草种球","Herb bulbs","野生药草低于 70%，恢复 20 点","Restore 20 wild herbs below 70%"],
  ["育鱼池","Hatchery","鱼苗篓","Fry basket","鱼群低于 85%，恢复 10 点","Restore 10 fish below 85%"],
  ["野保所","Wolf refuge","诱食包","Bait pouch","狼群低于 55%，恢复 6 点","Restore 6 wolves below 55%"],
  ["巡护营地","Patrol camp","巡护物资","Patrol gear","任一生态资源低于 60% 且未受保护，保护 1 天","Protect for a day if any habitat stock is below 60% and unprotected"],
  ["截流坝","Debris dam","拦木网","Drift net","洪灾后六天内木少于 16，打捞 3 木","Recover 3 wood below 16 within six dawns of a flood"],
  ["避难洞","Cliff shelter","应急灯","Signal lamp","战区封锁时信任低于 40，提升 3","Gain 3 trust below 40 during a blockade"],
  ["净水厂","Waterworks","净水罐","Water jar","恢复 8 繁荣","Restore 8 prosperity"],
  ["流动诊所","Mobile clinic","出诊箱","House call kit","接诊最多 4 位待诊者","Treat up to 4 waiting patients"],
  ["观星楼","Observatory","星图","Star chart","增加 1 级遗迹情报，最多 3 级","Gain 1 scouting level, up to 3"],
  ["理疗院","Infirmary","外敷膏","Poultice","本港休整旅人中生命最低者恢复 24","Heal the weakest available local traveler by 24 HP"],
  ["歇脚亭","Wayside inn","补给篮","Trail basket","本港休整旅人中体力最低者恢复 28","Restore 28 energy to the most tired available local traveler"],
  ["译馆","Embassy","双语文书","Treaty draft","争议区在此的最低外交关系提升 2","Improve the weakest local diplomatic relation by 2"],
  ["夜校","Night school","实训册","Workbook","经验最少的在业居民获得 2 经验，最多 10","Give the least experienced worker 2 XP, up to 10"],
  ["调解室","Mediation hall","和解茶","Peace tea","缓和最差的本地关系，双方负信任各回升 2","Repair the worst local dispute by 2 per negative side"],
  ["驿站","Postal relay","家书袋","Letter pouch","异港好友亲密低于 8 时提升 1","Add 1 rapport below 8 for friends in different ports"],
  ["联谊馆","Social club","结伴帖","Invitation","休整旅人对最疏远同伴的好感低于 12 时提升 1","Improve a local traveler’s weakest bond below 12 by 1"],
  ["见习所","Trade school","学徒工具","Practice tools","每业一名经验不足 3 的在业者获得 1 经验","Give 1 XP to one novice below 3 XP per trade"],
  ["康复营","Recovery camp","复健带","Therapy bands","本港参战过、休整且生命低于 75 的旅人各恢复 10","Heal each available local veteran under 75 HP by 10"],
  ["救济船埠","Relief quay","救济包","Food parcel","存粮至少 18 时给缺粮且人口最多的通航港送 2 粮","At 18 food or more, send 2 to the largest reachable port short of food"],
  ["票号","Clearing house","周转凭单","Voucher","港款低于 24 时从地方金库调拨 3 金","Move 3 local treasury gold to the port below 24 cash"],
  ["社区卫生所","Health center","家庭药箱","Family kit","人口至少 24 时接诊 1 人并恢复 3 繁荣","At 24 residents, treat 1 patient and restore 3 prosperity"],
  ["引航塔","Pilot tower","引航旗","Pilot flag","通航时为离港商会货船缩短 30 步，余程须超过 30","Cut 30 steps from a departing freighter with over 30 left on an open route"]
];
function depotArt(n){
  const a=node("canvas","");a.width=40;a.height=32;a.className="depotArt";a.setAttribute("aria-hidden","true");
  const c=a.getContext("2d"),r=(x,y,w,h,color)=>{c.fillStyle=color;c.fillRect(x,y,w,h)};
  const group=Math.floor(n/8),form=n%8,ink="#0e202c",gold="#ffc673",tile=["#995840","#357d71","#416593","#82527a"][group],
    light=["#ed9b58","#78cb96","#86bed8","#d997ac"][group],wall=["#e5c48e","#d2e6ac","#c9dae1","#ead4ac"][group];
  r(2,27,36,3,ink);r(4,26,32,2,"#6c9276");r(8,28,24,1,"#bea674");
  const roof=(x,y,w,h)=>{
    r(x,y,w,27-y,ink);r(x+1,y+1,w-2,25-y,wall);r(x+w-5,y+1,4,25-y,"#957459");
    for(let i=0;i<h;i++){
      const lo=x-2+i,span=w+4-2*i;
      r(lo,y-i,span,1,ink);r(lo+1,y-i,span-2,1,i===h-1||i===1?light:tile);
      r(lo+1,y-i,2,1,light);if(i>1&&i%3===0)r(lo+4,y-i,span-8,1,"#0003");
    }
    for(let i=x+2;i<x+w-3;i+=6){r(i,y+3,4,5,ink);r(i+1,y+4,2,3,gold)}
  };
  if(form===0){roof(4,19,32,7);r(8,12,24,2,light)}
  if(form===1){roof(3,16,17,7);roof(21,16,16,7)}
  if(form===2){roof(6,15,28,5);r(26,6,4,6,ink);r(26,5,6,2,light);r(27,2,4,2,"#abc7c4")}
  if(form===3){roof(7,19,26,8);roof(15,10,10,6)}
  if(form===4){roof(3,19,34,5);roof(11,14,18,7)}
  if(form===5){roof(4,13,21,8);roof(25,19,12,6)}
  if(form===6){roof(3,18,17,6);roof(20,11,15,8);r(27,1,1,5,ink);r(28,1,6,3,gold)}
  if(form===7){roof(4,17,32,4);roof(12,11,16,3);r(17,5,6,3,tile);r(19,2,2,4,light)}
  r(15,18,10,9,ink);r(16,19,8,7,"#634234");r(17,20,2,6,"#a15f3b");r(22,22,1,2,gold);
  r(14,10,12,10,ink);r(15,11,10,8,tile);
  const stamp=[
    [4,14,4,14,4],[4,12,31,14,4],[4,4,31,4,4],[14,17,21,17,14]
  ][group];
  stamp.forEach((bits,y)=>{for(let x=0;x<5;x++)if(bits>>x&1)r(18+x,12+y,1,1,"#fff6bc")});
  return a
}

const supplyBook=[
  ["破浪弹","Surf bomb","首轮增伤 10","Opening hit +10"],
  ["碎壳盐","Shell salt","敌方有盾时增伤为盾值加 4","Against a shield, add its strength plus 4 damage"],
  ["船首楔","Prow wedge","守护首轮增伤 6，减伤 6","Guard opening · hit +6, block 6"],
  ["虹贝膏","Shell balm","第二轮有人生命低于 70，减伤 4，治疗 14","Round 2 with an ally below 70 HP · block 4, heal 14"],
  ["裂礁钉","Coral spike","礁甲巨蟹举盾轮增伤 16，减伤 5","Reef crab shield turn · hit +16, block 5"],
  ["落潮锚","Ebb anchor","首领挨打后剩余生命不高于 24，补足致命伤害","Finish a boss left with 24 HP or less"],
  ["避雷索","Grounding cord","风暴中减伤 8，全队体力 +10","Storm · block 8, party energy +10"],
  ["醒风茶","Gale tea","有人体力不高于 24，全队体力 +22","Any energy at 24 or less · party energy +22"],
  ["炸雷珠","Thunder bead","第三轮增伤 9，减伤 7","Round 3 · hit +9, block 7"],
  ["急行香","Runner incense","强攻第二轮增伤 7，全队体力 +17","Assault round 2 · hit +7, party energy +17"],
  ["引电鳍","Storm fin","风暴鳐每第三轮增伤 14，减伤 12","Storm ray every third round · hit +14, block 12"],
  ["风眼酒","Eye of the storm","首领第四轮起有人体力不高于 30，增伤 10，全队生命 +10、体力 +25","Boss round 4+ with energy at 30 or less · hit +10, party HP +10 and energy +25"],
  ["护面砂","Iron grit","普通守卫首轮减伤 4，全队体力 +8","Guard enemy opening · block 4, party energy +8"],
  ["赤铁粉","Rust powder","强攻时有人生命不高于 60，减伤 8，治疗 8","Assault with any HP at 60 or less · block 8, heal 8"],
  ["铸盾蜡","Shield wax","均衡或守护遇盾减伤 8，全队生命 +6","Balanced or Guard against a shield · block 8, party HP +6"],
  ["矿灯芯","Miner wick","无情报首领战首轮增伤 8，减伤 5","Boss opening without intel · hit +8, block 5"],
  ["穿岩钻","Stone drill","铁脊巨像第二轮增伤 20，全队体力 +12","Iron colossus round 2 · hit +20, party energy +12"],
  ["破阵图","Breach chart","首领战有至少两级情报，每级增伤 6，全队生命 +9","Boss with 2+ intel · hit +6 per tier, party HP +9"],
  ["止血苔","Clotting moss","有人生命不高于 60，治疗 22","Any HP at 60 or less · heal 22"],
  ["露水丸","Dewdrops","两人生命低于 70，全队生命 +10","At least two below 70 HP · party HP +10"],
  ["救生藤","Rescue vine","已接受救援，减伤 6，全队体力 +15","After rescue · block 6, party energy +15"],
  ["回春膏","Revival paste","有人生命不高于 35，减伤 4，治疗 36","Any HP at 35 or less · block 4, heal 36"],
  ["除荆油","Thorn oil","荆棘树王第二轮增伤 12，全队生命 +18","Briar king round 2 · hit +12, party HP +18"],
  ["花雨瓶","Petal rain","三人生命均低于 70，减伤 3，全队生命 +20","All below 70 HP · block 3, party HP +20"],
  ["残月片","Moon chip","敌方半血及以下增伤 8，全队体力 +4","Enemy at half HP or less · hit +8, party energy +4"],
  ["月白帷","Lunar veil","均衡第二轮减伤 5，全队生命 +7","Balanced round 2 · block 5, party HP +7"],
  ["星轨墨","Starlight ink","有情报首领战首轮增伤 4 加每级 2，减伤 3，全队体力 +8","Boss opening with intel · hit +4 and +2 per tier, block 3, party energy +8"],
  ["长夜烛","Midnight candle","首领战第四轮起增伤 13，减伤 5","Boss round 4+ · hit +13, block 5"],
  ["蛇影镜","Serpent mirror","月潮巨蛇半血及以下增伤 11，减伤 10","Moon serpent at half HP or less · hit +11, block 10"],
  ["归航灯","Homeward light","第三轮起有人生命不高于 45，增伤 12，减伤 4，治疗 24","Round 3+ with any HP at 45 or less · hit +12, block 4, heal 24"]
];
function supplyArt(n){
  const a=node("canvas","");a.width=a.height=24;a.className="trophyArt";a.setAttribute("aria-hidden","true");
  const c=a.getContext("2d"),r=(x,y,w,h,t)=>{c.fillStyle=t;c.fillRect(x,y,w,h)};
  const [ink,light]=[["#337c88","#9bece2"],["#654a99","#dfc1ff"],["#a4573d","#ffc46d"],["#438663","#c0ee8b"],["#4565a7","#bbdcff"]][Math.floor(n/6)];
  const form=n%6,dark="#101d29";
  const draw=(x,y,rows,color)=>rows.forEach((row,i)=>{for(let j=0;j<5;j++)if(row>>j&1)r(x+j,y+i,1,1,color)});
  r(4,20,16,2,dark);r(8,1,8,4,dark);r(9,2,6,3,"#dba664");r(9,5,6,3,light);
  for(let i=0;i<13;i++){
    const w=[Math.min(8,i+3,16-i),5+Math.min(i,2),Math.min(8,3+i,15-i),4+Math.floor(i/3),Math.min(9,4+i,18-i),Math.min(9,4+i*2,18-i*2+5)][form];
    r(11-w,7+i,w*2+2,1,dark);r(12-w,7+i,w*2,1,i<3?"#72868a":ink);
    if(i>0&&i<9)r(13-w,7+i,1,1,light);
  }
  r(7,6,10,2,"#edc376");r(8,11,8,7,dark);
  draw(10,12,[[4,14,31,14,4],[17,10,4,10,17],[14,31,31,14,4],[4,6,31,12,4],[14,17,17,17,14],[4,4,31,4,4]][form],light);
  return a
}
const trophyBook=[
  ["碎浪短矛","Breaker spear","首轮攻击 +5","First hit +5"],
  ["钻贝锥","Shell auger","敌方举盾时穿甲 +6","Pierce +6 against shields"],
  ["珊瑚圆盾","Coral buckler","首轮减伤 3","Block 3 on the opening round"],
  ["潮锁链","Tide chain","守护战术下攻击 +3","Hit +3 in Guard stance"],
  ["礁冠","Reef crest","首领战第 1、4、7、10 轮减伤 2，穿甲 +4","Boss rounds 1, 4, 7 and 10 · Block 2, pierce +4"],
  ["落雷锤","Thunder mallet","每三轮攻击 +6","Every third hit +6"],
  ["避风斗篷","Gale cloak","风暴期间减伤 3","Block 3 during storms"],
  ["长鸣哨","Tin whistle","任一队员体力不高于 24 时攻击 +3","Hit +3 when any ally has 24 energy or less"],
  ["电鳐灯","Ray lantern","每三轮减伤 3、治疗 3","Every third round · Block 3, heal 3"],
  ["断云斧","Cloud cleaver","首领战第三轮攻击 +8、减伤 3","Boss round 3 · Hit +8, block 3"],
  ["矿工镐","Pit pick","普通守卫战攻击 +3","Hit +3 against regular guards"],
  ["双环甲","Double mail","偶数轮减伤 2","Block 2 on even rounds"],
  ["重铸护膝","Iron greaves","强攻战术下减伤 2","Block 2 in Assault stance"],
  ["铁脊罗盘","Iron compass","首领战每级情报攻击 +2","Boss fights · Hit +2 per intel tier"],
  ["熔炉钳","Forge tongs","敌方举盾时攻击 +4、减伤 2","Hit +4 and block 2 against shields"],
  ["苔药瓶","Moss flask","任一队员生命低于 60 时治疗 5","Heal 5 if any ally is below 60 HP"],
  ["花苞铃","Bud bell","第二轮治疗 10","Heal 10 on round 2"],
  ["藤心坠","Vine heart","佩戴者生命不高于 50 时减伤 3","Block 3 when the wearer has 50 HP or less"],
  ["接骨枝","Splint rod","本场接受救援后攻击 +4、治疗 4","After rescue this fight · Hit +4, heal 4"],
  ["双生花","Twin blooms","至少两人生命低于 60 时减伤 2、治疗 7","Two or more allies below 60 HP · Block 2, heal 7"],
  ["弯月刀","Crescent blade","敌人生命不高于一半时攻击 +4","Hit +4 against enemies at half HP or less"],
  ["守月沙漏","Moon glass","从第四轮起减伤 2","Block 2 from round 4"],
  ["夜航星盘","Night dial","首领战没有情报时治疗 4","Heal 4 against a boss with no intel"],
  ["银鳞甲","Silver scales","首领生命不高于一半时减伤 3","Block 3 against bosses at half HP or less"],
  ["潮汐琴","Tide harp","均衡战术奇数轮攻击 +4、治疗 4","Odd rounds in Balanced stance · Hit +4, heal 4"]
];
function trophyIcon(n){
  const art=node("canvas","");art.width=art.height=24;art.className="trophyArt";
  const c=art.getContext("2d"),k=Math.floor(n/5);
  const [deep,mid,light]=[["#26777a","#5ccebc","#d8ffde"],["#5960a3","#b2a0f4","#ffe1ff"],["#86452c","#e48742","#ffdf7d"],["#367944","#86c657","#f0f592"],["#316598","#82c8f8","#fff9d6"]][k];
  function box(x,y,w,h,color){c.fillStyle=color;c.fillRect(x,y,w,h)}
  function dot(x,y,color){box(x,y,1,1,color)}
  box(0,0,24,24,"#0f222c");box(1,1,22,22,deep);box(2,2,20,20,"#193447");
  for(let j=0;j<4;j++){
    const x=j%2?21:2,y=j>1?21:2;
    box(x-1,y-1,3,3,deep);dot(x,y,light);
  }
  // Each row is a nine-pixel relief. Bits encode the silhouette, neighboring pixels cast the edge shade.
  const masks=[
    [7,15,31,14,52,120,96,192,384],
    [4,14,28,56,112,248,192,352,128],
    [56,254,511,511,511,254,254,124,56],
    [14,17,23,58,56,184,464,272,224],
    [16,146,341,511,254,124,56,124,254],
    [28,62,127,62,60,112,224,448,128],
    [56,124,108,254,254,511,495,455,257],
    [7,15,28,56,112,232,216,248,112],
    [56,68,254,124,108,124,124,254,56],
    [12,31,63,55,115,224,192,384,256],
    [62,127,231,386,112,224,192,384,256],
    [198,495,511,254,238,254,238,254,124],
    [238,238,238,238,238,102,102,231,495],
    [56,124,239,223,511,502,478,124,56],
    [130,130,198,108,56,108,198,198,198],
    [56,16,56,124,254,254,254,254,124],
    [16,56,124,124,254,254,511,0,56],
    [387,198,108,56,254,254,124,56,16],
    [3,39,60,24,112,224,216,392,256],
    [198,495,198,68,108,56,186,124,16],
    [28,60,112,224,192,192,227,126,60],
    [254,124,124,56,16,56,108,124,254],
    [16,124,186,341,511,341,186,124,16],
    [198,495,254,495,124,254,124,56,16],
    [6,206,253,181,181,181,181,126,56]
  ][n];
  masks.forEach((row,y)=>{for(let x=0;x<9;x++)if(row&(256>>x)){
    const u=3+x*2,v=3+y*2;
    box(u,v,2,2,deep);box(u,v,1,2,mid);dot(u,v,(masks[y-1]&(256>>x))?mid:light);
    if((x+y+n)%7===0)dot(u+1,v,"#ffe4a0");
  }});
  return art;
}
function forumStories(){
  return en?[
    ["The missing jetty","Patients wait on the ridge. The shipwright and the doctor both need the only crew of porters.","Rig a temporary pier","Evacuate patients"],
    ["Roots in the ashes","The ranger says the roots are still alive. The infirmary will run out of herbs if the rain comes late.","Save the forest belt","Supply the infirmary"],
    ["A red morning","Fishers need to tow the pens. Someone has taken a catch covered in red foam home for dinner.","Move the fry","Send doctors door to door"],
    ["The frozen mill","The waterwheel has iced over and the night patrol is missing. The kitchens can serve only one group first.","Cook porridge for the town","Send soup to the injured"],
    ["White flags","Both shores agree to exchange casualties. The smith wants to melt an old bell before the crossing shuts.","Send negotiators","Reclaim the copper"],
    ["An empty basket","The last berries are gone. Growers want to save the seeds as word comes of an incoming grain boat.","Sow the riverbank","Meet the grain boat"],
    ["Salvage rights","The carpenter wants whole planks from a broken barge. Apprentices ask for offcuts for cargo crates.","Keep the planks","Make parts from scraps"],
    ["The last bundle","The healer wants the hillside to recover. The traveling clinic still has distant homes to visit.","Save seedlings","Visit the outlying homes"],
    ["A blue glimmer","A few props still hold the old pit. Miners want surface copper while scouts want to map the shaft.","Mine near the entrance","Survey the shaft"],
    ["Waiting room","The queue winds around the block. A carpenter offers to turn the empty house next door into a ward.","Hire more doctors","Open a larger waiting room"],
    ["The lodging book","Families displaced by damaged roofs are fighting over spare beds.","Repair roofs and cook meals","Settle the dispute"],
    ["Unpaid bills","The wharf is short of cash. Merchants want to catch the next tide. Local shops need an advance.","Advance workshop pay","Hire a harbor pilot"],
    ["A first commission","The master offers two orders. One has a deadline. The other gives an apprentice time to work copper.","Work alongside the master","Practice copperwork"],
    ["The broken cane","A wounded scout insists on drawing the map before the trail fades. The medic wants them in bed.","Arrange convalescence","Record the route first"],
    ["The watch bell","The shift bell rang and nobody came. The cooks and sailors have different ideas about night duty.","Bring food and relief","Pair the night watch"],
    ["Footprints beyond the gate","A mason spots ancient trail marks. The guide would rather follow fresh footprints.","Track the prints","Brace the entrance"],
    ["Two charts","Two pilots mark the same rock on opposite sides of the border. Fishers are afraid to sail.","Survey together","Publish old logs"],
    ["A truce market","Two former rivals must share a stall. The fleet wants to resume trade first.","Host reconciliation talks","Send a trial shipment"],
    ["The windowsill garden","Pupils want to gather plants with the healer. Their teacher notices some have missed breakfast.","Teach herb gardening","Serve school breakfasts"],
    ["Two locks on the well","Each neighbor has locked the shared well. Someone must haul water until both agree to open it.","Pair travelers to haul water","Mediate the quarrel"],
    ["The missing sail","The crew is late. The forester says the nursery stock may still survive the delay.","Guide the vessel home","Rescue the saplings"],
    ["Summer in the shallows","Tide pools teem with fry. Fishers want a nursery, but the captain fears delays to the grain run.","Set aside a nursery","Unload grain now"],
    ["Hillside newcomers","New households fill the hill. Should they plant a shared orchard or open a training yard?","Plant a common orchard","Train apprentices"],
    ["The last lamp oil","One drum will light the harbor for a night. Families want a feast and traders want another shift.","Hold a neighborhood feast","Open the night workshop"]
  ]:[
    ["被冲走的栈桥","候船的病人挤在高处。船匠和医师都要借走镇上唯一的一队搬运工。","先架临时栈桥","先疏散病患"],
    ["灰烬里的树根","守林人说焦黑的根还活着。药师说雨再晚几天，临时病棚就要断药了。","保住林带","调药到病棚"],
    ["海水变色的清晨","养鱼人要拖开网箱。有人把沾上红沫的渔获偷偷带回了家。","迁移鱼苗","入户巡诊"],
    ["结冰的风车","磨坊水轮冻住了，巡夜人还没回来。大灶只能先供一处。","给居民熬粥","给伤员送热汤"],
    ["关卡外的白旗","两岸约好用白旗交换伤员。铜匠担心关卡封得更久，急着拆旧钟补锅。","派出谈判船","回收钟铜"],
    ["空筐里的果核","最后一筐野果已被分完。种植户想留下果核，码头却传来运粮船的消息。","播种河滩","接应粮船"],
    ["拆船木的归宿","旧驳船的木板还能用。木匠要整板，学徒想把边角料拼成货箱。","整板入库","拼接半成品"],
    ["最后一捆止血草","村医担心采空药坡，巡诊队却想今天就去最远的人家。","留下种苗","组织巡诊"],
    ["废井下的蓝光","矿坑只剩几根撑柱。矿工想回收浅层铜矿，探险队想先测一遍深井。","采浅层矿","绘制井道图"],
    ["等候室的长凳","候诊队排到了街角，木工提议把隔壁空屋腾出来。","增加当班医师","改建候诊室"],
    ["旧街的借宿簿","损坏的房屋还没修复，两户人家为借住的床位吵起来了。","修屋供饭","调解住户纠纷"],
    ["码头的欠账单","码头缺周转金，货主想赶下一班船，库管希望给本地作坊一笔预付款。","预付加工款","给货船配引航员"],
    ["第一个独立订单","老师傅把两张订单留给学徒。一张按期交货，另一张可以慢慢练习打铜。","跟班学艺","试做铜器"],
    ["折断的手杖","受伤的探路人坚持回来画地图，队医要他立刻躺下。","安排休养","先记录路线"],
    ["换岗前的铃声","值夜人听到铃声，却没人来接班。厨房和船员各有一套轮值方案。","送餐换岗","安排结伴值夜"],
    ["石门后的脚印","石匠辨出岩壁上旧日的路标，向导更相信刚留下的脚印。","跟踪脚印","撑稳洞口"],
    ["两张不同的界图","两位领航员把同一块礁石画在不同的边界内。渔户迟迟不敢下水。","请双方会勘","公开旧航海日志"],
    ["停火后的第一市集","曾经隔海争执的两家要共用一个摊位。船队想先恢复货运。","安排和解席","先行试航"],
    ["窗台上的药盆","孩子们想跟药师走进山里，老师却发现有学生还没吃早饭。","开办药圃课","添置学堂早饭"],
    ["公井的两把锁","吵架的邻居各给井盖挂了一把锁。开锁前需要有人从邻街送水。","请旅人结伴送水","召集邻里解锁"],
    ["迟到的帆影","船员迟迟没有靠岸。仓里的木料受潮，工头说还能做些补救。","引船入港","抢救苗木"],
    ["浅滩上的夏营","潮池里挤满小鱼。渔民想划出育苗地，船长担心拖慢粮船。","封一片育苗地","把粮食送上岸"],
    ["挤满新人的坡地","山坡住满了新居民。大家在果林和传授手艺的院子之间犹豫。","开垦公共果园","设立师徒院"],
    ["庆典剩下的灯油","最后一桶灯油够照亮一晚。港内想办夜宴，外港商队想连夜开工。","办邻里夜宴","开通夜间工坊"]
  ];
}
function harborLetters(){
  return [
    [L("帆布病房","A sailcloth ward"),L("鱼市收摊后，帆匠把旧帆挂在两根桅杆间。医师想在这里开夜诊，也可以把草药分到每条街。","The sailmaker has hung a spare sail over the empty fish market. Pay for a night clinic or send herbs door to door."),L("值夜的医师交回了灯。","The night doctor returned the lamp."),L("药包系在了每条巷子的门环上。","Herb bundles hang from door knockers in every lane.")],
    [L("捞起破网","Torn nets"),L("满载的船在礁石上扯破了网。雇渔船赶下一潮，或送木料做一座谁都能用的补网架。","A laden trawler tore its nets on the reef. Charter a boat for the next tide or build a public mending rack."),L("鱼获赶在早市前入库。","The catch reached the warehouse before market."),L("架上挂着七户人家的网。","Seven families have hung up their nets.")],
    [L("盐沼白花","Marsh blossoms"),L("白花只在退潮时露头。采药人愿意趁夜赶去，家里的老人则盼着一顿热饭。","Low tide exposes the white flowers. Send pickers out at night or take hot meals to their elders."),L("篮底的花还沾着泥。","Mud still clings to the last blossoms."),L("老人们围着灶台讲起了往事。","The elders traded stories by the stove.")],
    [L("漂木湾","Driftwood Bay"),L("湾里漂着许多断桅。岸边木匠想捞起能用的梁，收到铜料的修船队则能补好救生艇。","Broken masts drift into the bay. Hire salvagers for lumber or send ore for lifeboat fittings."),L("木匠刨掉了木梁上的盐霜。","The carpenters planed the salt from the beams."),L("救生艇上的桨架重新铆紧了。","The lifeboat’s oarlocks are secure again.")],
    [L("井底铜绿","Verdigris"),L("老矿井露出一条绿线。付钱重开浅层矿道，或送坑木把受伤的探路人抬出来。","A green seam appears in the old mine. Fund a shallow cut or send timbers to carry out an injured explorer."),L("第一辆矿车出了井。","The first ore cart rolled into daylight."),L("担架越过了最后一道坡。","The stretcher cleared the final slope.")],
    [L("最后一班岗","The last watch"),L("瞭望员把归船认成了礁石。雇人替班让旅人歇息，或给轮值的街坊送去药茶。","A lookout mistook a returning ship for a reef. Pay a relief watch or brew tea for the neighborhood patrol."),L("换班铃终于响了。","The relief bell sounded."),L("茶壶在塔下传了一圈。","The kettle made a round beneath the tower.")],
    [L("界石两边","Across the border"),L("战事隔开了赶集的人。可托信使传递家书，若水路重开，也可送口粮让向导另探小道。","Fighting has split the market crowd. Hire couriers for family letters or, once passage opens, provision a scouting party."),L("界石两边都有人来取信。","People came for letters from both sides."),L("向导留下了一串石标。","The guides left a line of cairns.")],
    [L("雾中三声","Three notes in fog"),L("遗迹旁的雾笛只剩三声。请测绘员循声标路，或给守夜旅人搭个能睡觉的棚。","Only three notes remain in the foghorn by the ruins. Send a surveyor to trace the sound or build a shelter for the watch."),L("航图添上了铅笔线。","Pencil marks cross the chart."),L("棚顶一滴水也没漏。","The roof kept out every drop.")],
    [L("学徒的第一艘船","A first boat"),L("船厂缺木，学徒的船迟迟不能下水。出钱办场义卖让邻居出力，或给拆船匠送铜锯换取旧板。","The apprentice has no timber to finish a boat. Host a benefit for the yard or send copper saws to reclaim old planks."),L("义卖的压轴是一只木头小船。","A wooden toy boat closed the sale."),L("旧船板已按长短分好。","The salvaged planks are sorted by length.")],
    [L("苦泉","Bitter spring"),L("公井一夜变苦。请石匠重铺井沿，或送药给喝过井水的旅人。","The public well turned bitter overnight. Pay masons to rebuild the rim or send medicine to an explorer who drank from it."),L("井边又排起了水桶。","Buckets line the rim again."),L("旅人收起了空药瓶。","The traveler packed away an empty vial.")],
    [L("废墟下的绳结","Knots beneath the ruins"),L("探险队找到了前人留下的救援绳。请教练照顾受伤队员，或给搬运工备饭，运走废弃矿轨。","A rescue rope hangs in the cleared ruins. Hire an instructor to help the injured or feed a crew recovering ore from disused rails."),L("练习场上多了几条软垫。","New mats cover the training ground."),L("最后一段铁轨运到了炉边。","The last rail reached the furnace.")],
    [L("屋顶温室","Rooftop gardens"),L("街巷挤满新住户，只有屋顶还晒得到太阳。雇人种药草，或送铜管接水种菜。","New families fill the lanes. Only rooftops get enough sun. Pay an herbalist or send pipes to irrigate vegetables."),L("新叶在瓦片间冒了头。","Leaves peek out between the tiles."),L("第一批菜从屋顶吊了下来。","The first baskets came down on ropes.")],
    [L("客栈的长桌","The long table"),L("老水手为过路人腾出长桌。资助一场师徒讲习，或为旅人添一锅热粥。","An old sailor clears a long table at the inn. Sponsor an apprentice lesson or share porridge with tired travelers."),L("学徒带走了一本手记。","An apprentice left with a notebook."),L("客栈掌柜刮净了锅底。","The innkeeper scraped the pot clean.")],
    [L("灯下识字班","Lessons by lamplight"),L("镇公所借出了议事厅。请老师教新手算账，或送木料做长凳向全镇开放。","The council lent out its hall. Hire a tutor for novice bookkeepers or build benches so everyone can attend."),L("黑板上记满了整齐的账目。","Neat columns cover the slate."),L("长凳上挤满了听课的人。","Every bench filled up.")],
    [L("两种潮汐表","Two tide tables"),L("邻邦把涨潮写成了退潮。请译员核对港规，或送提神茶，让本地学徒跟着抄写。","A neighbor has translated flood as ebb. Pay interpreters to check the harbor rules or send tea to the local apprentice scribes."),L("两地港口换用了同一张表。","Both ports adopted one chart."),L("学徒已能独自读懂潮汐表。","The apprentice can now read the tides alone.")],
    [L("渡口零钱匣","The ferry tin"),L("渡口的钱匣几乎空了。包船勘察遗迹近路，或送铜料修好接送病人的平底船。","The ferry tin is nearly empty. Charter a boat to chart a shortcut to the ruins or send ore to repair the clinic skiff."),L("新水路标上了浮标。","Buoys mark the new passage."),L("接诊船在天亮时靠岸。","The clinic skiff docked at dawn.")]
  ];
}

const questionBook=[
  ["盐袋上的绳结","The knot on the sack","粮送到了。收货的孩子一直盯着我的活结，我该再跑一趟，还是教大家一起打？","The grain arrived. A child kept watching my quick-release knot. Another run, or time to teach it?"],
  ["最后一盏诊灯","One lamp still lit","送走最后一位病人，灯油还剩半壶。我该接下一班，还是睡个好觉？","My patient went home. There’s still oil in the lamp. Should I take another shift or get some sleep?"],
  ["第二把刨子","A plane for two","徒弟今天终于刨出了薄花。再教一次，还是先让徒弟自己试几天？","My apprentice shaved off a perfect curl. Teach again, or give the apprentice a few days to practice alone?"],
  ["合拢的院门","The gate swings shut","争吵停了，院门也修好了。有人还攥着磨破的手，我该去哪里帮忙？","The quarrel is over and the gate is mended. A neighbor is nursing a scraped hand. Where should I help next?"],
  ["空车回坡","Empty cart uphill","我推车到了码头，轮班的名额已经没了。听说诊所也缺人。","I wheeled my cart to the pier too late for a turn. I hear the clinic could use a hand."],
  ["多出的白围裙","The spare apron","系好围裙，却没轮到我出诊。隔壁学徒正为抄错标签发愁。","I tied my apron but missed the clinic shift. Next door, an apprentice has mixed up the labels."],
  ["没人坐的板凳","An empty bench","备好的凳子空了一早，没带成徒弟。粮仓那边的车轮又响了。","I set out a bench but had nobody to teach. I can hear the grain carts rolling again."],
  ["两头落空","Between two doors","我准备了两份茶，没赶上劝和。再去敲门，会不会多事了？","I brewed two cups but missed my chance to mediate. Would knocking again make things worse?"],
  ["卸下扁担","Putting down the yoke","抢完送粮的班，我的胳膊抬不动了。歇两个清晨，还是先少接几趟？","After volunteering for a grain run I can barely lift my arms. Two mornings off, or fewer runs for a while?"],
  ["天亮时的药钟","The dawn bell","排过诊疗的班，我累得听错了钟。下一回，换去粮船透透气好吗？","I was so tired after the clinic roster I mistook the bell. Should I get some air on the grain boat?"],
  ["磨秃的粉笔","Chalk to the nub","带徒这件事耗光了力气。我是不是该给自己的心愿留些时间？","Trying to teach has worn me out. Should I save a little time for my own ambitions?"],
  ["沙哑的和事佬","A hoarse peacemaker","邻里纠纷让我精疲力竭。我倒愿意和学徒安静地做点东西。","This dispute has worn me out. I’d gladly spend a quiet hour making things with an apprentice."],
  ["粮船捎来的话","Word from the grain boat","听说邻居送成了一趟粮。码头在争谁该先上船，我能学着帮哪头？","A neighbor got grain through. People on the quay argue over who boards first. Which job should I try?"],
  ["邻居的药篮","A neighbor’s basket","邻居跟我讲了出诊的事。要我也去，还是教人把篮子编得结实些？","A neighbor told me about a clinic shift. Should I go too, or teach people to weave stronger baskets?"],
  ["学徒的回声","Lessons travel","我听邻居说起带徒的乐趣。诊所的队伍也在变长，该先帮谁？","A neighbor spoke fondly of teaching. The clinic line is growing too. Where should I help first?"],
  ["握手之后","After the handshake","邻居劝和成功了。一起吃顿饭或许能让大家记得今天的约定。","A neighbor settled a feud. A shared meal might help everyone remember their promise."],
  ["同一段坡道","The same hill","这几天我一再报名送粮。是时候听听自己的心愿，还是少往码头跑？","I keep putting my name down for grain runs. Follow my own goal, or stay away from the quay awhile?"],
  ["值班表上的名字","A name on the rota","这张诊疗轮值表上，我的名字出现了好几次。是不是该退一步？","My name keeps appearing on the clinic rota. Should I step back?"],
  ["反复画的圆","Circles in chalk","我这几天常去带徒，自己的计划却还夹在书页里。该翻开它吗？","I keep signing up to teach. My own plan is still folded in a book. Should I open it?"],
  ["坐在中间的人","The middle chair","大家拉我劝和好几回了。我也想换个位置，哪怕只坐几天。","I keep being asked to mediate. I’d like to try another seat, even for a few days."],
  ["我的第一条航线","A route of my own","我想靠送粮走遍五港，也已经报过班了。该趁热打铁吗？","I want to see all five ports delivering grain. I’ve already signed up once. Should I keep at it?"],
  ["药房门前的愿望","A wish at the dispensary","一直想去诊所帮忙，也去排过班。排队的人吵起来时，谁来劝劝？","I’ve wanted to help at the clinic and tried for a shift. Who steps in when the queue starts arguing?"],
  ["想做师傅的人","Hoping to teach","报名带徒让我离心愿近了一点。我还需要留出一个清晨备课吗？","Signing up to teach brought me closer to my goal. Should I keep a morning free to prepare?"],
  ["握手的练习","Practicing peace","我想让两家人坐到一起，试过才知道不容易。明早再去，还是缓一缓？","I want the two families to sit together. I’ve tried it and it’s hard. Try again or take a breath?"]
];
function neighborhoodQuestion(n,q=null){
  const [z,e,zh,english]=questionBook[n];
  const [cause,job,a,b]=game.villageInfo.questions[n];
  const duty=[L("送粮","food deliveries"),L("诊疗","clinic work"),L("带徒","teaching"),L("和解","mediation")];
  const why=[L("完成过","Completed"),L("未能上岗","Missed a shift"),L("报名后耗尽体力","Out of energy after signing up"),L("听说邻居完成了","Heard a neighbor completed"),L("至少报过两次","Signed up at least twice"),L("尝试过自己的心愿","Tried a duty matching a goal")][cause];
  const advice=r=>r<4?L("多试试","Prioritize ")+duty[r]+L(" · 三天 +8"," · +8 for 3 days"):
    r<8?L("少接","Ease off ")+duty[r-4]+L(" · 三天 −12"," · −12 for 3 days"):
    r===8?(cause===2?L("休息两个清晨","Take two mornings off"):L("明早歇一班","Take tomorrow morning off")):
    L("优先当时的心愿","Favor the goal at the time")+(q?" · "+duty[q.aim]:"")+L(" · 三天 +8"," · +8 for 3 days");
  return {title:L(z,e),body:L(zh,english),why:why+" · "+duty[job],choices:[advice(a),advice(b)]};
}
function neighborhoodPage(s,box,action,view,duties,reasons,line){
  const book=s.questions,current=book?.open;
  box.append(node("h3",L("邻里来问","Neighbors ask")),line(L("居民从近六天的互助日记中选一件事来问。建议改变工作评分，不消耗公款，也不保证能上岗。第三个清晨前答复，逾期照常自主决定。","A volunteer asks about the past six days. Advice affects priorities without spending gold or reserving a shift. Reply before the third dawn or leave it to them.")));
  const card=(q,live)=>{
    const info=neighborhoodQuestion(q.topic,q),name=registryName(q.person);
    const row=div("socPanel questionCard",line("D"+q.day,harborName(q.home),name),node("strong",info.title),
      line("D"+q.source,info.why,...(q.peer==null?[]:[registryName(q.peer)])));
    if(live)row.append(node("p",info.body));
    if(!q.answer&&live){
      row.append(line(L("截止于清晨 D","Due at dawn D")+(q.day+3)));
      for(const [choice,text] of info.choices.entries()){
        row.append(action(text,"giveCounsel",{kind:"counsel",serial:q.serial,choice},
          name+" · "+info.title+"\n"+text+L("，确认答复？"," · Send this reply?")));
      }
    }else if(q.answer){
      row.append(line("D"+q.answer[1],info.choices[q.answer[0]]));
      if(live)row.append(line(L("跟进到 D","Following through D")+(q.answer[1]+3)));
      q.follow.forEach(([duty,done,why],i)=>row.append(line("D"+(q.answer[1]+i+1),duties[duty],reasons[why],
        ...(duty===4?[]:[done?L("完成","Done"):L("名额或物资已用完","Shift filled or supplies gone")]))));
    }else if(!q.left)row.append(line(L("未答复 · 自主决定","No reply · left to the resident")));
    if(q.left)row.append(line(L("已离开互助圈，停止跟进","Left the volunteer circle. Follow-up ended.")));
    if(live){
      const i=s.memorial?s.memorial.ids.indexOf(q.person):q.person;
      if(i>=0)row.append(btn(name+" · "+L("查看日记","Read diary")+" ↗",()=>view(2,i),"readVolunteer"));
    }
    return row;
  };
  if(current)box.append(card(current,true));
  else box.append(line(L("暂无新问题。第六个清晨起，至少间隔四天。","No open question. Starts on day 6, at least four days apart.")));
  box.append(btn(L("返回邻里互助","Back to neighbors"),()=>view(10,current?.home??0),"backNeighbors"));
  if(book?.log.length){
    box.append(node("h3",L("最近的问答","Recent exchanges")));
    for(const q of [...book.log].reverse())box.append(card(q,false));
  }
}

const envoyBook=[
  ["白旗炊烟","Smoke under White Flags","开战第一天，渡口两端都在等晚饭。","On the first day of war, both banks wait for supper.","分送行粮","Share field rations","开救护灶","Open a relief kitchen"],
  ["浮桥缺板","A Gap in the Pontoon","战事第二天，撤离的木匠拆掉了桥心。","On the second day the carpenters have lifted the middle span.","铺回桥面","Replace the decking","雇摆渡人","Hire ferrymen"],
  ["逆风绷带","Bandages against the Wind","战事第三天，伤员的船挂起一面血色帆。","On the third day a boat of wounded raises a bloodied sail.","补药篓","Refill medicine baskets","设包扎点","Set up a dressing station"],
  ["熄烽前一刻","Before the Last Beacon","最后一日，双方守卫约好凭铜牌放行。","On the final day the guards will honor matching bronze tokens.","铸通行牌","Cast safe passes","请中立见证人","Bring neutral witnesses"],
  ["归航的门楣","Lintels for Homecoming","刚停战，归来的船户认不出烧毁的家门。","Returning families barely recognize their doorways in the ash.","补门梁","Replace the lintels","请人标门牌","Pay for house numbers"],
  ["药箱换岗","Change of Watch","休战期间仍有人候诊，随军医师即将离港。","The field doctors are leaving with patients still in line.","留下草药","Leave a dispensary stock","留聘军医","Retain the medics"],
  ["封存的饭盒","Lunch Tins under Seal","休战余下不到四天，哨所要交还最后一批饭盒。","With fewer than four days of truce, the watch must return its tins.","装满再还","Fill the tins first","请医师查验","Pay for a health check"],
  ["界碑上的姓氏","Names on the Boundary","休战港已有领主，家属想在界碑旁刻下失踪者姓名。","Families in a governed port want a record of the missing by the border stone.","立铜铭牌","Set a bronze plaque","雇书记造册","Hire a registrar"],
  ["潮窗重开","A Tide Window Reopens","休战航道可以行船，头班客轮却没有餐食。","The channel is open during the truce but the first ferry has no meals.","供船餐","Provision the ferry","包下沿岸小馆","Book a quayside inn"],
  ["秤砣之争","The Disputed Weight","关系已跌到负二或更低，两地商人各带一套秤砣。","At standing −2 or worse, the traders bring rival sets of weights.","浇铸公秤","Cast a common weight","请行家复核","Commission a weighmaster"],
  ["栈道的裂口","A Split in the Catwalk","木材不足十一份，双方都说该由对岸修栈道。","With fewer than eleven timber units, each bank blames the other for the walk.","补运木料","Supply planks","雇绳桥工","Hire rope riggers"],
  ["被扣的药笺","Prescriptions Impounded","港口还有病人，边吏却看不懂对岸的药笺。","Patients are waiting while guards puzzle over foreign prescriptions.","补齐药方","Supply missing remedies","派双语医师","Send bilingual doctors"],
  ["一席之隔","One Empty Seat","关系只差一点便能和缓，双方都不肯先落座。","A single point divides the parties. Neither wants to sit first.","同分桌粮","Split the table rations","设和解茶席","Host a tea circle"],
  ["重盖印的地图","A Map Sealed Twice","紧张局势下，领主和船家各拿一幅不同的海图。","Skippers contest the territorial seal on their charts.","铸对印","Cast matching seals","雇测绘员","Hire a surveyor"],
  ["先让谁靠岸","Who Berths First","航道仍通，客船与货船为了泊位吵到天亮。","With the route open, crews argue until dawn over the first berth.","搭临时木台","Build a landing stage","请护送员分流","Hire landing escorts"],
  ["生客的碗","Bowls for Strangers","双方尚未结盟。港口厨师想给初访者留一张桌。","Before an alliance forms, the cooks reserve a table for strangers.","备见面礼粮","Offer welcome provisions","开旅人歇脚处","Open a rest house"],
  ["借一根桅杆","A Mast to Lend","木材少于十一份，渔家想凑一根备用桅杆。","Below eleven timber units, fishers want a shared spare mast.","调直木","Supply straight timber","付修补费","Pay for a splice"],
  ["诊室的第二扇门","A Second Clinic Door","和平时期仍有病人排队，邻港的听诊员愿来支援。","In peacetime, a queue draws volunteers from a neighboring clinic.","填药柜","Stock the cabinets","增开诊室","Open a second ward"],
  ["失声的雾钟","A Silent Fog Bell","铜矿少于九份，雾钟的裂纹一直没人补。","With fewer than nine ore units the fog bell still has a crack.","送铜补钟","Send copper for repairs","雇守雾人","Hire a fog watch"],
  ["领港的新旗杆","The Harbor Standard","领港的旗杆歪向海面，访客看不清旗号。","A territorial flag leans so far seaward that guests cannot read it.","立新杆","Raise a new pole","聘旗语手","Hire a signaler"],
  ["谷仓里的回声","Echoes in the Granary","口粮低于十八份，两地厨师想轮流煮粥。","Below eighteen food units, cooks propose taking turns at the pot.","拨粮入仓","Replenish the granary","代付粥钱","Fund the soup line"],
  ["盟友的药圃","The Allies’ Physic Garden","盟约双方的医师交换药圃名册，发现品种互补。","Allied healers compare gardens and spot gaps in each collection.","交换药苗","Share cuttings","开联合义诊","Fund joint consultations"],
  ["两枚同心章","Twin Medals","关系达到七点，两地学徒要为老师合铸纪念章。","At seven standing, apprentices plan a medal for their teachers.","提供铸料","Supply casting ore","赞助授章礼","Sponsor the ceremony"],
  ["顺流大桌饭","A Table down the Tide","航线畅通，水手邀两岸的守港人共进晚餐。","An open channel brings both harbor watches to a sailors’ dinner.","供整桌食材","Provision the feast","办休养宴","Host a recovery supper"]
];
function envoyDetails(i){
  const [z,e,zh,eng,a,b,c,d]=envoyBook[i],rules=game.villageInfo.envoys;
  const [state,signal,n,qty,fee,ship,local,care]=rules.terms[i];
  const phase=[L("交战","War"),L("休战","Truce"),L("紧张","Tension"),L("和平与结盟","Peace and alliance")][state];
  const cargo=lifeGoods()[n]+" × "+qty,price=fee+L(" 公账金"," shared gold");
  const options=[L(a,b)+" · "+cargo,L(c,d)+" · "+price];
  const gain=[ship,local];
  const terms=options.map((x,j)=>x+L(" · 关系 +"," · Standing +")+gain[j]+L(" · 民心 +"," · Trust +")+(j+1)+(j&&care?L(" · 最多救治 "," · Treat up to ")+care:""));
  return {title:L(z,e),body:L(zh,eng),phase,state,n,fee,qty,care,cargo,price,gain,terms,options};
}
function envoyPage(v,s,box,action,view,parties,line){
  const b=s.missions,rules=game.villageInfo.envoys;
  const offers=b?.active.filter(Boolean)||[];
  const heading=o=>parties[o.pair]+" × "+parties[(o.pair+1)%3]+" · "+harborName(o.zone);
  box.append(btn("← "+L("势力外交","Diplomacy"),()=>view(5),"backDiplomacy"),
    node("h3",L("双边使团","Bilateral missions")+" · "+offers.length),
    line(L("仅管理权限可执行。议题按发布时的局势选定，关系阶段或受援港改变即撤回。交战议题当日有效，其余最多两天。","Manage authority required. Topics follow conditions at posting and lapse when the phase or receiving port changes. Wartime offers last one day, others up to two.")),
    line(L("关系上限 8，民心增至 100 为止。战时关系升至 −2 或更高可立即停战，关系重置为 1，休战八天。","Standing caps at 8 and trust gains stop at 100. Reach −2 in war to end it at standing 1 with an eight-day truce.")));
  if(!offers.length)box.append(line(L("各方每五日检查，开战后每天及停战首日加议。关系和民心已满且无短缺时，仅在港金低于 20 时每二十日检查。","Checks run every five days, daily at war and on the first dawn of a truce. At full trust and standing without shortages, only ports below 20 gold are checked, every 20 days.")));
  for(const o of offers){
    const d=envoyDetails(o.topic),h=rules.sources[o.pair],p=v.ports[o.zone],r=s.era.relations[o.pair];
    const deadline=o.day+(d.state?2:1);
    const card=div("socPanel envoyCard",line(heading(o),d.phase,L("清晨到期 D","Due at dawn D")+deadline),
      node("strong",d.title),node("p",d.body),line(L("关系 ","Standing ")+r.standing,L("民心 ","Trust ")+p.trust,L("港金 ","Port gold ")+p.cash,L("候诊 ","Waiting ")+p.patients,lifeGoods()[d.n]+" × "+p.stock[d.n]));
    for(let j=0;j<2;j++){
      const from=j?L("公账余额 ","Shared balance ")+v.ledger.gold:h==null?L("需双方通航且供港有余量","Both routes and a surplus required"):harborName(h)+" · "+v.ports[h].stock[d.n]+" → "+(v.ports[h].stock[d.n]-d.qty);
      const moved=Math.min(8,r.standing+d.gain[j]),peace=r.war&&moved>=-2;
      const terms=d.options[j]+" · "+from;
      const summary=L("关系 ","Standing ")+r.standing+" → "+(peace?L("1 · 立即停战","1 · End war"):moved)+L(" · 民心 +"," · Trust +")+Math.max(0,Math.min(100-p.trust,j+1))+(j&&d.care?L(" · 救治 "," · Treat ")+Math.min(p.patients,d.care):"");
      const unavailable=j?(v.ledger.gold<d.fee||p.cash>=1000000-d.fee):h==null;
      card.append(action(terms+"\n"+summary,"sendEnvoy",{kind:"negotiate",serial:o.id,source:j?5:h},
        [heading(o),d.title,terms,summary,L("立即执行？","Proceed now?")].join("\n"),unavailable));
    }
    card.append(line(L("供港至少留存 ","Donor must keep ")+lifeGoods()[d.n]+" × "+rules.floor[d.n]));
    box.append(card);
  }
  box.append(node("h3",L("使团回执","Mission receipts")),line(L("已撤回或过期 ","Withdrawn or expired ")+(b?.lapsed||0)));
  for(const a of [...(b?.recent||[])].reverse()){
    const o=a.offer,d=envoyDetails(o.topic),j=+(a.source==null);
    box.append(div("socPanel envoyCard envoyReceipt",line("D"+a.day,heading(o)),node("strong",d.title),
      line(j?d.options[j]:harborName(a.source)+" → "+d.options[j],L("关系 ","Standing ")+a.before+" → "+a.after,
        L("民心 +","Trust +")+a.trust,L("救治 ","Treated ")+a.treated),
      ...(a.peace?[node("b",L("达成八日休战","Eight-day truce agreed"))]:[])));
  }
}
const pupilBook=[
  ["烟囱边的水汽","Steam by the Chimney","厨房的蒸汽会凝成一颗颗水珠。想研究留住鱼香的烟，还是留住热气的水池？","Droplets gather above the stove. Study the smoke that cures fish or the water that stores heat?"],
  ["潮池小苗","Tide Pool Sprouts","同一只篮子里装着海藻和草苗。我该记录潮池的盐分，还是苗圃的光照？","Kelp and seedlings share a basket. Should I chart the salt in tide pools or the light in a nursery?"],
  ["船舷的两道线","Two Marks on the Hull","粮袋和矿石压出的水线不同。我想学着为一种货物绘制安全装载图。","Grain sacks and ore make different waterlines. Which cargo should I learn to chart?"],
  ["送到病房门口","At the Ward Door","家人送粥去病房。我想学着照顾病人，从做软食开始，还是从设计担架开始？","My family brings porridge to the ward. Should I learn to prepare soft food or design a litter?"],
  ["远行人的歇脚处","Rest for a Long Walk","有个旅人走到门口便坐下了。长途跋涉后，需要热饭还是舒缓酸痛的手法？","A traveler sank down at our door. Should I study camp meals or relief for sore muscles?"],
  ["一桌人都笑了","Laughter at the Table","上次筵席让两家人言归于好。我想试着排一场木偶戏，也想学会如何请客。","Our feast brought two families together. Should I learn to host the next meal or stage a puppet show?"],
  ["水轮旁的火星","Sparks by the Waterwheel","我画了两种能转的轮子。一种能带动锯片，另一种给炉子送风。","I drew two wheels. One drives a saw and the other feeds air to a furnace."],
  ["漂流的午饭","Lunch Adrift","小木筏把饭盒送过了水沟。我想知道运一捆木头和运一船粮有什么不同。","My toy raft carried lunch across a ditch. How does a raft of logs differ from a grain ferry?"],
  ["搁浅的模型船","The Stranded Model","模型在沙洲上搁浅。是学着改造船底，还是先把浅滩画上图？","My model ran aground. Should I learn to reshape a hull or map the shallows?"],
  ["屋瓦上的印子","A Mark on the Tile","屋顶漏雨，旧瓦又找不到相同的尺寸。可以学补屋面，也可以学做模具。","Our roof leaks and the old tiles are an odd size. Learn to patch the roof or make a matching die?"],
  ["巷子太窄","The Narrow Alley","旧巷的转角过不了担架。我想改良搬运方式，也想让医生直接上门。","A litter cannot turn the corner. Could I study patient transport or bring medical care to the house?"],
  ["开场前的空座","An Empty Seat Before Curtain","两户人家仍在赌气。我想演一出关于他们的戏，或者请大家吃顿饭。","Two households still quarrel. I could learn to tell their tale on stage or bring them to one table."],
  ["一盆两种绿","Two Greens in a Pot","窗边长出两种嫩芽。陆地的草药和海里的藻，哪一种更怕干旱？","Two shoots sit by the window. Which needs more water, medicinal seedlings or kelp?"],
  ["药箱过河","The Medicine Crossing","山洪冲走了小桥。药箱可以沿岸接力，也能跟木排一起走水路。","Floodwater took the bridge. Study a shore relay for medicines or how to float them with timber?"],
  ["走不完的长坡","The Endless Hill","队伍在山腰停了下来。我要学习恢复脚力，还是研究方便携带的饭菜？","The party rested halfway uphill. Should I study muscle recovery or meals that travel well?"],
  ["留住一池热水","Keeping the Bath Warm","公共浴池一到夜里就变凉。我能学着管理水温，也能学着给屋顶保温。","Our baths cool at night. I could study water temperature or how to insulate the roof."],
  ["候诊室的食单","A Waiting Room Menu","候诊室里有位老人吃不下饭。我想学懂病因，也想学怎么改食单。","An elder in the waiting room has no appetite. Study the ailment or how to adapt a meal?"],
  ["雨后留下的气味","The Scent after Rain","同一种叶子，晾干和蒸过的香味并不相同。想学调香，还是研究蒸馏？","A leaf smells different when dried and steamed. Should I study scent blending or distillation?"],
  ["炉火的两种颜色","Two Colors of Flame","晚餐时我画了红火和蓝火。矿炉和熏鱼棚为什么用不同的火？","At supper I sketched red and blue flames. Why do smelters and fish smokers need different fires?"],
  ["装矿船的吃水","The Ore Boat’s Draft","驳船卸下矿石后高出水面一截。我想学操船，也想研究船体。","The barge rose as it unloaded. I would like to study piloting or hull design."],
  ["山路的三处岔口","Three Forks on the Trail","药驿想找出最近的山路。我能帮忙学绘地图，也能学递送时如何保存药材。","The remedy post needs a shortcut. Study mapping the trail or keeping herbs fresh in transit?"],
  ["香盒的花纹","A Pattern for the Scent Box","家里收到一只空香盒。我想学着刻出相同的花纹，或调回原来的味道。","An empty scent box arrived at home. Learn to reproduce its pattern or restore its fragrance?"],
  ["木纹和斧刃","Grain and Edge","为什么同一把斧头有时会卡住？我想研究刃口的形状，也想学会读木纹。","Why does the same axe sometimes stick? I could study edge shapes or learn to read wood grain."],
  ["屋檐下的铜管","Copper beneath the Eaves","旧铜管接住了雨水。我想用它试做冷凝器，也想给老屋重画排水图。","A copper pipe catches rain. I want to study condensers or draw a better roof drainage plan."]
];
function pupilInfo(i){
  const [z,e,zh,eng]=pupilBook[i];
  const [family,age,other]=game.villageInfo.courses.rules[i];
  const jobs=[L("渔农","Fisher"),L("木匠","Carpenter"),L("药师","Herbalist"),L("矿工","Miner")];
  const track=[i,other];
  const goals=track.map((craft,j)=>jobs[Math.floor(craft/6)]+" → "+tradeLabel(craft)[1]+" · "+(2+j)+L(" 金"," gold"));
  return {title:L(z,e),body:L(zh,eng),track,goals,family:jobs[family],age};
}
function studySummary(b,r){
  const a=b.study,craft=pupilInfo(a.offer.topic).track[a.choice];
  return tradeLabel(craft)[1]+" · "+(a.first?L("首次对口领薪 D","First matching shift D")+a.first[0]+" · "+harborName(a.first[1])+" +"+a.first[2]+L(" 金"," gold"):
    r.child!=null?L("在读","Studying"):b.honors==null?L("未修完","Not completed"):
    r.dead||r.age>=64?L("未曾对口上岗","No matching shift"):L("毕业 · 尚无对口班次","Graduated · No matching shift yet"));
}
function schoolPage(v,c,s,box,action,view,line){
  const b=s.schoolhouse,o=b?.open,teachers=game.villageInfo.courses.faculty;
  const paid=b?.enrolled.reduce((n,[a,b])=>n+a+b,0)||0;
  box.append(btn("← "+L("家庭与往来","Families"),()=>view(2),"backFamily"),
    node("h3",L("学堂来信","School letters")),line(L("已资助 ","Funded ")+paid,L("已毕业 ","Graduated ")+(b?.graduated||0),L("对口领薪 ","Paid in specialty ")+(b?.placed||0)),
    line(L("仅管理权限可资助。学费由公账转入本港。只能选一次，从下一天重新计课。18 岁前不工作。","Manage authority required. Pay this port from shared gold. One choice per student. Lessons restart next dawn. No work before 18.")));
  if(o){
    const i=c.residents.findIndex((r,n)=>censusId(n)===o.person),r=c.residents[i];
    const d=pupilInfo(o.topic),k=o.home,due=o.day+Math.min(2,18-o.age);
    const card=div("socPanel pupilCard",line(harborName(k),L("年龄 ","Age ")+r.age,L("清晨到期 D","Due at dawn D")+due),
      node("strong",d.title),node("p",registryName(o.person)+L("说，"," asks, “")+d.body+L("","”")),
      line(L("当前公账 ","Shared gold ")+v.ledger.gold,L("成年 D","Turns 18 on D")+(o.day+18-o.age),L("最多毕业经验 +","Max graduation XP +")+Math.min(8,18-r.age)));
    d.track.forEach((n,j)=>{
      const p=v.ports[k],shop=s.guild?.find(b=>b.k===k&&b.craft===n);
      const site=tradeLabel(n)[0],teacher=teachers[k][Math.floor(n/6)];
      const status=!shop?L("未建","Unbuilt"):!shop.open?L("暂停","Suspended"):!shop.status?L("在建","Under construction"):L("已开业","Open");
      const label=d.goals[j]+"\n"+site+" · "+status+(!teacher?L(" · 缺教师"," · No teacher"):"");
      card.append(action(label,"fundPupil",{kind:"scholarship",serial:o.serial,choice:j},
        [registryName(o.person),label,L("从公账支付，重置课次且不能改选。成年后不保证上岗。确认？","Spend shared gold and restart lessons? The choice is final. A job is not guaranteed.")].join("\n"),
        !teacher||v.ledger.gold<2+j||p.cash>=1000000-2-j));
    });
    card.append(btn(L("查看家庭与课程","View family and lessons")+" ↗",()=>view(2,i),"visitPupil"));
    box.append(card);
  }else box.append(line(L("等待 6 至 17 岁、未选课的孩子来信。两种课程在本港均须有教师，来信至少相隔三天。","Letters come from ages 6–17 before enrollment. Both paths need local teachers. Letters are at least three days apart.")));
  box.append(line(L("至少上过一课才能毕业，最多获得 8 经验。工坊要有需求和原料，先续聘，再优先考虑本港有 3 经验的对口毕业生。","Graduation needs one lesson and grants up to 8 XP. Shops need demand and supplies. They rehire first, then favor qualified local graduates with 3 XP.")),
    node("h3",L("最近资助 · 在册学生","Recently sponsored · Current records")));
  const records=s.citizens.flatMap((p,i)=>p.book?.study?[{i,b:p.book}]:[]).sort((x,y)=>y.b.study.started-x.b.study.started).slice(0,12);
  for(const {i,b:book} of records){
    const a=book.study,r=c.residents[i],d=pupilInfo(a.offer.topic);
    box.append(div("socPanel pupilCard pupilRecord",node("strong",villagerName(i)+" · "+d.title),
      line("D"+a.started,d.goals[a.choice],L("课次 ","Lessons ")+book.lessons),line(studySummary(book,r)),
      btn(L("查看传记","Biography")+" ↗",()=>view(2,i),"pupilBio"),
      btn(harborName(r.home)+" · "+tradeLabel(d.track[a.choice])[0]+" ↗",async()=>{
        const craft=d.track[a.choice];
        islandView={id:v.id,section:11,index:r.home,tradeGroup:Math.floor(craft/6)};
        await showDeck(10);
        page.querySelector("[data-craft='"+craft+"']")?.scrollIntoView({block:"center"});
      },"pupilShop")));
  }
}
const rangerBook=[
  ["风倒林的嫩枝","Windfall cuttings","风倒的柳树还在冒芽。把枝条埋进粮袋育根，还是留人浇水？","The fallen willows still bud. Root the cuttings in grain sacks or hire a watering crew?"],
  ["药圃里的靴印","Boot prints in the beds","采药人踩坏了新芽。可以架木栈道，也可以限定采叶的分量。","Foragers crushed the shoots. Lay a boardwalk or limit each picking."],
  ["回水湾的鱼卵","Eggs in the eddy","鱼卵粘在浅滩。搭鱼巢能留住幼鱼，守湾人能把水獭引开。","Spawn clings to the shallows. Build nests for fry or lure otters away."],
  ["石缝里的一窝","Pups in the cleft","母狼瘸着腿回了窝。治伤或派人守住产崽的山坡。","A she-wolf limps back to her den. Dress the wound or watch the nursery slope."],
  ["鹿走过的花径","Where the deer crossed","鹿群穿过开花的果丛。铺跳板引一头上船，或把果丛围起来。","Deer cross the flowering shrubs. Ramp one onto a boat or fence the berries."],
  ["獭巢外的空壳","Shells by the holt","獭巢边只剩碎壳。铆一只转运笼，或雇人照看鱼苗。","Only shells remain by the holt. Rivet a travel crate or nurse new fry."],
  ["松脂冒泡时","When the resin boils","日头晒裂了松皮。用铜箍固定树干，或雇人开防火带。","Heat splits the pines. Fit metal braces or cut firebreaks."],
  ["晒蔫的薄荷","Wilting mint","泉眼退到了石壁下。给挑水人发口粮，或雇园丁轮班遮阴。","The spring recedes under the cliff. Feed water carriers or arrange shade shifts."],
  ["鱼鳃上的红点","Scarlet gills","渔网里有病鱼。用药浴救急，或换宽网眼少捕些。","Sick fish turn up in the nets. Treat them in a bath or switch to wider mesh."],
  ["越岭的狼影","Over the ridge","暑气逼得狼群翻山。留下诱饵，或说服猎人少下套。","Heat drives the pack uphill. Lay bait or persuade hunters to set fewer snares."],
  ["鹿挤上沙洲","Crowded sandbar","涨潮时鹿群挤在一起。用粮食引鹿登船，或护住沙洲上的果树。","Deer crowd the bar at high tide. Coax them aboard with grain or protect the fruit trees."],
  ["水獭的晒台","The otter raft","老木排沉了，水獭游进鱼场。造转运筏，或巡守鱼场。","The old raft sank and otters entered the fishery. Build a ferry or patrol the pens."],
  ["老橡树的年轮","Oak rings","林地里尽是老桩。给补种队备粮，或改伐整树为修枝。","Old stumps fill the grove. Feed a planting crew or prune instead of felling."],
  ["山药的地窖","The yam cellar","一场早霜就能毁掉种根。打制分根刀，或租个防霜窖。","One early frost could ruin the roots. Forge dividing knives or rent a frost cellar."],
  ["潮沟里的银光","Silver in the ditch","退潮后鱼群困在沟里。架木槽放鱼，或出钱疏通避难水道。","Fish flash in stranded pools. Build a sluice or fund escape channels."],
  ["失群的幼狼","Stray yearlings","落单的幼狼被荆棘划伤。给它们上药，或雇人拆套。","Thorns scratched the young strays. Treat their cuts or pay to remove snares."],
  ["栗林的鹿角","Antlers in the chestnuts","鹿角把栗树皮磨薄了。搭栏引鹿离岛，或养护附近的果丛。","Antlers strip chestnut bark. Build a transfer pen or tend nearby berry bushes."],
  ["追着鲱鱼跑","After the herring","水獭沿鲱鱼的洄游线聚集。用饵引开一只，或让渔船少下一网。","Otters follow the herring run. Bait one aboard or ask boats to haul less."],
  ["结冰的树洞","Frozen hollows","冰撑开了树洞。给树干敷药，或雇护林人培土。","Ice splits the hollow trunks. Apply salve or bank soil around their roots."],
  ["雪下的药畦","Beds under snow","雪埋住了药苗。搭暖棚催芽，或改采冻土外的枝叶。","Snow buries the seedlings. Build a glasshouse or pick only exposed leaves."],
  ["冰面下的气泡","Bubbles under ice","冰层封住了鱼塘。打凿冰钎开孔，或雇人照料活水塘。","Ice seals the pond. Forge punches to open air holes or tend running pools."],
  ["雪原上的足印","Tracks in the snow","狼群找不到猎物。送去越冬粮，或雇人维护迁徙通道。","Wolves find little prey. Deliver winter rations or maintain a migration trail."],
  ["瘸腿的领鹿","A limping stag","领鹿带着伤挤到林边。先治伤再移送，或请采果人留些口粮。","A wounded stag leads the herd to the woods. Treat and move him or leave more fruit."],
  ["最后一片浮冰","The last ice floe","水獭挤在最后一块浮冰上。放下木箱接走一只，或加固越冬鱼塘。","Otters crowd the last floe. Lower a crate to move one or reinforce the winter ponds."]
];
function careTerm(index,mode){
  return habitatNames()[index]+" · "+[
    L("每日恢复额外 8 点","Recover 8 extra points per dawn"),
    L("每次采集或狩猎只损失 1 点","Lose only 1 point per harvest or hunt"),
    L("免受自然灾害损失","No loss to natural disasters"),
    L("动物取食不扣存量","No grazing losses")
  ][mode];
}
function rangerInfo(i){
  const [z,e,zh,eng]=rangerBook[i],title=L(z,e),body=L(zh,eng);
  const [season,kind,limit,item,qty,gain,fee,resource,days,mode]=game.villageInfo.rangers[i];
  const name=[...habitatNames(),L("鹿","Deer"),L("水獭","Otters")][kind],unit=kind<5?"%":"";
  const condition=seasonName(season)+" · "+name+(kind<5?" ≤ ":" ≥ ")+limit+unit;
  const cost=lifeGoods()[item]+" −"+qty;
  const local=kind<5?name+L("恢复至多 "," up to +")+gain:L("移送 ","Transfer ")+name+" ×"+gain;
  const care=careTerm(resource,mode)+" · "+days+L(" 天"," days");
  const pay=L("公账付给本港 ","Fund pays port ")+fee+L(" 金"," gold");
  return {title,body,kind,name,unit,condition,local,care,pay,item,qty,gain,fee,cost,days,resource};
}
function rangerPage(v,s,box,action,view,line){
  const book=s.rangers,o=book?.open,areas=v.living.habitats;
  const heading=r=>line("D"+r.day,harborName(r.home),seasonName(Math.floor(r.topic/6)));
  box.append(node("h3",L("荒野巡护","Wildlife patrol")+" · "+L("公账 ","Fund ")+v.ledger.gold),line(L("每隔至少三天按物候选一份报告。下个清晨撤回，处理需要管理权限。","At most one seasonal report every three days. Act as manager before the next dawn.")));
  if(o){
    const d=rangerInfo(o.topic),k=o.home,h=areas[k],have=v.ports[k].stock[d.item],keep=[18,5,5,4][d.item];
    const target=o.dest==null?null:areas[o.dest],count=a=>d.kind===5?a.deer:a.otters;
    const current=target?count(h):h.stock[d.kind];
    const effect=target?d.local+" → "+harborName(o.dest)+" ("+count(target)+" → "+(count(target)+d.gain)+")":
      d.name+" "+current+"% → "+Math.min(100,current+d.gain)+"%";
    const stock=d.cost+L(" · 现有 "," · Stock ")+have+L(" · 至少保留 "," · Keep ")+keep;
    const risk=target?count(target)+d.gain>(d.kind===5?16:12)||current!==o.reading:current===100;
    const card=div("socPanel rangerCard",heading(o),node("strong",d.title),node("p",d.body),
      line(d.condition,L("晨报 ","Dawn ")+o.reading+d.unit,L("截止 D","Due D")+(o.day+1)));
    const methods=[effect+"\n"+stock,d.care+"\n"+d.pay];
    methods.forEach((text,choice)=>card.append(action(text,"choosePatrol",{kind:"tend",serial:o.id,choice},
      harborName(k)+" · "+d.title+"\n"+text,choice?v.ledger.gold<d.fee||v.ports[k].cash>=1000000-d.fee:have<d.qty+keep||risk)));
    box.append(card);
  }else box.append(line(L("今日没有待办报告。","No reports waiting today.")));
  for(const [k,h] of areas.entries())h.care?.forEach((x,n)=>{
    if(x)box.append(div("patrolStatus",line(harborName(k),careTerm(n,x[0]),(x[1]-game.tick)+L(" 步"," ticks"))));
  });
  box.append(btn(L("港口预警","Harbor warnings")+" ↗",()=>view(15),"openWarnings"),
    node("h3",L("最近处置","Recent actions")+" · "+(book?.settled.flat().reduce((a,b)=>a+b,0)||0)+"/"+(book?.serial||0)));
  for(const x of [...(book?.recent||[])].reverse()){
    const r=x.report,d=rangerInfo(r.topic);
    const result=x.choice?d.care:d.name+" "+x.before+d.unit+" → "+x.after+d.unit+(r.dest==null?"":" · "+harborName(r.dest)+" "+(x.target-d.gain)+" → "+x.target);
    box.append(div("socPanel rangerCard",heading(r),node("strong",d.title),line(x.choice?d.pay:d.cost),node("p",result)));
  }
}
const signalBook=[
  ["镜礁合拢","Closing mirror reef","巨蟹把反光的礁片扣在腹前。","The crab locks mirrored plates over its belly."],
  ["钳下暗流","Claw undertow","巨钳先搅沙，再横扫站不稳的前锋。","A claw stirs sand, then sweeps the unsteady front line."],
  ["蜕壳回生","Second shell","旧甲剥落，新甲正从裂隙下长出。","Fresh shell grows under the seams of a peeling carapace."],
  ["流沙陷足","Sinking sand","沙地向蟹足下沉，每走一步都得拔腿。","Sand sinks around the crab. Every step costs another tug."],
  ["珊瑚堡垒","Coral citadel","两排珊瑚升起，巨蟹准备撞破围墙。","Two coral walls rise. The crab draws back to ram through."],
  ["翼尖闪络","Wingtip arc","电弧沿着鳐翼跳向湿透的甲板。","Arcs leap from the ray's wings to the soaked deck."],
  ["雷柱落海","Thunder column","三道细雷汇成一道，直指队伍中心。","Three forks converge over the center of the party."],
  ["逆风悬翼","Upwind stall","鳐鱼迎风悬停，把众人拖入风眼。","The ray hangs in a headwind, pulling the crew into the eye."],
  ["雨帘蓄电","Rain collector","雨水在鳐背聚成发亮的电池。","Rain pools in bright cells along the ray's spine."],
  ["双重风眼","Twin vortices","两道旋风夹住了唯一的退路。","Opposing funnels close over the only escape route."],
  ["铸铁闸门","Cast iron gate","巨像双臂合拢，露出一道窄缝。","The colossus folds both arms, leaving one narrow seam."],
  ["熔铆飞溅","Molten rivets","赤红铆钉将松动的甲板重新钉牢。","Red-hot rivets hammer loose plates back into place."],
  ["山腹回锤","Returning hammer","石壁回响，抡出的铁锤带着碎石折返。","A hammer ricochets off the cliff in a spray of shale."],
  ["磁石拖网","Magnetic net","武器被矿脉吸住，双手越来越沉。","The vein draws steel toward it. Every blade grows heavy."],
  ["重燃锻炉","Rekindled forge","胸腔里的炉火亮起，断裂的齿轮正在接合。","Fire lights the iron chest. Fractured gears begin to fuse."],
  ["根须汲泉","Thirsting roots","树王的根贴地爬向泉眼，绊住每一双脚。","Roots trip the party as they race for the spring."],
  ["花粉倒灌","Pollen surge","花苞一齐转向归巢的蜂群。","Every blossom turns into a swarm of returning bees."],
  ["结茧藤索","Silken snare","藤索层层缠紧，枝条外又生出新芽。","Vines tighten in layers and new shoots burst through."],
  ["倒刺齐发","Barbed volley","树冠收紧，累累荆刺蓄势待发。","The crown contracts, drawing back a hundred barbs."],
  ["千芽再生","A thousand buds","整片林地的绿意从脚下涌向树心。","Sap from the entire grove rushes to the heartwood."],
  ["逐月摆尾","Moon chase","蛇尾抽在月影上，浪头追着队伍转向。","A tail splits the moon's reflection. Waves turn after the party."],
  ["银鳞折光","Silver refraction","鳞片把月光收束在受伤的蛇腹。","Silver scales focus moonlight on a wounded flank."],
  ["吞星涡流","Starless whirlpool","星光从水面消失，巨蛇在水下张开巨口。","Starlight vanishes as the serpent opens its jaws below."],
  ["盘潮束缚","Coiled tide","蛇身卷成潮轮，把队伍困在水心。","The serpent winds a ring of tide around the party."],
  ["弦月断浪","Crescent breaker","巨蛇借弯月蓄力，鳞片竖成一道浪刃。","The serpent arches like a crescent, scales rising into a blade of surf."]
];
const giantNames=()=>[L("礁甲巨蟹","Reef crab"),L("风暴鳐","Storm ray"),L("铁脊巨像","Iron colossus"),L("荆棘树王","Briar king"),L("月潮巨蛇","Moon serpent")];
const reactionNames=()=>[L("随战术","Use stance"),L("抢攻","Break"),L("掩护","Cover")];
function moveInfo(i){
  const [z,e,a,b]=signalBook[i],title=L(z,e),body=L(a,b);
  const [round,armor,hit,drain,recover,bonus,exposure,guard,fatigue]=game.villageInfo.maneuvers[i];
  const boss=giantNames()[Math.floor(i/5)],turn=L("第 ","Round ")+round+L(" 轮","");
  const detail=(strike,resist,risk,tired,heal)=>[
    strike?L("攻击 +","Strike +")+strike:"",
    resist?L("敌护甲 +","Armor +")+resist:"",
    risk?(risk>0?L("受伤 +","Harm +"):L("受伤 −","Harm −"))+Math.abs(risk):"",
    tired?L("体力 −","Energy −")+tired:"",
    heal?L("敌回复 +","Foe heals ")+heal:""
  ].filter(Boolean).join(" · ");
  const paths=[detail(Math.floor(bonus/2),armor,hit,drain,recover),detail(bonus,0,exposure,0,0),detail(0,armor,-guard,fatigue,recover)];
  return {title,body,boss,turn,round,paths};
}
function showSignals(q,box,line,action){
  const b=q.signals,o=b?.active,policy=b?.policy||0,p=q.party,names=reactionNames();
  const response=[0,2,1][q.stance];
  const actual=[L("均衡","Balanced"),...names.slice(1)];
  const controls=d=>{
    const chosen=o?o.choice:policy;
    const list=div("signalButtons");
    names.forEach((name,choice)=>{
      const r=choice||response;
      const text=name+(choice?"":" · "+actual[r])+(d?"\n"+d.paths[r]:"");
      const confirmText=(o?d.boss+" · "+d.title:L("今后遇到首领时","In future boss fights"))+"\n"+text;
      const button=action((choice===chosen?"✓ ":"")+text,"setCounter",{kind:"counter",choice,serial:o?.id||0,expected:chosen},confirmText,choice===chosen);
      button.dataset.chosen=String(chosen===choice);
      list.append(button);
    });
    return list;
  };
  if(o){
    const d=moveInfo(o.topic);
    box.append(div("socPanel bossTell",line(d.boss,L("当前轮数 ","Round ")+p.round+" / "+d.round),
      node("strong",d.title+" · "+d.turn),node("p",d.body),controls(d),
      line(L("仅本场。抢攻消除变招护甲和回血，掩护减少反击。受伤和体力按每人计，首领存活才反击。","This fight only. Break cancels special armor and healing. Cover cuts the counter. Harm and energy are per ally if the boss survives."))));
  }else if(!p){
    box.append(div("socPanel signalPlan",node("strong",L("首领变招 · 出发前安排","Boss tactics · Standing order")),
      line(L("随战术会按均衡、守护、强攻分别使用均衡、掩护、抢攻。出发后仍可暂停调整本场指令。","Use stance maps Balanced to balanced, Guard to cover and Assault to break. Pause before the marked round to override it.")),controls(null)));
  }
  if(b?.recent.length){
    const history=node("details","");history.className="signalHistory";
    const rows=[...b.recent].reverse();
    history.append(node("summary",L("变招战报","Special moves")+" · "+moveInfo(rows[0].topic).title+" · "+actual[rows[0].choice]));
    for(const x of rows){
      const d=moveInfo(x.topic);
      history.append(div("socPanel signalRow",line("D"+x.day,d.boss,d.turn),node("strong",d.title+" · "+actual[x.choice]),
        line(L("造成伤害 ","Damage dealt ")+x.damage,L("全队受伤 ","Party harm ")+x.harm,L("额外体力消耗 ","Extra energy spent ")+x.drain,L("敌额外回复 ","Extra recovery ")+x.healed)));
    }
    box.append(history);
  }
}
const echoBook=[
  ["第四只空碗","The Fourth Bowl","桐伯留下你们借粮时用的碗。今天来了第四个没带钱的孩子，他悄悄把碗放上柜台。","Tong saved the bowls from your first meal. A fourth penniless child has arrived. He quietly sets one on the counter."],
  ["一人高的货垛","A Stack Too High","那夜卸下的木箱成了新学徒的练习场。最上面一只摇摇欲坠，缺一架踏梯。","Apprentices practise on the crates you unloaded. The top crate wobbles. They need a step stool."],
  ["绿太阳药袋","A Green Sun Pouch","当年那句承诺被孩子画在药袋上。林医师想装一袋同样的药，送给新来的病友。","The child drew your promise on a medicine pouch. Dr Lin would like to fill another for a new patient."],
  ["跑腿人的早饭","Breakfast for Runners","替领队传信的几家人还在轮流跑腿。最早出门的那一户，已经三天没吃上热饭。","The families you recruited still take turns carrying messages. The first shift has missed three hot breakfasts."],
  ["补丁底下的潮线","Under the Patch","渔船那块补板下渗出盐花。阿汐要换一排铆钉，或重新削一块贴合船腹的木料。","Salt blooms under the patch on the skiff. Xi can replace the rivets or shape a new plank to fit the hull."],
  ["仓鼠的捷径","A Shortcut for Mice","中转仓的粮袋漏出一道细线。堵上墙脚的小洞，或先补足今天要发的份额。","A trail of grain leads out of the depot. Plug the gap under the wall or make up today’s ration."],
  ["钟影歪了半寸","A Crooked Shadow","澄把那幅拓片铺在桌上，钟影歪了半寸。她想钉平旧纸，再对一次遗迹里的刻痕。","Cheng spreads out your rubbing. The shadow is a finger off. A mounting board or a fresh look at the ruins could settle it."],
  ["赶船人的晚餐","Last Ferry Supper","你们那次赶上了交货船。替你们多撑一篙的摆渡人，现在专门给误船的人留饭。","You made the delivery. The ferryman who waited for you now keeps supper warm for those who miss the boat."],
  ["狼径边的果篓","Baskets on the Wolf Trail","引路的干粮招来一群饿鸟。护林人打算把食物移到山道另一侧，免得鸟群暴露幼崽。","Birds found the bait you laid. The ranger wants food across the ridge to draw them away from the pups."],
  ["护卫的夹板","A Guard’s Splint","受雇守林的护卫摔伤手腕。他只想快点拆掉这副歪夹板，回家抱一抱女儿。","A guard you hired broke his wrist. He longs to trade the crooked splint for a chance to hold his daughter."],
  ["账清后的铜秤","An Honest Scale","旧账已清，桐伯终于拆开那台年久失准的秤。新秤砣还差一小块铜。","With your account settled, Tong dares to open the faulty scales. The new weight needs a little copper."],
  ["担保人的木匣","The Guarantor’s Box","借铜的凭据被海雾泡软。担保人想换只干燥的箱子，或铸块不会褪色的铜牌。","Mist has soaked the note for the copper loan. The guarantor wants a dry box or a metal token that will last."],
  ["药船的空抽屉","The Empty Drawer","第一艘快船带来的药用完了。护士还留着原先的空抽屉，等你带回同一种药草。","The medicine that sailed first has run out. A nurse has kept its drawer empty for the same herb."],
  ["灯芯的铜座","A Socket for the Wick","先到的灯芯照亮了风暴夜。守灯人卸下烧弯的底座，想铸一只备用。","The wick that arrived first lit the storm night. The keeper shows you the warped socket and asks for a spare."],
  ["圆桌上的鱼汤","Chowder for the Table","当夜争过船位的人又坐到一起。这回他们说好，谁也不能空着肚子谈条件。","Those who argued over the boat meet again. This time they agree that nobody should bargain on an empty stomach."],
  ["第二条船的桨","The Other Oar","双船分运后，老渔船只剩一支桨。阿汐想补好它，或请人替船主赶一次鱼汛。","After the split run the skiff has one oar left. Xi needs wood or someone to fish in its place."],
  ["瓶中名单的背面","Beneath the Names","搜救时捡到的纸干透了，背面浮出一幅石阶图。给搜索队带口粮，或亲自去看看。","The recovered list dried to reveal a sketch of stone steps. Feed the searchers or follow the steps yourself."],
  ["避难所的窗台","The Shelter Sill","留下来的病人把窗台改成小药架。最下层空着，孩子们想放几罐止咳的果浆。","Those who stayed turned the sill into a dispensary. The children want cough syrup made with fruit for the empty shelf."],
  ["货单上多的一行","One More Line","那批材料的货单末尾，有人添了一行小字。「下次请给矿工留两根支柱。」","Someone pencilled a line below the materials you took. “Please save two pit props for the miners next time.”"],
  ["接驳船的饭铃","Dinner Bell at the Pier","你接回的商船如今夜夜靠岸。一听到饭铃，夜班伙计就跑向空荡荡的灶台。","Ever since you led the traders in, ships call nightly. The bell sends the night shift running to an empty stove."],
  ["第一名护生","First on the Roster","第一位结业的护理员要独自上岛。她的药箱还缺一个隔层，干叶与湿根混在一起。","Your first nursing graduate leaves alone. Her case needs a divider to keep the dry leaves apart from wet roots."],
  ["药圃里的酸果","Sour Fruit in the Beds","扩建的药圃结出一片酸果。林医师得先把果子收净，才能腾出地种下一茬药。","Sour fruit covers the new beds. Dr Lin must clear the crop before planting the next round of medicine."],
  ["甲板的吃水线","A Loaded Waterline","重建的小船载足人时偏向左侧。船匠打算加压舱铜，或用满筐渔获试一试配重。","The rebuilt boat lists to port when full. The shipwright can fit copper ballast or test the load with a catch."],
  ["拆船留下的钉眼","Old Nail Holes","拆来的甲板把粮仓垫高了，雨水却顺着钉眼往里钻。仓管想再铺一层新板。","The salvaged deck raised the granary floor. Rain seeps through old nail holes. The warden wants a second layer."],
  ["同行人的午歇","An Escort’s Lunch","上次并肩护送的两人把午歇让给了伤员。他们约好下趟带上干粮和草药。","The pair on your escort gave their lunch break to an injured passenger. They plan to carry food and herbs next time."],
  ["另签的工伤条款","Fine Print at the Mine","另签的商单没写清运矿受伤算谁的。工匠请你带药来，或下矿看看那处弯道。","Your separate contract says nothing about injuries hauling ore. Bring medicine or inspect the bend inside the mine."],
  ["斧柄上的血迹","Blood on the Handle","护送回来的木料里夹着一把染血的斧子。有人还在用裂开的斧柄，需要包扎和替换木。","A bloodied axe came back with the convoy. Someone still swings a split handle. Bring dressings or cut a replacement."],
  ["山洞外的守夜人","Watch by the Den","保住的狼穴附近出现陌生脚印。守夜人需要口粮，也想知道遗迹的地道是否通向这里。","Strange prints circle the protected den. Feed the watch or see if a passage from the ruins opens here."],
  ["暗礁上的浮铃","A Bell on the Reef","公布暗礁后，盲眼的老船长问能否装一只铜铃。先捞出缠在浮标上的旧网也好。","After the warning went out, a blind skipper asked for a bell. Even clearing old nets from the buoy would help."],
  ["探灯照不到的角落","A Lantern Blind Spot","上一次探测漏掉了石阶深处的阴影。澄需要搭个小台子，或请你再走一遍遗迹。","The survey missed a shadow deep in the stairwell. Cheng needs a platform or another walk through the ruins."],
  ["账册里的第七筐","The Seventh Basket","赎出的六筐铜都有签名。第七只空筐是矿工的饭篮，没人记得把它送下井。","Each of the six redeemed copper baskets is signed. The seventh is an empty lunch basket that never went below."],
  ["废件上的绿锈","Green on the Scrap","清理废件的工人被锈刺扎破手指。小满想备好一盆洗伤口的药汤。","A worker sorting the salvage pricked a finger on a rusty barb. The clinic needs a basin of herbal wash."],
  ["回家路上的晕船贴","Homeward Remedy","返乡的人把空床让给下一家。新来的小孩怕晕船，家属想给他备些吃的和药贴。","A family going home gave up its bunks. The next child fears seasickness. His kin ask for a snack or a herbal patch."],
  ["星图下的石凳","Seats Under the Stars","航海课越办越热闹，学生只能站着听。送些木头做长凳，或找找旧观星台的座位。","Your navigation class now has standing room only. Bring wood for benches or find seats at the old observatory."],
  ["果林里的禁猎牌","An Orchard Truce","狼群离去后，孩子们在禁猎牌下捡果子。护林人想趁果熟先摘净外围，免得狼再回来。","Children gather fruit below the hunting ban. Clear the outer trees or feed the families before the pack returns."],
  ["门外那道抓痕","Claws Outside the Gate","大门守住了，石墙背后却传来幼兽的叫声。备些伤药，或穿过遗迹找另一扇门。","The gate held. A cub cries behind the wall. Bring salve or search the ruins for another entrance."],
  ["救援船的矮栏杆","A Rail for Small Hands","扩建后第一批上船的小乘客够不着栏杆。阿汐在甲板下方画了一道新的墨线。","The smallest passengers on the new rescue boat cannot reach the rail. Xi marks a second line lower down."],
  ["第五座灯的回声","The Fifth Lamp Hums","联修的五座灯里，只有第五座在起风时嗡嗡响。新铜箍能把松动的灯罩固定住。","Only the fifth of the repaired lamps hums in the wind. A copper band could steady its loose hood."],
  ["潮湿的巡诊箱","The Damp Case","轮班船靠岸才发现，底层药包全湿了。下一班医师已在岸上等着接箱。","The visiting doctors find the bottom packets soaked. The next shift waits on shore for a dry supply."],
  ["候诊者的陪护席","Beside the Waiting Room","重伤者集中救治后，家人们挤满走廊。分一锅粥，或给坐了一宿的人采些舒筋草。","Families crowd the corridor after the transfer of critical patients. Cook porridge or gather herbs for aching backs."],
  ["第四条潮线","The Fourth Tide Mark","复测的水线被浪磨平。澄想换上木尺，趁下一轮退潮到祭坛比对刻度。","Waves erased the line from your second reading. Cheng needs a wooden gauge or eyes at the altar at low tide."],
  ["买图人的沉锤","The Buyer’s Plummet","买图的渔人说，标出的深水区竟能摸到底。借他一枚铜坠，或抛两次鱼线核实。","A fisher who bought your chart touched bottom in deep water. Lend a copper weight or test it with two casts."],
  ["盟约下的第一锅粥","The Treaty Kitchen","互助条约让两岸的救援队坐到同一张桌旁。锅里还缺一把米，或一条新鲜的鱼。","The treaty has brought both rescue crews to one table. The cook could use rice or fresh fish for the pot."],
  ["远洋船底的藤壶","Barnacles on the Fleet","新船队第一次返港，船底全是藤壶。造把铜刮刀，或出海钓鱼替清理船底的人顶班。","The fleet returns crusted with barnacles. Supply a copper scraper or take a fishing shift for the cleaners."],
  ["罗盘指向的药圃","The Compass Garden","新领队循着旧罗盘找到一座荒废的药圃。学徒想带些药苗回去，顺便认一认石碑。","The guide’s inherited compass led to a deserted garden. Send herbs for the pupils or help read its stone tablet."],
  ["师傅的绳架","The Apprentice’s Reel","接过笔记的工匠在教孩子们收救援索。绳架缺一根铜轴，两块硬木也能替代。","The artisan who took the notebook teaches children to wind the rescue line. The reel needs a metal axle or hardwood."],
  ["闸门的第三颗销","A Third Gate Pin","关上的水闸经住了大潮。工匠发现两枚销钉受力不匀，想再补一枚。","The closed gate survived high water. Its two pins bear unequal loads. A third pin should even them out."],
  ["断航后的晚市","Market After the Breach","拆闸后东南航线停了，晚市上再没见过鱼。摊主请你从岸边带些吃的回来。","With the southeast passage shut after the breach, fish vanished from the evening market. Bring food from shore."],
  ["守灯人的交班椅","The Keeper’s Chair","选择守灯后，老守夜人终于肯交班了。新来的小伙子想给他做把能看海的摇椅。","Since you chose to keep the lights, the old watchman is ready to retire. His successor wants to build him a chair facing the sea."],
  ["盟约港的小印章","A Stamp for Each Port","盟约港的孩子们用果汁在药箱上按手印。每到一岛添一个，五个印子就是一次团聚。","Children at the allied port stamp medicine crates with fruit juice. Five prints, one per island, mark a reunion."],
  ["下一张空白海图","Another Blank Chart","再出发前，澄把一张白纸塞进你的行囊。她说，带足口粮，从上次没走完的台阶开始。","Before you set sail again, Cheng slips a blank sheet into your pack. “Take food. Begin at the steps we never finished.”"]
];
const stationName=n=>[L("引航灯列","Beacon chain"),L("巡岛医站","Relief clinic"),L("斥候补给点","Scout lodge")][n];
function stationGoal(v){
  const b=v.living.network,sites=b?.sites||[],n=sites.filter(x=>x?.opened!=null).length;
  return b?.heir!=null?L("留给下一季 · ","Next season · ")+harborName(b.heir)+" · "+stationName(sites[b.heir].kind):
    n<3?L("建成三座设施 ","Open three sites ")+n+"/3":L("选一处已服务的设施传承","Pass on a site that has served");
}
function nextChapter(v){
  const visit=v.living.echoes?.entries.at(-1),active=visit?.status<=1;
  const title=active?echoInfo(visit.topic).title:!visit?L("明晨收到第一封信","First letter tomorrow"):
    v.living.echoes.entries.length<24?L("明晨收到下一封信","Next letter tomorrow"):L("回看本季信件","Review your letters");
  page.append(div("afterChapter",node("b",L("留下来，还能做什么？","Stay for another tide")),
    btn(title+" ↗",()=>openCouncil(v,23),"readAfter"),btn(stationGoal(v)+" ↗",()=>openCouncil(v,24),"planAfter")));
}
function stationArt(n){
  const c=node("canvas","");c.width=48;c.height=36;c.className="stationArt";
  c.setAttribute("aria-hidden","true");
  const ctx=c.getContext("2d"),p=(x,y,w,h,c)=>rect(ctx,x,y,w,h,c);
  const dark="#20263d",tile=["#db6544","#4bc1ad","#9476d7"][n],cream="#ffdda3",sun="#ffd459";
  ["#283653","#48567b","#a16271","#fb9959"].forEach((col,i)=>p(0,i*6,48,6,col));
  for(const [x,y] of [[4,6],[40,8],[8,12],[31,3]])p(x,y,1,1,cream);
  p(0,24,48,12,"#24647a");
  for(let i=0;i<8;i++)p(i*17%41,25+(i*3)%10,6,1,i%2?"#57b8ba":"#204863");
  p(5,27,38,3,dark);p(8,26,32,2,"#b97850");
  for(const x of [10,34])p(x,30,3,4,dark);
  if(n===0){
    for(let i=0;i<7;i++){p(0,6+i,21,1,i===3?cream:"#efae51");p(i*2,6,2,1,dark);p(i*2,12,2,1,dark)}
    p(17,6,13,21,dark);p(19,7,9,5,sun);p(21,7,4,5,"#fffdcd");
    for(let j=0;j<6;j++)p(16+j,5-j,15-2*j,1,tile);
    p(15,13,17,2,dark);p(19,15,9,11,cream);p(19,19,9,3,tile);p(22,23,3,4,dark);
  }else{
    p(11,14,26,13,dark);p(12,15,23,10,cream);
    for(let j=0;j<9;j++)p(8+j,15-j,32-2*j,1,j===0?dark:tile);
    p(21,18,6,9,dark);p(14,18,4,4,"#2e6f77");p(30,18,4,4,"#2e6f77");
    if(n===1){
      p(23,6,2,8,cream);p(19,8,4,2,"#a8ffaf");p(25,10,4,2,"#a8ffaf");
      p(20,10,3,1,"#a8ffaf");p(25,8,3,1,"#a8ffaf");
    }else{
      p(34,2,1,17,dark);p(35,2,9,4,sun);p(35,6,5,1,tile);
      for(const x of [4,36]){p(x,20,8,7,dark);p(x+1,21,6,5,"#cc793e");p(x+3,21,1,5,cream)}
    }
  }
  return c;
}
function stationPage(v,box,action,line){
  const b=v.living.network,{costs,extra}=game.villageInfo.stationPlans,sites=b?.sites||[];
  const waiting=sites.findIndex(x=>x&&x.opened==null),open=sites.filter(x=>x?.opened!=null).length;
  const notes=[
    L("开往本港的旅人商队每个海格少等一步。","Personal convoys bound here wait one step less per sea tile."),
    L("每晨最多用 1 药，优先救治候诊最多的通航港。最多治 2 人、健康 +4。至少留 6 药。","Use up to 1 herb at dawn to help the longest queue at an open port. Treat up to 2 and restore up to 4 health. Keep 6 herbs."),
    L("远征队休整时，每晨可用 1 粮换本岛首领情报 +1，上限 3。至少留 18 粮。","With no raid underway, spend 1 grain at dawn for 1 boss intel here, up to 3. Keep 18 grain.")];
  const ended=v.ending!=null;
  box.append(node("h3",L("五港接力","Port legacy")+" · "+open+"/5"),line(stationGoal(v)),
    line(ended?endings[v.ending][+en]+L(" 资助 "," sponsors ")+stationName(v.ending)+L("，每处少付 "," · Save ")+extra+L(" 金"," gold per site"):L("本季结局后可开工。","Start new work after this season’s ending.")),
    line(L("每港一处，本季不可改建。全岛共用一支施工队。至少留 5 木 4 铜。停航时停工停用。","One permanent site per port this season. One shared crew. Keep 5 wood and 4 ore. Closed routes suspend work and service.")),
    line(L("完工时信任最多 +3。建成三处后可选一处有服务记录的设施带到下一季，服务计数清零。","Gain up to 3 trust on opening. After three open, pass on one used site. Its service count resets next season.")));
  if(waiting>=0)box.append(line(L("正在施工 · ","Building · ")+harborName(waiting)));
  const tag={kind:"station",revision:b?.revision||0};
  v.ports.forEach((p,k)=>{
    const site=sites[k],card=div("socPanel stationPort",node("strong",harborName(k)+(p.route?"":L(" · 停航"," · Closed"))),
      line(L("木 ","Wood ")+p.stock[1],L("铜 ","Ore ")+p.stock[3],L("公账 ","Fund ")+v.ledger.gold));
    card.dataset.port=k;
    const kinds=site?[site.kind]:ended?[v.ending,(v.ending+1)%3,(v.ending+2)%3]:[];
    for(const n of kinds){
      const [w,o,base,days]=costs[n],gold=base+(v.ending===n?0:extra);
      const header=stationName(n),row=div("stationChoice",stationArt(n),div("stationDetails",node("b",header),line(notes[n])));
      const text=row.lastChild;
      if(!site){
        const label=L("开工 · ","Build · ")+w+L(" 木 "," wood ")+o+L(" 铜 "," ore ")+gold+L(" 金 · "," gold · ")+days+L(" 个清晨"," dawns");
        const refused=!p.route||waiting>=0||p.stock[1]<w+5||p.stock[3]<o+4||v.ledger.gold<gold;
        const build=action(label,"startStation",{...tag,port:k,kind_id:n},harborName(k)+" · "+header+"\n"+label+"\n"+L("本季不可改建，确认开工？","Fixed for this season. Start work?"),refused);
        build.dataset.kind=n;
        text.append(build);
        if(refused){
          const missing=[w+5-p.stock[1],o+4-p.stock[3],gold-v.ledger.gold].map((m,i)=>m>0?m+" "+[L("木","wood"),L("铜","ore"),L("金","gold")][i]:"").filter(Boolean);
          text.append(line(!p.route?L("等待复航","Waiting for route"):waiting>=0?L("施工队忙碌","Crew busy"):L("还缺 ","Need ")+missing.join(" · ")));
        }
      }else if(site.opened==null){
        text.append(line(L("施工 ","Construction ")+site.work+" / "+days));
      }else{
        const count=[L("省去等待步数 ","Wait steps saved ")+site.amount,
          L("治疗人数 ","Treated ")+site.amount+L(" · 健康恢复 "," · Health restored ")+site.health,
          L("提供情报 ","Intel supplied ")+site.amount][n];
        text.append(line(site.inherited?L("上季传入","Inherited"):L("已启用","Open"),count));
        if(n===1)text.append(line(L("本港药 ","Local herbs ")+p.stock[2],L("累计耗药 ","Herbs spent ")+site.uses));
        if(n===2)text.append(line(L("本港粮 ","Local grain ")+p.stock[0],L("当前情报 ","Current intel ")+v.living.villages.society.era.quest.scouting[k]+"/3"));
        if(site.last!=null)text.append(line(L("最近服务 D","Last service D")+(1+Math.floor(site.last/360))));
        if(b.heir===k)text.append(node("b",L("已选定传承","Selected for next season")));
        else if(ended)text.append(action(L("留给下一季","Pass on"),"keepStation",{...tag,port:k,kind_id:3},
          L("仅传承这一处设施，确认选择 ","Keep only this site for next season? ")+harborName(k),open<3||!site.uses));
      }
      card.append(row);
    }
    box.append(card);
  });
}
function echoInfo(i){
  const [event,c,k,who,item,qty,task,count,trust]=game.villageInfo.echoes.rules[i];
  const [z,e,a,b]=echoBook[i],[chapter,,...choices]=story(event);
  const job=[L("采果","Gather fruit"),L("伐木","Cut wood"),L("采药","Gather herbs"),L("采矿","Mine"),L("钓鱼","Fish"),L("探险","Explore ruins")][task];
  return {title:L(z,e),body:L(a,b),k,item,qty,count,who,
    origin:"#"+event+" "+chapter+" › "+choices[c].split(" · ")[0],
    supply:lifeGoods()[item]+" ×"+qty+" → "+harborName(k),
    work:travelerName(who)+" · "+job+" ×"+count+" · "+harborName(k),
    site:["food","wood","herb","ore","fish","ruin"][task],
    reward:L("经验 +1 · 信任至多 +","XP +1 · Trust up to +")+trust};
}
function echoDue(x){
  return L("截止清晨 D","Due at dawn D")+(1+x.started/360+game.villageInfo.echoes.days);
}
function echoPage(v,box,action,line){
  const list=v.living.echoes?.entries||[],x=list.at(-1),info=game.villageInfo.echoes;
  const status=[L("等候答复","Open"),L("已应邀","In progress"),L("已调货","Shipped"),L("已赴约","Fulfilled"),L("已过期","Expired"),L("已谢绝","Declined")];
  box.append(node("h3",L("旧日邀约","After the voyage")+" · "+list.length+" / 24"),
    line(L("结局后按日志顺序来信，每封保留六天。答复需要管理权限。","After the ending, letters follow your journal in order. Managers have six days to answer each.")));
  if(x?.status<=1){
    const d=echoInfo(x.topic),key={kind:"revisit",topic:x.topic,expected:x.status};
    const have=v.ledger[["food","wood","herb","ore"][d.item]],stock=v.ports[d.k].stock[d.item];
    const card=div("socPanel echoCard",line(d.origin),node("strong",d.title),node("p",d.body),
      line(echoDue(x),status[x.status],x.actions.length+" / "+d.count));
    const [allowed,site]=info.eligible;
    const note=L("正常消耗体力与物资，遗迹有受伤风险。休息、紧急任务和手动指令优先。","Normal travel and work costs apply. Ruins can cause injuries. Rest, urgent work and manual orders take priority.");
    if(!x.status){
      const supply=L("调货 ","Ship ")+d.supply+"\n"+L("公仓 ","Stores ")+have+" · "+L("港存 ","Port ")+stock+"/80";
      card.append(action(supply,"sendEcho",{...key,choice:0},d.title+"\n"+supply,have<d.qty||stock+d.qty>80),
        action(d.work+"\n"+d.reward,"inviteEcho",{...key,choice:1},d.work+"\n"+note,!allowed||!site));
      if(have<d.qty||stock+d.qty>80)card.append(line(have<d.qty?L("公仓不足","Insufficient stores"):L("港口空间不足","Port at capacity")));
    }else card.append(line(d.work,d.reward));
    if(!allowed||!site)card.append(line(!allowed?L("旅人指令禁止这项工作。","Traveler instructions forbid this task."):L("岛上缺少相应地点。","Site unavailable.")));
    card.append(line(note),action(x.status?L("撤回邀约","Withdraw"):L("婉拒","Decline"),"passEcho",{...key,choice:2},L("结束本次邀约？已完成的工作不会撤销。","Close this letter? Work already done will stand.")));
    box.append(card);
  }else box.append(line(!list.length?L("等候航季结局后的首个清晨。","Wait for the first dawn after the ending."):list.length===24?L("本季旧信已读完。","All letters read this season."):L("下封信明晨送到。","Next letter at dawn.")));
  for(const r of list.slice().reverse()){
    if(r.status<2)continue;
    const d=echoInfo(r.topic);
    const receipt=div("socPanel echoReceipt",node("strong",d.title+" · "+status[r.status]),line(d.origin),
      line("D"+(1+Math.floor(r.end/360)),r.status===2?d.supply:d.work+" · "+r.actions.length+"/"+d.count));
    if(r.status===3)receipt.append(line(L("信任 +","Trust +")+r.trust,L("经验 +1","XP +1")));
    box.append(receipt);
  }
}
function drydockPage(v,s,box,action,view,line,firms){
  const m=s.mutual,d=m.dock,day=s.era.day,cash=v.ledger;
  const elapsed=d?day-d.start:0,ready=!d||elapsed>=30,done=!!d&&elapsed>=24;
  const open=ready&&!m.accounts.some(a=>a.suspended);
  const revision=d?.revision||0;
  const board=div("socPanel drydock",
    node("strong",L("潮汐船坞","Tidewater drydock")+" · "+(d?L("第 ","Season ")+d.rounds+L(" 季",""):L("自选挑战","Optional challenge"))),
    line("D"+day,L("公账木材 ","Wood ")+cash.wood,L("铜矿 ","Ore ")+cash.ore,L("金币 ","Gold ")+cash.gold),
    line(L("三家商会依次检修，每家 8 天。进坞时最多保留 14 金周转，余款出坞归还。坞内暂停投标，每日另付 2 金。旧订单仍能到港收款。","Three firms, eight days each. A docked firm keeps up to 14 gold, pays 2 extra daily and cannot bid. Existing orders still pay on arrival. Its deposit returns on exit.")),
    line(L("每家从开季到验收未停业，五港信任和该商会各港信誉各加 1，受上限限制。三家全过再回收 3 木材和 2 铜矿。","Each firm without a default from season start through inspection gains 1 standing and adds 1 trust at each port, up to the caps. Pass all three to reclaim 3 wood and 2 ore.")));
  if(d){
    board.append(line(L("全过季数 ","Clean seasons ")+d.clean,done?(d.passed.every(Boolean)?L("本季全过，材料已回收","All passed · materials reclaimed"):L("本季结束，未回收材料","Season ended · no salvage")):L("本季进度 ","Progress ")+elapsed+"/24",
      L("下次开季最早 D","Next start from D")+(d.start+30)));
  }
  if(ready)board.append(line(open?L("选择先入坞的商会，明日起检。开季后不能取消。","Choose who goes first. Work starts tomorrow. Once started, the season cannot be cancelled."):L("等三家全部复业才能开季。","All firms must reopen first.")));
  if(!done)board.append(line(L("入坞前可选一次备料或外聘，立即扣款。未准备停标 7 天，备料 4 天，外聘 2 天。每季只能外聘一家。","Prepare before entry. Pay once, immediately. Bidding stops for 7 days by default, 4 with materials, or 2 with hired hands. One hire per season.")));
  const cards=div("slipList");
  for(let j=0;j<3;j++){
    const i=((d?.first||0)+j)%3,firm=s.companies[i],a=m.accounts[i];
    const incoming=s.fleet.filter(f=>f.firm===i).reduce((sum,f)=>sum+f.bid,0);
    const submit=(label,cls,plan,prompt,disabled)=>action(label,cls,{kind:"drydock",firm:i,revision,plan},firms[i]+" · "+prompt,disabled);
    const card=div("socPanel slip",node("b",firms[i]),
      line(L("现金 ","Cash ")+firm.funds,L("在途税前 ","Incoming gross ")+incoming),
      line(L("贷款 ","Debt ")+(a.borrowed-a.returned-a.written_off),L("累计停业 ","Defaults ")+a.defaults));
    if(d){
      const start=d.start+j*8+1,plan=d.plans[i],end=start+[7,4,2][plan];
      const prior=d.surveyed[i],passed=d.passed[i];
      const text=prior?(passed?L("通过","Passed"):L("未通过","Failed")):
        day<start?L("等待入坞","Scheduled"):day<end?L("检修中","Docked"):L("等待验收","Awaiting review");
      const header=node("strong",text);
      header.className=prior?(passed?"clearSlip":"lostSlip"):day>=start?"activeSlip":"";
      card.append(header,line("D"+start+" – D"+(start+7),[L("常规","Standard"),L("已备料","Supplied"),L("已外聘","Hired")][plan]),
        line(L("出坞 D","Exit D")+end,L("冻结 ","Held ")+d.held[i]+"/"+d.deposits[i]),
        line(L("本季验收前停业 ","Defaults to review ")+((d.after[i]??a.defaults)-d.before[i])));
      if(!plan&&day<start){
        card.append(submit(L("备料 · 3 木 2 铜","Supply · 3 wood 2 ore"),"supplySlip",1,L("立即交付 3 木材与 2 铜矿？","Pay 3 wood and 2 ore now?"),cash.wood<3||cash.ore<2),
          submit(d.plans.includes(2)?L("外援已派出","Crew booked"):L("外聘 · 24 金","Hire · 24 gold"),"hireSlip",2,L("立即支付 24 金？这会用掉本季唯一的外聘名额。","Spend 24 gold and use this season’s only hired crew?"),cash.gold<24||d.plans.includes(2)));
      }
    }
    if(ready)card.append(submit(L("从这里开季","Start here"),"startSlip",0,L("开始 24 天检修季？有停业风险，无法中途取消。","Begin a 24-day season? Firms may default. You cannot cancel."),!open));
    if(a.suspended)card.append(line(L("停业中，复业不会提前出坞。","Insolvent. Aid won't shorten dock time.")),
        action(L("复业 · 12 金","Reopen · 12 gold"),"aidSlip",{kind:"restructure",firm:i},firms[i]+L("，从公账支付 12 金复业？"," · Pay 12 gold to reopen?"),firm.funds>=4||m.aid_day===day||cash.gold<12));
    cards.append(card);
  }
  board.append(cards,btn(L("返回商会与产业","Back to trade"),()=>view(0),"backTrade"));
  box.append(board);
}
function islandCouncil(v){
  const c=v.living.villages,s=c.society;
  if(islandView.id!==v.id||!s||!(islandView.section===2&&islandView.number!=null)&&islandView.index>=(s?[5,s.heroes.length,c.residents.length,5,1,1,s.heroes.length,1,1,s.memorial?1:0,5,5,1,s.heroes.length,5,1,1,5,5,1,1,1,1,1,1,1][islandView.section]:1))islandView={id:v.id,section:0,index:0};
  if(islandView.section===2&&islandView.number!=null){
    const number=islandView.number;
    const next=s.memorial?s.memorial.ids.indexOf(number):number;
    islandView.index=next>=0&&next<c.residents.length?next:0;
  }
  const {section,index}=islandView;
  if(section===2)islandView.number=censusId(index);
  const box=div("islandCouncil");page.append(box);
  const tick=game.tick,generation=game.generation;
  const locked=!!game.speed||game.grotto.active;
  const view=(n,i=0)=>openCouncil(v,n,i);
  const line=(...parts)=>node("small",parts.join(" · "));
  function action(name,cls,data,question,disabled=false){
    const b=btn(name,async()=>{
      if(b.disabled||!confirm(question))return;
      b.disabled=true;
      if(!await command({action:"Enterprise",instance:v.id,generation,order:{...data,tick}}))await poll();
      if(game.voyage?.id===v.id)draw();
    },cls);
    const guidance=["counsel","suggest","protect","invite","school","mediate","wish","raid_plan","strategy","counter","aid_team","back","summit"];
    const denied=data.kind!=="govern"&&(c.mode===0||c.mode===1&&!guidance.includes(data.kind));
    b.disabled=locked||disabled||denied;
    if(denied)b.title=L("请在世界管理切换权限","Switch permissions under World");
    return b;
  }
  if(game.grotto.active)box.append(line(L("请先结束远征","Finish your expedition first")));
  else if(game.speed)box.append(btn(L("暂停并参与议事","Pause to intervene"),async()=>{await command({action:"Speed",value:0});draw();},"socPause"));
  if(!s){
    box.append(node("h3",L("群岛自治","Island society")),line(L("逐步增加九位旅人，开启家庭、商会、产业链和城镇选举。已有村庄和居民保留。","Welcome nine more travelers, establish families, guilds, supply chains and elections. Keep existing villages and residents.")),
      action(L("开启群岛自治","Enable island society"),"socEnable",{kind:"charter_society"},L("启用后无法关闭，旅人将共享资源，城镇自行收税。","Enable permanently? Travelers will share resources and towns will collect taxes.")));
    return;
  }
  const policies=[L("济民","Care"),L("通商","Trade"),L("安居","Housing")];
  const parties=[L("青叶社","Greenleaf"),L("海风盟","Sea Wind"),L("炉火会","Hearth")];
  const firms=[L("金穗商行","Amber Grain"),L("月桂药商","Laurel"),L("铁帆商会","Iron Sail")];
  const items=tradeInputs();
  const products=tradeOutputs();
  const subjects=[L("商会与产业","Trade"),L("核心旅人","Travelers"),L("家庭与往来","Families"),L("城镇议会","Town halls"),L("群岛年表","Chronicle"),L("势力外交","Diplomacy"),L("遗迹远征","Raids"),L("世界管理","World"),L("委托","Requests")+(s.mail?.pending&&!s.mail.pending.reply?" ✉":"")+(s.forum?.open&&!s.forum.open.vote?" ◆":"")];
  const era=s.era,q=era.quest;
  const metrics=[[L("旅人","Travelers"),s.heroes.length+3],[L("居民","Residents"),c.residents.length+(s.memorial?.count||0)-era.deaths],
    [L("城镇","Towns"),s.offices.filter(o=>o.town).length+"/5"],[L("家庭","Marriages"),s.citizens.filter((a,i)=>a.married&&!c.residents[i].dead&&!c.residents[a.partner].dead).length/2],
    [L("新生","Births"),s.births],[L("公账","Shared gold"),v.ledger.gold]];
  box.append(div("socSummary",...metrics.map(([k,n])=>div("socMetric",line(k),node("b",""+n)))),
    div("socTabs",...subjects.map((label,n)=>btn(label,()=>view(n),n===section?"on":"socSection"))));
  const modes=[L("观察","Observe"),L("引导","Guide"),L("管理","Manage")];
  if(c.mode<2&&section!==7)box.append(btn(L("当前权限 · ","Authority · ")+modes[c.mode]+" ↗",()=>view(7),"worldShortcut"));
  const selector=(list,n,group)=>div("socTabs",...list.map((name,i)=>btn(name,()=>view(group,i),i===n?"on":"socPick")));
  const ports=s.offices.map((o,k)=>harborName(k)+(o.town?" ✦":""));
  const member=i=>btn(villagerName(i)+" ↗",()=>view(2,i),"socRelative");
  const circle=s.circle||[],duties=[L("送粮","Food run"),L("诊疗","Clinic"),L("带徒","Mentor"),L("和解","Reconcile"),L("休整","Rest")];
  const reasons=[L("港口需要","Local demand"),L("个人心愿","Ambition"),L("过往成效","Experience"),L("邻里经验","Peer advice"),L("你的建议","Your advice"),L("专长与家庭","Trade or family"),L("体力不支","Exhaustion"),L("暂无合适工作","No suitable work"),L("上次碰壁，先缓一缓","Reconsidering after a setback"),L("听取答复","Following your reply"),L("按约休息","Agreed to rest")];
  const askLink=()=>btn(L("邻里来问","Neighbors ask")+(s.questions?.open?(s.questions.open.answer?" ◷":" ✉"):"")+" ↗",()=>view(19),"openQuestions");
  const circleLink=k=>btn(L("邻里互助","Neighbors")+" · "+circle.length+"/60 ↗",()=>view(10,k),"openCircle");
  if(section===0){
    if(v.event===25&&s.mutual){
      const d=s.mutual.dock,n=d?era.day-d.start:0;
      box.append(btn(L("潮汐船坞","Tidewater drydock")+" · "+(!d?L("自选挑战","Optional challenge"):n>=24?L("已验收","Reviewed"):n+"/24")+" ↗",()=>view(25),"openSlip"));
    }
    const count=s.bills?.active.filter(b=>b&&b.payment==null).length||0;
    box.append(btn(L("商船货单","Freight orders")+" · "+count+" ↗",()=>view(18,index),"openBills"),node("h3",L("五港工坊","Port workshops")),
      line(L("送达 ","Delivered ")+s.delivered,L("在途 ","In transit ")+s.fleet.length,L("预留货款 ","Escrow ")+s.escrow),
      selector(ports,index,0),btn(L("专职工坊","Specialist shops")+" · "+(s.guild||[]).filter(b=>b.k===index).length+"/6 ↗",()=>view(11,index),"openShops"));
    const k=index,o=s.offices[k],prev=(k+4)%5,next=(k+1)%5;
    const goods=lifeGoods(),raw=[0,2,3,1,0][k],local=[0,2,3,1,2][k];
    const benefit=tradeUses();
    const stock=v.ports[k].stock,reserve=[8,3,4,2];
    const supply=(n,cost)=>{
      const workers=c.residents.filter(r=>!r.dead&&r.age<64&&r.child==null&&r.home===k&&r.job===n).length;
      const missing=Math.max(0,reserve[n]+cost-stock[n]);
      return line(L("工人 ","Workers ")+workers,L("保留 ","Reserve ")+reserve[n],
        !workers?L("缺工","No workers"):missing?L("还缺 ","Need ")+goods[n]+" ×"+missing:L("原料充足","Input ready"));
    };
    const pipeline=div("socPipeline",
      div("socPanel",node("b",L("本港特产","Specialty")),node("strong",goods[raw]+" ×2 → "+items[k]),
        o.intermediate>=8?line(L("仓满，等待出口","Full, awaiting export")):supply(raw,2),line(L("累计生产 ","Made ")+o.made,L("待售 ","Stock ")+o.intermediate),line("→ "+harborName(next)+" · "+o.exported+L(" 批"," shipments"))),
      div("socPanel",node("b",L("进口加工","Finishing")),node("strong",items[prev]+" + "+goods[local]+" → "+products[k]),
        o.goods>=6?line(L("成品库满","Finished stock full")):!o.imported?line(L("等待进口","Awaiting import")):supply(local,1),line(harborName(prev)+" → "+o.received,L("余量 ","Stock ")+o.imported),line(L("成品 ","Finished ")+o.processed,L("已用 ","Used ")+o.used),line(benefit[k])),
      div("socPanel",node("b",L("码头","Quay")),line(v.ports[k].route?L("通航","Open"):L("封航","Closed"),L("修复 ","Repairs ")+o.repairs),
        line(L("停工日 ","Idle days ")+o.stalled,L("港款 ","Port gold ")+v.ports[k].cash),line(...goods.map((name,i)=>name+" "+v.ports[k].stock[i]))));
    box.append(pipeline,node("h3",L("商会竞标","Competitive tenders")),
      line(L("综合报价、在途订单和当地信誉。中标商会先付进价，目的港预留货款，到港缴税。","Bids, workload and reputation decide each tender. The winner pays for cargo. The port reserves payment and taxes it on arrival.")));
    box.append(div("socPipeline",...s.companies.map((f,i)=>div("socPanel",node("b",firms[i]),node("strong",f.funds+L(" 金"," gold")),
      line(L("中标 ","Won ")+f.wins,L("落选 ","Lost ")+f.losses),line(L("采购 ","Bought ")+f.purchases,L("销售 ","Sold ")+f.sales),
      line(L("实缴税 ","Tax ")+f.taxes,L("本港信誉 ","Local standing ")+f.reputation[k]+"/9")))));
    if(s.mutual){
      const m=s.mutual;
      box.append(node("h3",L("航运互助金","Carriers’ mutual fund")),
        line(L("余额 ","Reserve ")+m.reserve,L("累计公款救助 ","Total public aid ")+m.support),
        line(L("每日仓租 2 金，每艘在途船另付 1 金。无船且现金不足 4 金时可借 12 金。欠款未清再陷困境将停业、减半信誉，三日后尝试复业。","Daily rent is 2 gold plus 1 per ship at sea. Idle firms below 4 gold can borrow 12. Another shortfall before repayment halves standing and closes bidding for at least three days.")),
        div("mutualBook",...m.accounts.map((a,i)=>div("socPanel firmAccount",node("b",firms[i]),
          node("strong",a.suspended?L("停业重整","Insolvent"):m.dock?.blocked===i?L("进坞检修","Docked"):L("营业中","Trading")),
          line(L("累计代付工钱 ","Wages covered ")+(a.payroll||0)),
          line(L("今日实付 ","Rent today ")+a.last_fee,L("累计 ","Total ")+a.dues,L("减免 ","Waived ")+a.arrears),
          line(L("待还 ","Owed ")+(a.borrowed-a.returned-a.written_off),L("已还 ","Repaid ")+a.returned,L("核销 ","Written off ")+a.written_off),
          line(L("停业 ","Closures ")+a.defaults,L("重开 ","Restarts ")+a.restarts,L("救助 ","Aid ")+a.grants),
          a.suspended?line(L("尝试复业还需 ","Review in ")+a.suspended+L(" 天"," days")):line(L("结余超过 10 金时每日最多还 4 金","Up to 4 repaid daily from cash above 10")),
          action(L("救助 12 金","Rescue · 12"),"socRestructure",{kind:"restructure",firm:i},
            L("从公账支付 12 金，让商会立即复业？每天限一家，检修期仍须等到出坞。","Spend 12 shared gold to reopen this firm now? One per day. Dock time still applies.")+" "+firms[i],
            !a.suspended||s.companies[i].funds>=4||m.aid_day===era.day||v.ledger.gold<12)))));
    }
    for(const f of s.fleet)box.append(line(firms[f.firm],items[f.from],harborName(f.from)+" → "+harborName((f.from+1)%5),
      f.ask+" → "+f.bid+L(" 金"," gold"),(f.eta-tick)+L(" 步"," ticks")));
    box.append(line(L("本港已举办集市 ","Local fairs ")+era.festivals[k],L("五港每三天轮办，保留基本物资","Rotates every three days, preserving essential reserves")));
    box.append(node("h3",L("主线商队 · 本季到港","Story convoys · This season")),
      line(L("在途预留 ","Reserved in transit ")+v.living.convoys.filter(f=>f.to===k).reduce((a,f)=>a+f.reserved,0),L("利润已扣采购、工资和分成","Margins exclude purchases, wages and shares")));
    era.market[k].forEach((m,n)=>box.append(div("eraQuote",node("b",goods[n]+" ×"+m.units),
      line(L("库存 ","Stock ")+v.ports[k].stock[n],L("现价 ","Price ")+v.ports[k].quote[n],L("短缺天数 ","Short days ")+m.shortages),
      line(L("连续短缺 ","Consecutive days short ")+(m.streak||0),L("调产 ","Rotations ")+(m.relief||0),
        L("晨间价差 ","Dawn change ")+(m.previous?(m.price>m.previous?"+":"")+(m.price-m.previous):"—")),
      line(m.trips+L(" 批"," trips"),L("利润 ","Margin ")+(m.receipts-m.costs)))));
    box.append(btn(L("查看本港议会","Open town hall"),()=>view(3,k),"socOffice"));
  }else if(section===1){
    const aims=[L("探险","Explore"),L("赚钱","Trade"),L("修灯塔","Build"),L("狩猎","Hunt"),L("钓鱼","Fish"),L("采药","Gather herbs"),L("伐木","Log"),L("采矿","Mine"),L("助人","Help"),L("采果","Forage")];
    const traits=[L("谨慎","Cautious"),L("勇敢","Brave"),L("好奇","Curious"),L("仁慈","Kind"),L("精明","Shrewd")];
    const motives=[L("追随心愿","Following a wish"),L("补给与疗伤","Rest and supplies"),L("回报家乡","Serving home"),L("港口需求","Local demand"),L("寻找买家","Seeking a buyer"),L("等待报价","Waiting for bids")];
    const words=[L("入港","Dock"),L("捕鱼","Fish"),L("猎狼","Hunt"),L("修塔","Build"),L("采矿","Mine"),L("伐木","Log"),L("采药","Herbs"),L("采果","Forage"),L("探遗迹","Explore")];
    box.append(btn([0,1,2].map(travelerName).join(" · ")+L("　查看主线三人 ↗","　Story crew ↗"),()=>showDeck(2),"socCrew"),
      line(L("每两天加入三位旅人，最多九位。到达地点会改变真实库存与资源刷新。","Three travelers join every two days, up to nine. Their actions affect stocks and resource availability.")),
      selector(s.heroes.map((_,i)=>islanderName(i)),index,1));
    const h=s.heroes[index],a=h.agent,b=a.bag;
    let goal=h.purpose,nature=["谨慎","勇敢","好奇","仁慈","精明"].indexOf(a.persona.soul);
    const card=div("socPanel",div("lifeHead",villagePortrait(index+7,index%4),node("strong",islanderName(index)+" · "+parties[h.party]+" · "+traits[nature])),
      line(harborName(h.home),aims[goal],motives[h.motive],a.dest==null?L("休整","At rest"):"→ "+tr(game.sites[a.dest].name)),
      line(L("生命 ","HP ")+a.hp,L("体力 ","Energy ")+a.energy,L("压力 ","Stress ")+a.feelings.pressure,L("行动 ","Actions ")+a.decisions),
      line(b.gold+L(" 金"," gold"),...lifeGoods().map((name,j)=>name+" "+[b.food,b.wood,b.herb,b.ore][j]),L("遗物 ","Relics ")+b.relic),
      line(L("收入 ","Earned ")+h.earnings,L("赠药 ","Donated ")+h.donated,L("救助 ","Aid ")+h.aid),
      line(...h.service.map((n,k)=>harborName(k)+" +"+n)),
      btn(L("在地图上定位","Locate on map"),()=>{closeDeck();setFollow(false);cx=X(a.pos);cy=Y(a.pos);scale=Math.max(24,scale);},"socLocate"));
    const bonds=h.bonds.flatMap((n,j)=>n?[(j<3?travelerName(j):islanderName(j-3))+" "+(n>0?"+":"")+n]:[]);
    card.append(line(L("旅人关系 ","Ties ")+(bonds.join(" / ")||"—")));
    const brain=h.brain,away=q.party?.members.includes(index);
    const ambitions=[L("积累收入","Build wealth"),L("服务群岛","Serve the islands"),L("磨练战技","Master combat"),L("完成贸易计划","Fulfill trade plans")];
    card.append(line(L("人生目标 ","Ambition ")+(brain.goal?ambitions[brain.ambition]+" "+brain.progress+"/"+brain.goal:L("明日决定","Deciding tomorrow")),L("已实现 ","Achieved ")+brain.honors));
    card.append(node("b",away?L("参加遗迹远征","On expedition"):L("下一步计划","Next step")),
      line([L("采集物资","Gather supplies"),L("寻找买家","Find buyers"),L("已交货","Delivered")][brain.stage]+" → "+harborName(brain.focus),L("完成 ","Completed ")+brain.completed,L("性格变化 ","Trait shifts ")+brain.changes),
      line(L("各港印象 ","Port memories ")+brain.memory.map((n,k)=>harborName(k)+" "+(n>0?"+":"")+n).join(" · ")),
      line(L("装备等级 ","Gear tier ")+brain.gear,L("经验 ","XP ")+brain.xp,L("参战 ","Battles ")+brain.battles,L("交谈 ","Conversations ")+brain.talks));
    if(brain.chat){
      const [peer,k,tone]=brain.chat;
      card.append(btn(islanderName(peer)+"  “"+harborName(k)+[L("最近收不下货，换一港吧。"," has few buyers. Try another port."),L("还没摸清行情，去看看？"," is an unknown market. Shall we look?"),L("最近生意不错，去试试吧。"," paid well. Try selling there.")][tone]+"”",()=>view(1,peer),"eraTalk"));
    }
    if(brain.insight){
      const m=brain.insight;
      if(brain.chat)card.append(line(L("听完后 ","Response ")+[L("没有明确行情","No signal"),L("消息曾失准，保留判断","Past reports unreliable"),L("与亲历冲突，保留原计划","Conflicts with experience"),L("更新港口印象","Updated port memory"),L("改去推荐港口","Targeted the recommended port")][m.decision],L("核验吻合 ","Confirmed ")+m.correct+"/"+m.checked));
      if(m.last_check){
        const [peer,k,match,day]=m.last_check;
        card.append(line(L("第 ","Day ")+day+L(" 天核验 "," · Checked ")+harborName(k),islanderName(peer)+(match?L(" 消息吻合"," was right"):L(" 行情有变"," reported a different outcome")),L("消息信用 ","Source rating ")+m.credit[peer]));
      }
    }
    if(!locked&&!away){
      const change=div("lifePickers");
      function refresh(){
        change.replaceChildren(field(L("心愿","Wish"),aims,goal,n=>{goal=n;refresh();}),
          field(L("性格","Nature"),traits,nature,n=>{nature=n;refresh();}),
          action(L("调整心愿","Set wish"),"socWish",{kind:"wish",agent:index,aim:goal,nature},
            islanderName(index)+" · "+traits[nature]+" · "+aims[goal]+"\n"+L("保留背包和人际关系，重新规划路线？","Keep inventory and relationships and replan the route?"),
            goal===h.purpose&&["谨慎","勇敢","好奇","仁慈","精明"][nature]===a.persona.soul));
      }
      refresh();card.append(change);
    }
    box.append(card,node("b",L("最近十二次行动","Last twelve actions")));
    for(const [t,k,n,gold] of [...h.diary].reverse())box.append(line("#"+t,harborName(k),words[n],"+"+gold+L(" 金"," gold")));
  }else if(section===2){
    box.append(btn(L("学堂来信","School letters")+(s.schoolhouse?.open?" ✉":"")+" ↗",()=>view(21),"openSchool"));
    const i=index,a=s.citizens[i],r=c.residents[i];
    const ties=s.ties.filter(e=>e.a===i||e.b===i);
    const volunteer=circle.find(m=>m.id===censusId(i));
    const card=div("socPanel",div("lifeHead",villagePortrait(censusId(i),r.job),node("strong",villagerName(i)+" · "+harborName(r.home))),
      line(r.child==null?parties[a.party]:L("成长 ","Growing ")+r.child+"/18",r.dead?L("已故","Deceased"):a.partner!=null&&c.residents[a.partner].dead?L("伴侣已故","Bereaved"):a.married?L("已婚","Married"):a.partner!=null?L("恋爱中","Dating"):r.child!=null?L("未成年","Child"):a.willing?L("单身","Single"):L("独身意愿","Prefers single life")));
    for(const b of (s.guild||[]).filter(b=>b.worker===censusId(i))){
      card.append(btn("D"+b.last+" · "+tradeLabel(b.craft)[1]+" · "+harborName(b.k)+" ↗",()=>view(11,b.k),"jobShop"));
    }
    if(volunteer){
      const m=volunteer,adv=m.appeal,detail=div("socPanel volunteer",
        div("lifeHead",node("strong",L("互助心愿","Volunteer goal")+" · "+duties[m.aim]+" "+m.successes+"/"+m.goal),circleLink(r.home)),
        line(L("体力 ","Energy ")+m.energy+"/3",L("加入日 D","Joined D")+m.joined,L("调整心愿 ","New goals ")+m.changes),
        line(L("成事后更有信心，扑空后更谨慎。心愿达成或连续受挫时会考虑换方向。","Success builds confidence. Missed chances reduce it. Volunteers reconsider goals after success or repeated setbacks.")));
      detail.append(div("dutyTotals",...m.helped.map((n,j)=>div("dutyCount",node("b",duties[j]+" ×"+n),line(L("信心 ","Confidence ")+(m.belief[j]>0?"+":"")+m.belief[j])))));
      if(adv)detail.append(line(L("已建议 ","Suggested ")+duties[adv[0]],L("持续至 D","Until D")+adv[1]));
      else detail.append(line(L("建议有效 3 天。体力、实际需求和可用物资会影响是否采纳。","Advice lasts three days. Energy, demand and supplies affect the choice.")),
        div("socTabs",...m.helped.map((_,task)=>action(L("建议","Suggest ")+duties[task],"suggestDuty",{kind:"suggest",number:m.id,task},villagerName(i)+" · "+duties[task]+L("，建议三天？"," for three days?")))));
      detail.append(node("b",L("最近六天的决定","Last six days")));
      for(const e of [...m.diary].reverse()){
        const result=e.done?L("完成 → ","Done → ")+(e.job<2?harborName(e.target):registryName(e.target)):e.job===4?L("休息，最多恢复 2 点","Rest, regain up to 2 energy"):L("名额或物资已用完","Shift filled or supplies gone");
        const row=div("dutyEntry"+(e.done?" served":""),line("D"+e.day,duties[e.job],reasons[e.why]),line(result));
        if(e.peer)row.append(line(L("听说 ","Heard from ")+registryName(e.peer[0]),duties[e.peer[1]]));
        if(e.counsel!=null)row.append(line(L("来问答复 ","Reply ")+(e.counsel===8?duties[4]:duties[e.counsel%4]+(e.counsel<4?" +8":" −12"))));
        if(e.suggested!=null)row.append(line(L("当日建议 ","Advice ")+duties[e.suggested]));
        detail.append(row);
      }
      card.append(detail);
    }
    if(a.partner!=null)card.append(div("lifeHead",node("b",a.married?L("配偶","Spouse"):L("伴侣","Partner")),member(a.partner),line(a.days+L(" 天"," days"),L("照护 ","Care ")+a.care)));
    if(a.parents)card.append(div("lifeHead",node("b",L("父母","Parents")),...a.parents.map(member)));
    s.citizens.forEach((p,j)=>{if(p.parents?.includes(i))card.append(div("lifeHead",node("b",L("子女","Child")),member(j)));});
    if(r.friend!=null)card.append(div("lifeHead",line(L("邻里伙伴","Neighbor")),member(r.friend),line(r.rapport+"/10")));
    const lifeEvents=[L("出生","Born"),L("相恋","Dating"),L("结婚","Married"),L("迎来孩子","New child"),L("成年","Came of age"),L("退休","Retired"),L("继承遗产","Inherited"),L("离世","Died")];
    card.append(node("b",L("个人传记","Biography")),
      line((r.dead?L("享年 ","Lived to "):L("年龄 ","Age "))+r.age,
      r.dead?L("已故","Deceased"):r.age>=64?L("退休","Retired"):r.age<18?L("成长中","Child"):L("在业","Working"),
      L("积蓄 ","Savings ")+a.purse,L("继承 ","Inherited ")+a.received));
    if(a.book){
      const b=a.book,jobs=[L("渔农","Fisher"),L("木匠","Carpenter"),L("药师","Herbalist"),L("矿工","Miner")];
      const children=s.citizens.flatMap((p,j)=>p.parents?.includes(i)?[j]:[]);
      const family=(a.married?[a.partner,...children]:children).filter(j=>!c.residents[j].dead);
      const roots=[...new Set((a.parents||[]).flatMap(j=>s.citizens[j].parents||[]))];
      const grandkids=s.citizens.flatMap((p,j)=>p.parents?.some(n=>children.includes(n))?[j]:[]);
      if(roots.length)card.append(div("lifeHead",line(L("祖辈","Grandparents")),...roots.map(member)));
      if(grandkids.length)card.append(div("lifeHead",line(L("孙辈","Grandchildren")),...grandkids.map(member)));
      if(a.parents){
        const school=div("familyStudy",node("b",L("成长与学业","Education")),
          line(b.course==null?L("家庭启蒙","Family teaching"):L("入学 D","Enrolled D")+b.start,jobs[b.course??r.job],L("课次 ","Lessons ")+b.lessons),
          line(b.tutor==null&&b.former_tutor==null?L("尚未上课","No lessons yet"):L("最近授课 ","Last teacher ")+(b.tutor==null?registryName(b.former_tutor):villagerName(b.tutor)),
            b.honors!=null?L("毕业经验 +","Graduation XP +")+b.honors:r.age>=18?L("按家庭方向就业","Family trade"):L("成年前不参与生产","No labor before adulthood")));
        if(r.child!=null&&b.course==null){
          school.append(line(L("2 金资助一次学业，改选行业会从头计课。满 6 岁起每天随本港教师学习，成年后从事所学职业，最多获得 8 经验。无课时保留原方向。","Sponsor one course for 2 gold. Lessons restart in that trade. From age 6 a local teacher gives daily lessons. At 18, graduates enter the trade with up to 8 XP. No lessons means keeping the family trade.")),
            div("socTabs",...jobs.map((label,n)=>{
              const teacher=c.residents.some(h=>!h.dead&&h.home===r.home&&h.job===n&&h.child==null&&h.experience>=5);
              return action(label+(teacher?L(" · 2 金"," · 2 gold"):L(" · 缺教师"," · No teacher")),"enrollChild",{kind:"school",student:i,trade:n},
                villagerName(i)+" → "+label+L("，向本港支付 2 金？仅可资助一次。"," for 2 gold paid to this port? One course only."),!teacher||v.ledger.gold<2);
            })));
        }
        if(b.study)school.append(line(studySummary(b,r)));
        if(s.schoolhouse?.open?.person===censusId(i))school.append(btn(L("另有职业课程来信，普通入学将撤回此信","Specialty offer · regular enrollment cancels it")+" ↗",()=>view(21),"schoolOffer"));
        card.append(school);
      }
      if(r.child==null&&(family.length||b.nominated!=null||a.legacy)){
        const will=div("familyWill",node("b",L("家产安排","Estate plan")),
          line(b.nominated==null?L("默认继承","Default succession"):L("指定 ","Named ")+villagerName(b.nominated),
            L("默认依次为在世子女、伴侣、本港。指定人先离世则恢复默认。","Default order is surviving child, partner, home port. This also applies if the named heir dies first.")));
        if(!r.dead)will.append(div("socTabs",...[...family,null].map(j=>{
          const label=j==null?L("恢复默认","Reset"):villagerName(j);
          return action(label+(b.nominated===j?" ✓":""),"nameHeir",{kind:"will",person:i,heir:j},villagerName(i)+" → "+label+"?",b.nominated===j);
        })));
        card.append(will);
      }
      s.citizens.forEach((p,j)=>{if(p.legacy?.[0]===i)card.append(div("lifeHead",line("D"+p.legacy[2],L("收到遗赠 ","Received ")+p.legacy[1]),member(j)));});
    }
    if(a.legacy)card.append(line(L("遗赠 ","Estate ")+a.legacy[1]+" → "+(a.legacy[0]==null?harborName(r.home):villagerName(a.legacy[0]))));
    for(const [day,type,j] of a.milestones)card.append(line("D"+day,lifeEvents[type],j===i||type===7?"":villagerName(j)));
    const gone=c.residents.findLastIndex(r=>r.dead);
    box.append(line(L("在世 ","Living ")+(c.residents.length+(s.memorial?.count||0)-era.deaths),L("逝者 ","Deceased ")+era.deaths,L("家族传承 ","Inherited ")+era.inherited,L("归还本港 ","Returned to ports ")+era.unclaimed));
    box.append(circleLink(r.home));
    if(s.memorial){
      const m=s.memorial;
      box.append(btn(L("先民纪念册","Memorial register")+" · "+m.count,()=>view(9),"openMemorial"));
    }
    if(gone>=0)box.append(btn(L("查阅逝者传记","Visit memorials"),()=>view(2,gone),"eraMemorial"));
    if(!r.dead)card.append(btn(L("返回居民名册","Open directory"),()=>{villageFocus={id:v.id,k:r.home,person:i};return showDeck(9);},"socCensus"));
    const families=s.citizens.flatMap((p,j)=>p.parents?[j]:[]);
    const disputes=s.ties.filter(e=>Math.min(...e.trust)<=-4);
    box.append(line(L("累计争执 ","Disputes ")+s.debates,L("调解 ","Mediations ")+s.mediations),
      div("socTabs",btn(L("上一位","Previous"),()=>view(2,(i+c.residents.length-1)%c.residents.length),"prevCitizen"),
        btn(L("下一位","Next"),()=>view(2,(i+1)%c.residents.length),"nextCitizen"),
        btn(L("最近出生","Latest birth"),()=>{if(families.length)view(2,families.at(-1));},"latestBirth"),
        btn(L("查看争执","Find dispute"),()=>{if(disputes.length)view(2,disputes[0].a);},"findFeud")),card);
    matchesDisabled(box,"latestBirth",!families.length);matchesDisabled(box,"findFeud",!disputes.length);
    box.append(node("b",L("信任 · 本人 / 对方","Trust · Self / Other")));
    for(const e of ties){
      const j=e.a===i?e.b:e.a,trust=e.a===i?e.trust:[...e.trust].reverse(),bad=Math.min(...trust)<=-4;
      const row=div("socTie",member(j),line(bad?L("积怨","Feud"):Math.min(...trust)>=5?L("好友","Friend"):L("相识","Met"),trust.join(" / "),e.meetings+L(" 次"," meetings")));
      if(bad)row.append(action(L("调解 · 2 金","Mediate · 2 gold"),"socMediate",{kind:"mediate",a:e.a,b:e.b},
        villagerName(e.a)+" / "+villagerName(e.b)+"\n"+L("花公账 2 金修复信任，七天内暂缓争执？","Spend 2 shared gold to restore trust and pause conflict for seven days?"),v.ledger.gold<2));
      if(e.peace>tick)row.append(line(L("和解期至 ","Truce until ")+e.peace));
      box.append(row);
    }
  }else if(section===3){
    const k=index,o=s.offices[k],town=v.living.towns[k];
    box.append(btn("▤ "+L("城镇储备","Public stores")+" · "+(s.stores||[]).filter(b=>b.k===k).length+"/8 ↗",()=>view(14,k),"openDepots"),selector(ports,index,3),line(L("历次当选 ","Election wins "),...s.parties.map((n,j)=>parties[j]+" "+n)));
    const card=div("socPanel",node("strong",harborName(k)+" · "+(o.town?L("城镇","Town"):L("村庄","Village"))),
      line(L("人口 ","Population ")+town.residents+"/13",L("繁荣 ","Prosperity ")+town.health+"/55",L("建筑 ","Buildings ")+c.districts[k].built.reduce((a,b)=>a+b,0)+"/3"));
    if(!o.town)card.append(line(L("达到三项条件后升为城镇，由成年居民选举领袖。","Meet all three targets to elect a town leader.")));
    else{
      card.append(btn(islanderName(o.governor)+" · "+parties[o.leader]+" ↗",()=>view(1,o.governor),"socLeader"),
        line(...o.votes.map((n,j)=>parties[j]+" "+n+L(" 票"," votes"))),
        line(L("下次选举 ","Next election ")+(o.ballot+2520),policies[o.policy],L("税率 ","Tax ")+[20,10,30][o.policy]+"%"),
        line(L("库款 ","Treasury ")+o.treasury,L("累计税收 ","Tax collected ")+o.taxes,L("拨款 ","Grants ")+o.grants,L("支出 ","Spent ")+o.spent));
      if(o.mandate)card.append(line(L("临时政策至 ","Mandate until ")+o.mandate[1]));
      card.append(line(L("每七天投票。可从公账拨 3 金推行五天政策，到期恢复执政派政策。","Residents vote every seven days. A 3 gold grant changes policy for five days, then local rule resumes.")));
      const uses=[L("治疗或改善繁荣","Care and prosperity"),L("增加收购预算","Increase buying power"),L("建房或改善生活","Build homes or improve living conditions")];
      card.append(div("socPipeline",...policies.map((label,j)=>div("lifeLines",action(label+" · "+[20,10,30][j]+"%","socMandate",
        {kind:"mandate",port:k,policy:j},harborName(k)+" · "+label+"\n"+L("拨款 3 金，实行五天？","Grant 3 shared gold for five days?"),
        o.policy===j||!!o.mandate||v.ledger.gold<3),line(uses[j])))));
    }
    box.append(card);
  }else if(section===5){
    box.append(btn(L("双边使团","Bilateral missions")+" · "+(s.missions?.active.filter(Boolean).length||0)+" ↗",()=>view(20),"openEnvoys"));
    box.append(node("h3",L("海域势力","Coastal influence")),
      line(L("控制港口的势力为当地商会争取竞标优势。战时消耗铜矿，出港货船延迟 72 步。","Territorial control favors an affiliated bidder. War consumes ore and delays outbound freight by 72 ticks.")),
      div("eraTerritory",...era.control.map((group,k)=>btn(harborName(k)+" · "+(group==null?L("自治","Local"):parties[group]),()=>view(3,k),"eraFlag"))));
    const pairs=[[0,1],[1,2],[2,0]],diplomacy=era.charters;
    if(diplomacy){
      const names=[L("青叶邦","Greenleaf Republic"),L("海风联邦","Sea Wind Federation"),L("炉火公国","Hearth Duchy")];
      box.append(div("realmSeats",...diplomacy.realms.map((r,i)=>div("socPanel",
        node("b",names[i]),line(parties[i],r.founded==null?L("未建国","Unfounded"):L("建国 D","Founded D")+r.founded),
        node("strong",r.seat==null?(r.founded==null?L("无领地","No territory"):L("流亡","In exile")):L("首府 ","Capital ")+harborName(r.seat)),
        line(L("领港 ","Ports ")+era.control.filter(x=>x===i).length,L("鼎盛 ","Peak ")+r.peak),
        line(L("迁都 ","Moves ")+r.moves,L("胜战 ","Victories ")+r.victories)))),
        line(L("势力首次掌握港口便建国。失去首府时迁至其余领港，失去全部领港则流亡。地方选举决定市政。","A first port founds a state. Losing the capital moves the seat to a remaining port. Losing every port means exile. Elections set local policy.")));
      box.append(node("h3",L("双边条约与战局","Treaties and campaigns")),
        line(L("两国首府通航、关系非负且未休战时，可各拨 3 金签约。十二天内免战，每三天检查库存，调拨两份充裕物资。","For 3 gold per capital, two states at peace with open capitals and nonnegative standing can sign a 12-day pact. Every third dawn they may transfer two surplus goods.")));
    }
    era.relations.forEach((r,j)=>{
      const [a,b]=pairs[j],name=parties[a]+" × "+parties[b];
      const state=r.war?L("交战","War")+" · "+harborName(r.zone)+" · "+r.war+L(" 天"," days"):r.truce?L("休战","Truce")+" · "+r.truce+L(" 天"," days"):r.allied?L("结盟","Alliance"):r.standing<0?L("紧张","Tension"):L("和平","Peace");
      box.append(div("eraDiplomat",node("b",name),node("strong",state),
        line(L("关系 ","Standing ")+r.standing,L("支援 ","Aid ")+r.aid,L("战争 ","Wars ")+r.wars,L("条约 ","Treaties ")+r.treaties,harborName(r.zone)),
        action(L("主持和谈 · 4 金","Broker peace · 4 gold"),"eraPeace",{kind:"summit",pair:j},
          name+"\n"+L("向当地支付公账 4 金，立即停战并休战八天？","Pay 4 shared gold for eight days of peace?"),r.truce>0||(!r.war&&r.standing>=0)||v.ledger.gold<4)));
      if(diplomacy){
        const pact=diplomacy.pacts[j],left=Math.max(0,pact.until-era.day);
        const seats=[a,b].map(i=>diplomacy.realms[i].seat);
        const status=left?L("互助剩余 ","Pact days left ")+left:r.truce?L("休战结束后可签约","Wait for truce to end"):r.standing<0?L("先改善关系","Improve standing first"):
          seats.some(k=>k==null)?L("需要双方建国并有首府","Both capitals required"):seats.some(k=>!v.ports[k].route)?L("首府封航","Capital closed"):v.ledger.gold<6?L("公账不足","Need more gold"):"";
        if(r.war){
          const score=i=>s.heroes.filter(h=>h.party===i).reduce((sum,h)=>sum+Math.min(h.service[r.zone],20)+h.brain.gear*3+1,
            (s.offices[r.zone].leader===i?5:0)+(pact.mobilized===i?12:0));
          box.append(line(L("当地贡献、装备、执政和支援决定战力。平手时后者胜。","Service, gear, leadership and support determine strength. Ties favor the second side.")),
            div("socTabs",...[a,b].map(i=>action(parties[i]+" · "+score(i)+(pact.mobilized===i?" ✓":L(" · 支援 +12"," · Back +12")),
              "stateMuster",{kind:"muster",pair:j,party:i},parties[i]+L("，投入 3 粮 1 铜？本次战争仅能支援一方。"," — contribute 3 food and 1 ore? Only one side per war."),pact.mobilized!=null||v.ledger.food<3||v.ledger.ore<1))));
        }else box.append(div("stateTreaty",line(status||L("可签约","Eligible"),L("累计互助 ","Shared ")+pact.shared.reduce((x,y)=>x+y,0)),
          action(L("缔结互助约 · 6 金","Sign pact · 6 gold"),"statePact",{kind:"compact",pair:j},name+L("，支付 6 金签署互助约？"," — sign a mutual aid pact for 6 gold?"),!!status)));
      }
    });
    if(diplomacy){
      box.append(node("h3",L("外交纪事","Diplomatic dispatches")));
      const events=[L("盟友援助","Aid"),L("资源紧缺","Scarcity"),L("商路争执","Trade dispute"),L("开战","War declared"),L("胜方掌港","Port secured"),L("和谈停战","Mediated peace"),L("互助调拨 ×2","Pact shipment ×2"),L("签署互助约","Pact signed"),L("战时支援","Mobilized")];
      if(!diplomacy.reports.length)box.append(line(L("尚无记录，每三天评估港口需求。","No dispatches yet. Ports compare needs every third dawn.")));
      for(const e of [...diplomacy.reports].reverse()){
        const text=["D"+e.day,events[e.kind],pairs[e.pair].map(i=>parties[i]).join(" × "),(e.source==null?"":harborName(e.source)+" → ")+harborName(e.zone)];
        if(e.good!=null)text.push(lifeGoods()[e.good]);
        if(e.party!=null)text.push(parties[e.party]);
        if(e.strength)text.push(e.strength.join(" / "));
        box.append(btn(text.join(" · "),()=>view(3,e.zone),"stateDispatch"));
      }
    }
  }else if(section===7){
    const notes=[
      L("查看群岛自治，不下达经济、村务或议会指令。","Watch island society without changing commerce, villages or council policy."),
      L("可以保护生态、邀请移居、资助学习、调解、调整心愿、资助商队、和谈及调整远征战术与救援。","Protect habitats, invite settlers, sponsor studies or trade, mediate, guide wishes, broker peace, set raid policy and rescue teams."),
      L("另可扩建街区、安排工程和遗产、调整政令、训练、救助商会、签约或支援战局。","Also manage urban growth, construction, wills, mandates, training, business aid, treaties and wartime support.")
    ];
    if(game.villageInfo.stationPlans&&(v.ending!=null||v.living.network))box.append(btn(L("五港接力","Port legacy")+" ↗",()=>view(24),"openStations"));
    if(game.villageInfo.echoes)box.append(btn((v.living.echoes?.entries.at(-1)?.status<=1?"● ":"")+L("旧日邀约","After the voyage")+" ↗",()=>view(23),"openEchoes"));
    if(game.villageInfo.rangers)box.append(btn((s.rangers?.open?"● ":"")+L("荒野巡护","Wildlife patrol")+" ↗",()=>view(22),"openRangers"));
    const threats=game.villageInfo.warnings?.length||0;
    box.append(btn((threats?"⚠ "+threats+" · ":"")+L("港口预警与灾后记录","Warnings and impact log")+" ↗",()=>view(15),"openWarnings"),
      node("h3",L("群岛权限","Island authority")+" · "+modes[c.mode]),
      line(L("仅影响生计、村庄与群岛议会。主线、个人探险、时间、存档和自动选择保持原设置。已生效的政策继续执行。","Applies to livelihoods, villages and the council. Story choices, personal expeditions, time, saves and automation remain accessible. Existing policies continue.")),
      div("worldModes",...modes.map((m,mode)=>div("socPanel",
        action(m+(c.mode===mode?" ✓":""),"worldMode",{kind:"govern",mode},m+" · "+notes[mode],c.mode===mode),line(notes[mode])))));
    const beds=c.districts.map(d=>12+4*d.built[0]+12*d.wards);
    const sum=arr=>arr.reduce((a,b)=>a+b,0);
    const change=c.expansion?L("停止扩建，保留居民与产业","Stop expansion and retain homes and jobs"):L("批准五港扩建","Authorize urban growth");
    box.append(node("h3",L("港城扩建","Urban growth")),
      line(L("在世 ","Living ")+(c.residents.length+(s.memorial?.count||0)-era.deaths),L("床位 ","Beds ")+sum(beds)+"/600",L("街区 ","Wards ")+sum(c.districts.map(d=>d.wards))+"/40"),
      line(L("每港最多 8 个街区。每区花本港 4 木 2 铜，增加 12 床及渔获处理能力。每港每天最多额外接纳两人，每人消耗 2 粮。","Up to 8 wards per port. Each costs 4 local wood and 2 ore for 12 beds and extra fish processing. Each port can welcome up to two extra settlers daily for 2 food each.")),
      line(L("满 3 住宅、有农田、通航、繁荣至少 60 且余床不超过 5 时，按库存逐日施工。停止后保留街区和普通移民。","Construction requires three houses, a field, an open route, 60 prosperity, at most five free beds and enough stock. Stopping retains wards and ordinary migration.")),
      line(L("四个街区以上的渔港在晨间存粮不足 24 时增加一班。集市为居民留出两天口粮。","Ports with at least four wards add a fishing shift below 24 food at dawn. Fairs set aside two days of meals.")),
      action(change,"worldExpand",{kind:"expand",active:!c.expansion},change+"? "+L("自动使用本港库存，建好的街区长期保留。","Uses port supplies automatically. Built wards persist.")));
    box.append(circleLink(0),askLink());
    c.districts.forEach((d,k)=>{
      const p=v.ports[k],t=v.living.towns[k],free=beds[k]-t.residents;
      const status=!p.route?L("封航","Closed"):t.health<60?L("繁荣不足","Low prosperity"):d.built[0]<3||!d.built[1]?L("需住宅与农田","Need homes and field"):p.stock[0]<16?L("粮食储备不足","Need 16 food"):d.wards===8?L("全部建成","Complete"):d.site?L("工地占用","Crew busy"):free>5?L("等待入住","Vacancies"):p.stock[1]<7||p.stock[3]<4?L("需至少 7 木 4 铜","Need 7 wood and 4 ore"):L("满足施工条件","Ready to build");
      box.append(div("wardLine",btn(harborName(k),()=>view(3,k),"worldPort"),line(t.residents+"/"+beds[k],d.wards+L(" 区"," wards")),line(L("日需粮 ","Food per day ")+(1+Math.floor(t.residents/8)),L("库存 ","Stock ")+p.stock[0]),line(status)));
    });
  }else if(section===6){
    const total=arr=>arr.reduce((n,x)=>n+x,0);
    const stances=[L("均衡","Balanced"),L("守护","Guard"),L("强攻","Assault")];
    const giants=giantNames();
    const skills=[L("每三轮举盾","Periodic shield"),L("第三轮雷击","Third-round thunder"),L("持续减伤","Iron armor"),L("每轮复原","Regeneration"),L("半血狂暴","Enrage at half HP")];
    const crew=m=>div("socTabs",...m.map(i=>btn(islanderName(i)+" · "+s.heroes[i].agent.hp+" HP · "+L("装备 ","Gear ")+s.heroes[i].brain.gear,()=>view(1,i),"eraFighter")));
    const p=q.party,academy=q.academy;
    if(game.villageInfo?.maneuvers)showSignals(q,box,line,action);
    box.append(node("h3",L("遗迹远征","Ruin expeditions")),
      line("D"+era.day,L("攻克 ","Cleared ")+total(q.cleared),L("首领 ","Bosses ")+total(q.bosses),L("撤退 ","Retreats ")+q.retreats),
      line(L("每攻克两处遗迹，就会挑战下一位世界首领。队伍自动集结，消耗当地 3 粮。","Every two clears unlock a world boss. Crews form automatically and use three local rations.")));
    if(academy){
      box.append(line([L("轻松 · 敌方攻击 −3","Relaxed · enemy attack −3"),L("标准伤害","Standard damage"),L("困难 · 敌方攻击 +3","Hard · enemy attack +3")][v.difficulty],
        L("已救援 ","Rescues ")+academy.saves,L("主动撤离 ","Recalls ")+academy.recalled),
        action(academy.rest?L("恢复远征","Resume raids"):L("专注生产 · 暂停自动远征","Focus on production · suspend raids"),
          "raidPlan",{kind:"raid_plan",active:academy.rest},academy.rest?L("重新允许自动集结？","Allow automatic raids again?"):L("暂时不派队挑战遗迹，村庄生产照常进行？","Suspend automatic raids while production continues?"),!!p));
    }
    if(p){
      const h=div("socPanel",node("b",harborName(p.k)+" · "+(p.boss?giants[p.k]:L("遗迹守卫","Ruin guard"))),
        line(p.round?L("回合 ","Round ")+p.round:L("集合中","Rallying"),p.hp+"/"+p.max_hp+" HP",L("上轮伤害 ","Last hit ")+p.last_hit),crew(p.members));
      const bar=node("progress","");bar.max=p.max_hp;bar.value=p.hp;h.append(bar);
      h.append(btn(L("定位战场","Find on map"),()=>{const loc=game.sites.find(a=>a.kind==="ruin"&&a.island===p.k+1);closeDeck();setFollow(false);cx=X(loc.pos);cy=Y(loc.pos);scale=Math.max(24,scale);},"eraLocate"));
      if(academy){
        const aid={kind:"aid_team",started:p.started,round:p.round};
        const wounded=p.members.some(i=>s.heroes[i].agent.hp<=70);
        h.append(line(L("开战后有人不超过 70 HP 时，全队可治疗一次。","Once per fight when someone falls to 70 HP or below.")),
          div("socTabs",action(p.rescued?L("已救援","Rescued"):L("全队 +25 HP · 2 药","Party +25 HP · 2 herbs"),"raidAid",{...aid,retreat:false},L("消耗 2 药救援全队？","Spend 2 herbs to heal everyone?"),p.rescued||!p.round||!wounded||v.ledger.herb<2),
          action(L("立即撤离","Recall team"),"raidRecall",{...aid,retreat:true},L("放弃奖励、经验和情报，休整两天？","Recall without rewards, XP or intel and rest two days?"))));
      }
      box.append(h);
    }else if(academy?.rest)box.append(line(L("专注生产中，不自动派队。","Production focus is active. Raids are on hold.")));
    else box.append(line(L("休整或等待通航、队员和粮食","Resting or waiting for routes, crew and supplies"),L("最早出发 D","Earliest departure D")+Math.max(4,q.ready)));
    if(academy&&!p?.rescued)box.append(rescueSupply(v));
    box.append(node("b",L("战术","Tactics")+" · "+stances[q.stance]),
      line(L("守护抵挡开场重击并提前撤退，强攻可打断第三轮重击。败退后全队共享情报，每级攻击 +7、受伤 −5，胜利后清零。暂停且队伍休整时可调整。","Guard blocks the opener and retreats early. Assault interrupts the third strike. Retreats grant shared intel, +7 attack and −5 damage taken per tier until victory. Pause between expeditions to switch.")),
      div("socTabs",...stances.map((v,i)=>action(v,"eraStance",{kind:"strategy",stance:i},L("更改后续战术为 ","Set future tactics to ")+v+"?",!!p||q.stance===i))));
    if(academy&&s.heroes.length){
      if(game.villageInfo?.armory){
        const pile=game.villageInfo.armory.stock;
        const armed=q.satchel?.armed;
        box.append(btn("✦ "+L("远征补给包","Raid satchel")+" · "+(armed==null?L("空","Empty"):L(supplyBook[armed][0],supplyBook[armed][1]))+" ↗",()=>view(17,armed==null?0:Math.floor(armed/6)),"openSatchel"));
        if(p?.spent!=null)box.append(line(L("本场已用 ","Used in this raid ")+L(supplyBook[p.spent][0],supplyBook[p.spent][1])));
        box.append(btn("◆ "+L("战利品工坊","Trophy workshop")+" · "+L("材料 ","Shards ")+total(pile)+" ↗",()=>view(13,index),"openTrophies"));
        for(const [i,item] of (q.armory?.equipped||[]).entries())if(item!=null){
          const [zh,en,zNote,eNote]=trophyBook[item];
          box.append(line(p?.members.includes(i)?"⚔":"◆",islanderName(i),L(zh,en),L(zNote,eNote)));
        }
      }
      const roleNames=[L("未受训","Untrained"),L("突击手","Striker"),L("盾卫","Warden"),L("战地医师","Medic"),L("破甲师","Sapper")];
      const grades=[L("普通","Plain"),L("精制","Fine"),L("卓越","Superior"),L("大师","Masterwork")];
      const kit=academy.kits[index],hero=s.heroes[index],xp=hero.brain.xp,g=kit.grade,rank=Math.floor(hero.brain.gear/3)+g;
      const notes=[
        L("每击 +","Hit +")+(1+rank)+L("，第三轮及其倍数改为 +"," / every third hit +")+(6+rank*2),
        L("全队减伤 ","Block ")+(1+Math.floor(rank/2))+L("，首轮改为 "," / opening block ")+(4+rank),
        L("每轮为最弱队员恢复 ","Heal weakest ally for ")+(4+2*rank)+" HP",
        L("攻击 +","Hit +")+(2+Math.floor(rank/2))+L("，穿甲 "," / pierce ")+(5+rank)
      ];
      box.append(node("h3",L("远征学堂","Expedition school")),
        line(L("三种不同专精同队，攻击 +3，减伤 +1。队长优先邀请不同专精的队友。","Three different trained roles grant +3 attack and +1 block. Captains favor complementary skills.")),
        selector(s.heroes.map((_,i)=>islanderName(i)),index,6),
        div("socPanel raidKit",node("strong",islanderName(index)+" · "+roleNames[kit.role]),
          line("XP "+xp,L("装备 ","Gear ")+hero.brain.gear+" · "+grades[g],L("技能强度 ","Skill power ")+rank),
          line(L("每 3 级装备或 1 级品质增加 1 点技能强度。转职保留品质。","Gain 1 skill power every 3 gear levels or 1 quality tier. Retraining retains quality.")),
          line(L("公账 ","Shared ")+v.ledger.gold+L(" 金"," gold"),v.ledger.ore+L(" 铜"," ore"),v.ledger.herb+L(" 药"," herbs")),
          div("raidRoles",...notes.map((note,i)=>div("raidChoice",
            action(roleNames[i+1]+(kit.role===i+1?" ✓":L(" · 3 金"," · 3 gold")),"raidTrain",
              {kind:"train",hero:index,role:i+1},islanderName(index)+" → "+roleNames[i+1]+L("，支付 3 金？"," for 3 gold?"),!!p||kit.role===i+1||v.ledger.gold<3),
            line(note)))),
          g===3?line(L("已达最高品质","Maximum quality")):action(L("精炼至","Temper to ")+grades[g+1]+" · "+(g+1)+L(" 铜"," ore")+" · XP ≥ "+[0,6,15][g],"raidTemper",
            {kind:"temper",hero:index,grade:g},islanderName(index)+" → "+grades[g+1]+" · "+(g+1)+L(" 铜？"," ore?"),!!p||!kit.role||v.ledger.ore<=g||xp<[0,6,15][g]),
          line(L("暂停并在队伍休整时训练或精炼。","Pause between raids to train or temper."))));
    }
    giants.forEach((name,k)=>box.append(div("eraQuote",node("b",name),line(harborName(k),skills[k]),line("✦ "+q.bosses[k],L("情报 ","Intel ")+q.scouting[k]+"/3"))));
    for(const [day,k,outcome,m,round] of [...q.log].reverse())box.append(div("socPanel",
      line("D"+day,harborName(k),[L("撤退","Retreated"),L("攻克遗迹","Cleared"),giants[k]+" ✓",L("主动撤离","Recalled")][outcome],round+L(" 回合"," rounds")),crew(m)));
  }else if(section===11){
    const k=index,p=v.ports[k],town=v.living.towns[k],goods=lifeGoods(),plans=game.villageInfo.guild;
    const local=(s.guild||[]).filter(b=>b.k===k),busy=local.some(b=>b.status===0);
    const jobs=[L("渔农","Fisher"),L("木匠","Carpenter"),L("药师","Herbalist"),L("矿工","Miner")];
    const reserves=[Math.max(12,2*(1+Math.floor(town.residents/8))),5,5,4];
    const ready=jobs.map((_,j)=>c.residents.filter(r=>r.home===k&&!r.dead&&r.age<64&&r.child==null&&r.job===j&&r.experience>=3).length);
    const labels=[L("施工中","Building"),L("没有空闲熟手","No eligible worker free"),L("港款不足且无商会承付","No port or carrier funding"),L("需保留原料","Reserve protected"),L("暂无需求或未到工期","No demand or not due"),L("已完工","Shift complete"),L("已停工","Suspended"),L("等待开工","Restart queued")];
    const target=Math.max(18,reserves[0]);
    box.append(node("h3",L("专职工坊","Specialist shops")+" · "+local.length+"/6"),selector(ports,k,11),
      div("socPanel",line(L("港款 ","Port gold ")+p.cash,L("周转金下限 18","Keep 18 gold"),L("存粮安全线 ","Food target ")+target),
      line(...goods.map((x,i)=>x+" "+p.stock[i]+L("（留 "," (keep ")+reserves[i]+L("）",")"))),
      line(L("港款不足时，营业中且无欠款的商会可用贸易盈余代付，每家保留 60 金。","When port cash runs low, debt-free trading firms can cover wages from profits. Each keeps 60 gold.")),
      line(L("专用工具每件可生效六次，无额外收益不磨损。工具耗尽后正常开工，可手动重做。","A tool lasts six effective uses. No bonus means no wear. Shifts continue after wear-out. Refit manually.")),
      line(L("每日清晨优先续聘上次工人，其次选对口毕业生，每人限一班。通常完工时扣 1 原料并付 1 金，运输和修航工具会改变耗料，同一人连做五班后每班 2 金。","At dawn, rehire first, then favor matching graduates. One shift per person. A shift costs 1 input unless a transport or hull tool changes it. Pay is 1 gold, rising to 2 after five shifts by the same worker."))),
      line(L("每港可建六座，逐座开工，建成后可暂停，不能拆除。需本港经验至少 3 的在业成年人。","Six permanent plots per port. Build one at a time. Suspend finished shops as needed. Hire working local adults with at least 3 XP.")));
    const card=n=>{
      const [w,m,d,raw,job]=plans[n],b=local.find(x=>x.craft===n);
      const [name,role,desc]=tradeLabel(n),effect=desc+(n===12?L(" · 目标 "," · Target ")+(14+Math.floor(town.residents/4)):"");
      const panel=div("socPanel craftCard",div("shopHead",shopPicture(n,b?.status),div("shopTitle",node("strong",name),node("b",role))),line(effect),
        line(L("合格","Eligible ")+jobs[job]+" ×"+ready[job],goods[raw]+" −1"));
      panel.dataset.craft=n;
      const spec=toolSpec(n,b);
      const {w:wood,m:ore,life,left,tool,cost:price,title,detail}=spec;
      const fit=div("shopKit",line(title,left>0?L("余次 ","Uses ")+left+"/"+life:price),line(detail));
      if(tool?.used)fit.append(line(L("累计额外收益 ","Total bonus ")+tool.gain,L("最近 D","Last D")+tool.last+" +"+tool.extra));
      if(b?.open&&b.status&&!left){
        const poor=p.stock[1]<wood+5||p.stock[3]<ore+4;
        fit.append(action(poor?L("需保留 5 木 4 铜","Keep 5 wood, 4 ore"):L("制作并安装","Make & fit"),"fitKit",
          {kind:"fit",port:k,craft:n,revision:b.revision,batches:tool?.batches||0},
          harborName(k)+" · "+name+" · "+title+"\n"+price+"\n"+detail+"\n"+L("使用港仓物资制作？仅在额外生效时消耗，最多 6 次。","Use port stock? Six charges, spent only on a real bonus."),poor));
      }
      panel.append(fit);
      const data={kind:"guild",port:k,craft:n,revision:b?.revision||0,open:!b?.open};
      if(b){
        panel.append(line(labels[b.status],b.status===0?"D"+(b.start+d):L("班次 ","Shifts ")+b.shifts,L("已付 ","Paid ")+b.wages));
        if(b.worker!=null){
          const i=s.memorial?s.memorial.ids.indexOf(b.worker):b.worker;
          const who=b.audience?b.audience.map(registryName).join(" → "):[4,14].includes(n)?islanderName(b.target):harborName(b.target);
          const cover=(b.backed||[]).reduce((sum,x)=>sum+x,0);
          panel.append(div("paySplit",line(L("港付 ","Port ")+(b.wages-cover),L("商会代付 ","Carrier ")+cover),
            line(L("上班次付款方 ","Last payer ")+(b.sponsor==null?harborName(k):firms[b.sponsor]))),
            line("D"+b.last,who+" +"+b.amount,L("连续 ","Streak ")+b.streak),
            i>=0?btn(registryName(b.worker)+" ↗",()=>view(2,i),"tradeWorker"):line(registryName(b.worker),L("已归档","Archived")));
        }
        if(b.status!==0)panel.append(action(b.open?L("暂停营业","Suspend"):L("恢复营业","Resume"),"toggleShop",data,
          name+L(" · 下个清晨起"," · From the next dawn")+(b.open?L("暂停营业？"," suspend shifts?"):L("恢复营业？"," resume shifts?"))));
      }else{
        const cost=goods[1]+" ×"+w+" · "+goods[3]+" ×"+m+" · "+d+L(" 天"," days");
        const reason=local.length===6?L("地块已满","All plots taken"):busy?L("施工队忙碌","Crew busy"):p.stock[1]<w||p.stock[3]<m?L("缺建材","Need supplies"):"";
        panel.append(line(cost),action(reason||L("建造","Build"),"buildShop",data,
          harborName(k)+" · "+name+"\n"+cost+L("\n将使用本港物资和一块永久地块，确认建造？","\nUse local stock and a permanent plot?"),!!reason));
      }
      return panel;
    };
    if(local.length)box.append(div("craftGrid builtShops",...local.map(b=>card(b.craft))));
    const group=islandView.tradeGroup||0;
    box.append(div("socTabs",...jobs.map((name,i)=>btn(name+" "+ready[i],()=>{islandView.tradeGroup=i;draw()},i===group?"tradeGroup on":"tradeGroup"))));
    const choices=plans.map((_,n)=>n).filter(n=>Math.floor(n/6)===group&&!local.some(b=>b.craft===n));
    box.append(div("craftGrid shopPlans",...choices.map(card)));
    box.append(btn(L("返回商会与产业","Back to trade"),()=>view(0,k),"backTrade"));
  }else if(section===25&&v.event===25&&s.mutual){
    drydockPage(v,s,box,action,view,line,firms);
  }else if(section===24){
    stationPage(v,box,action,line);
  }else if(section===23){
    echoPage(v,box,action,line);
  }else if(section===22){
    rangerPage(v,s,box,action,view,line);
  }else if(section===21){
    schoolPage(v,c,s,box,action,view,line);
  }else if(section===20){
    envoyPage(v,s,box,action,view,parties,line);
  }else if(section===19){
    neighborhoodPage(s,box,action,view,duties,reasons,line);
  }else if(section===10){
    box.append(askLink());
    box.append(node("h3",L("邻里互助","Neighbors")+" · "+circle.length+"/60"),selector(ports,index,10),
      line(L("全岛共 60 个名额，每港招至 12 人，迁居保留席位。每日轮流优先，点姓名可提建议。","60 seats across the islands. Ports recruit up to 12. Members keep their seats when moving. Priority rotates daily. Select a name to give advice.")),
      line(L("每港每天各一次。送粮调拨 2 粮，诊疗用 1 药救 1 人，带徒给同行 1 经验，和解使双方信任各增 4 并休争两天。","One shift per duty per port daily. Ship 2 food, spend 1 herb to treat a patient, teach a colleague for 1 XP, or add 4 trust each and call a two-day truce.")));
    const town=v.living.towns[index],p=v.ports[index],target=Math.max(18,2*(1+Math.floor(town.residents/8)));
    box.append(line(L("本港存粮 ","Local food ")+p.stock[0],L("低于 ","Request below ")+target+L(" 求援，达到 "," · Send from ")+(target+6)+L(" 可送粮",""),L("待诊 ","Waiting ")+p.patients,L("药材 ","Herbs ")+p.stock[2]),
      line(L("至少留 3 药。满 12 人、日产出至少 8 的港口每五天安排 1 人体检，每满 36 人再加 1 人。已有患者优先。","Keep 3 herbs in reserve. Ports with 12+ residents and 8+ daily output schedule one checkup every five days, plus one per 36 residents. Patients come first.")));
    const list=circle.map(m=>[m,s.memorial?s.memorial.ids.indexOf(m.id):m.id]).filter(([,i])=>c.residents[i]?.home===index).sort(([a],[b])=>a.id-b.id);
    if(!list.length)box.append(line(L("次日清晨将招募本港的成年居民。","Local adults volunteer at the next dawn.")));
    const grid=div("neighborGrid");
    for(const [m,i] of list){
      const e=m.diary.at(-1);
      grid.append(div("socPanel",div("lifeHead",villagePortrait(m.id,c.residents[i].job),btn(villagerName(i)+" ↗",()=>view(2,i),"inspectNeighbor")),
        line(L("心愿 ","Goal ")+duties[m.aim]+" "+m.successes+"/"+m.goal,L("体力 ","Energy ")+m.energy+"/3"),
        line("D"+e.day,duties[e.job],e.done?"✓":reasons[e.why])));
    }
    box.append(grid);
  }else if(section===9 && s.memorial){
    const m=s.memorial,jobs=[L("渔农","Fisher"),L("木匠","Carpenter"),L("药师","Herbalist"),L("矿工","Miner")];
    box.append(btn("← "+subjects[2],()=>view(2),"backFamilies"),
      node("h3",L("先民纪念册","Memorial register")+" · "+m.count),
      line(L("最近归档 ","Last recorded ")+"D"+m.last,L("本地出生 ","Born here ")+m.born),
      line(L("遗产传给家人 ","Left to family ")+m.inherited,L("归还港口 ","Returned to ports ")+m.returned),
      line(...m.home.map((total,k)=>harborName(k)+" "+total)),
      line(L("家族成员全部离世至少 30 天后才可归档。这里展示已归档者中最近离世的 32 人。","Families enter the register at least 30 days after their last member dies. The latest 32 deaths on file are shown.")));
    for(const [id,k,job,age,d,gold,heir] of [...m.recent].reverse())box.append(div("socPanel",
      div("lifeHead",villagePortrait(id,job),node("b",registryName(id)+" · "+jobs[job])),
      line("D"+d,harborName(k),L("享年 ","Lived to ")+age),
      line(L("遗赠 ","Estate ")+gold+" → "+(heir==null?harborName(k):registryName(heir)))));
  }else if(section===18){
    box.append(billPanel(v,index,view,action));
  }else if(section===17){
    const catalogue=game.villageInfo.armory,materials=raidOres();
    const bag=q.satchel||{made:Array(30).fill(0),used:Array(30).fill(0),armed:null,revision:0,log:[]};
    const name=n=>L(supplyBook[n][0],supplyBook[n][1]);
    const busy=!!q.party;
    box.append(btn("← "+subjects[6],()=>view(6),"backToRaids"),node("h3",L("远征补给包","Raid satchel")),
      line(L("与战利品工坊共用材料。每种最多存 3 份。制作后自动装入，换下的补给仍在库存。","Shares shards with the trophy workshop. Hold up to 3 each. Crafting arms the new supply and keeps the previous one.")),
      line(L("每场最多用 1 份，条件满足时自动生效。普通攻击足以获胜或效果为零时不消耗。治疗给生命最低的队友，减伤对全队每人有效。","One automatic use per battle. A lethal normal hit or no benefit costs nothing. Healing targets the weakest ally. Block applies to each ally.")),
      line(L("装入 ","Ready ")+(bag.armed==null?L("空","Empty"):name(bag.armed)),L("已用 ","Used ")+bag.used.reduce((a,b)=>a+b,0),busy?L("出征期间锁定","Locked during a raid"):L("可整备","Ready to pack")),
      selector(materials.map((m,j)=>m+" ×"+catalogue.stock[j]),index,17));
    const grid=div("trophyGrid supplyGrid");
    for(let slot=0;slot<6;slot++){
      const item=index*6+slot,have=bag.made[item]-bag.used[item],cost=catalogue.provisions[slot],armed=bag.armed===item;
      const data={kind:"pack",item,revision:bag.revision};
      const title=name(item),price=materials[index]+" −"+cost;
      const card=div("trophyCard supplyCard"+(armed?" inUse":""),supplyArt(item),node("b",title+(armed?" ◆":"")+" ×"+have),
        line(L(supplyBook[item][2],supplyBook[item][3])),
        action(L("制作并装入","Craft & arm")+" · "+cost,"craftSupply",{...data,craft:true},title+"\n"+price+"\n"+L("制作并装入补给包？","Craft and arm this supply?"),busy||have>=3||catalogue.stock[index]<cost),
        action(armed?L("收回","Stow"):L("装入","Arm"),"armSupply",{...data,craft:false},title+"\n"+(armed?L("放回库存？","Return to stock?"):L("换用此补给？","Arm this supply?")),busy||!have));
      card.dataset.supply=item;
      grid.append(card);
    }
    box.append(grid,node("h3",L("实际使用记录","Supply log")));
    if(!bag.log.length)box.append(line(L("尚未使用补给","No supplies used yet")));
    for(const d of [...bag.log].reverse()){
      const titles=[L("增伤","Damage"),L("治疗","Healing"),L("体力","Energy"),L("减伤","Blocked")];
      box.append(div("socPanel supplyLog",node("b",name(d.item)),line("D"+d.day,harborName(d.k),d.boss?L("首领","Boss"):L("守卫","Guard"),L("第 ","Round ")+d.round+L(" 轮","")),
        line(...d.result.flatMap((n,j)=>n?[titles[j]+" +"+n]:[]))));
    }
  }else if(section===16){
    const book=s.forum,offer=game.villageInfo.proposal,stories=forumStories();
    const effects=[...lifeGoods(),L("信任","Trust"),L("繁荣","Prosperity"),L("接诊人数","Treated"),L("遗迹情报","Intel"),
      L("旅人生命","Traveler HP"),L("旅人体力","Energy"),L("外交关系","Standing"),L("工人经验","Worker XP"),
      L("抢修航路","Routes restored"),L("森林","Forest"),L("鱼群","Fish"),L("野果","Berries"),L("半成品","Parts"),
      L("野外药草","Wild herbs"),L("化解积怨","Grievance relief"),L("节省航行步数","Sailing ticks saved"),L("队友情谊","Crew bond")];
    const gain=(e,v)=>effects[e]+" +"+v;
    box.append(btn("← "+subjects[8],()=>view(8),"backToWork"),node("h3",L("岛民公议","Island assembly")+" · D"+era.day),
      line(L("结局后从本地近况选题。暂停并切换到管理模式，选择一项拨款。三个清晨内未表决则自动撤案，不收费。","After the ending, local conditions set the agenda. Pause in Manage mode to fund one proposal. Unfunded motions lapse after three dawns.")),
      line(L("公账 ","Shared gold ")+v.ledger.gold,L("累计拨款 ","Spent ")+(book?.spent||0),L("已见议题 ","Topics seen ")+(book?.offered.filter(Boolean).length||0)+"/"+stories.length));
    const renderMotion=(m,active)=>{
      const [title,body,...paths]=stories[m.n],plans=offer.plans[m.n];
      const panel=div("socPanel "+(active?"openMotion":"oldMotion"),line(harborName(m.k),"D"+m.day,"#"+m.id),node("b",title));
      panel.dataset.motion=m.n;
      if(active) panel.append(node("p",body));
      if(m.vote){
        const [a,d]=m.vote,[price,x,y]=plans[a];
        panel.append(line(paths[a],L("拨款 ","Paid ")+price,L("完成日 ","Due ")+"D"+(d+3)));
        for(let j=0;j<3;j++){
          const e=j?y:x,done=j<m.gains.length;
          panel.append(div("shiftResult"+(done?" settled":""),node("b","D"+(d+j+1)),
            node("span",(done?L("实得 ","Actual "):L("最多 ","Up to "))+gain(e,done?m.gains[j]:offer.limit[e]))))
        }
      }else if(active){
        const p=v.ports[m.k],t=v.living.towns[m.k];
        panel.append(line(L("截止于清晨 ","Deadline at dawn ")+"D"+(m.day+3),L("繁荣 ","Prosperity ")+t.health,L("待诊 ","Patients ")+p.patients),
          line(...lifeGoods().map((name,i)=>name+" "+p.stock[i])),
          line(L("当场从公账付款。每天按实际需求结算，若已无需求则收益为 0，不退款。","Payment is immediate. Actual gains depend on daily needs and can be zero. No refunds.")));
        const cards=div("motionChoices");
        plans.forEach(([price,x,y],a)=>{
          const title=paths[a]+" · "+price+L(" 金"," gold");
          const first=L("首日最多 ","First dawn up to ")+gain(x,offer.limit[x]),then=L("之后两天每天最多 ","Next two dawns each up to ")+gain(y,offer.limit[y]);
          const blocked=p.cash>=1000000-price;
          const button=action(v.ledger.gold<price?L("公账不足","Insufficient gold"):blocked?L("港库已满","Port funds full"):L("通过议案","Fund proposal"),"fundMotion",
            {kind:"vote",serial:m.id,choice:a},[harborName(m.k),title,first,then,L("确认拨款？","Release funds?")].join("\n"),v.ledger.gold<price||blocked);
          cards.append(div("motionChoice",node("b",title),line(first),line(then),button));
        });
        panel.append(cards);
      }else panel.append(line(L("已撤案，未扣款","Lapsed without payment")));
      box.append(panel);
    };
    if(book?.open)renderMotion(book.open,true);
    else box.append(line(v.event===25?L("等待下次提案","Waiting for a new motion"):L("完成主线后开启公议","Finish the story to begin")));
    if(book?.log.length)box.append(node("h3",L("公议记录","Assembly minutes")));
    for(const motion of [...book?.log||[]].reverse())renderMotion(motion,false);
  }else if(section===15){
    const history=s.incidents||{events:[0,0,0,0,0],protected:0,deployments:0,avoided:[0,0,0,0],recent:[],reopen:[0,0,0,0,0]};
    const warnings=game.villageInfo.warnings;
    const {title,threat}=hazardBook();
    const goods=q=>lifeGoods().flatMap((name,i)=>q[i]?[q[i]+" "+name]:[]).join(" · ")||L("无","None");
    const response=[[1,2,4,8,14,16],[1,2,3,8,9,16],[0,2,11,16],[0,1,2,6,8,9,16],[1,3,15]];
    const store=k=>btn(L("本港储备","Local stores")+" ↗",()=>view(14,k),"riskStores");
    box.append(btn("← "+subjects[7],()=>view(7),"backToWorld"),
      node("h3",L("港口预警","Harbor warnings")+" · D"+era.day),
      line(L("结局后预报未来两次清晨的自然灾害。损失为上限。保护可免洪水封航，其他损失降至约三分之一。","After the ending, see the next two dawns. Losses are upper limits. Protection prevents flood closures and cuts other natural damage to about a third.")),
      line(L("战争爆发时，争议港可能额外损失 1 木、3 铜和 8 繁荣，新增 1 名待诊者。生态保护无法阻止封锁。","When war starts, the disputed port may lose 1 wood, 3 ore and 8 prosperity and gain a patient. Protection does not prevent a blockade.")));
    if(!warnings)box.append(node("b",L("主线期间只影响野外资源。","Only wild stocks are at risk during the story.")));
    else if(!warnings.length)box.append(node("b",L("未来两次清晨未预报自然灾害。","No natural hazard forecast for the next two dawns.")));
    for(const [d,k,n] of warnings||[]){
      const due=(Math.floor(tick/360)+d-era.day)*360,until=v.living.habitats[k].protected_until;
      const local=(s.stores||[]).filter(b=>b.k===k&&response[n].includes(b.site)&&b.mode%2===0&&b.made+b.gifts>b.used);
      const ready=local.map(b=>L(depotBook[b.site][2],depotBook[b.site][3])).join(" · ");
      const covered=until>=due;
      const label=covered?L("保护已覆盖","Protected"):until>tick?L("保护将提前到期","Protection expires early"):L("保护两天 · 3 金","Protect for 2 days · 3 gold");
      const card=div("socPanel riskCard"+(covered?" sheltered":""),div("riskHeading",hazardArt(n),div("lifeLines",node("b","D"+d+" · "+harborName(k)+" · "+title(n)),line(threat[n]))),
        line(L("当前可用备品","Ready now"),ready||L("无","None")),
        div("socTabs",action(label,"riskProtect",{kind:"protect",port:k},harborName(k)+" · "+L("公账支付 3 金。保护两天，采集点休养时间增加 90 步。","Pay 3 shared gold for two days of protection. Patches rest an extra 90 ticks."),until>tick||v.ledger.gold<3),store(k)));
      card.dataset.due=d;card.dataset.k=k;
      box.append(card);
    }
    history.reopen.forEach((d,k)=>{if(d>era.day&&!v.ports[k].route)box.append(line(harborName(k),L("洪水封航，预计复航 D","Flood closure until D")+d))});
    box.append(node("h3",L("灾后记录","Impact log")),
      line(...history.events.map((v,i)=>title(i)+" "+v)),
      line(L("保护生效 ","Protected ")+history.protected,L("调用备品 ","Items used ")+history.deployments),
      line(L("累计保住","Saved so far"),goods(history.avoided)));
    if(!history.recent.length)box.append(line(L("暂无港口受灾记录。","No port damage recorded.")));
    for(const r of [...history.recent].reverse()){
      const items=depotBook.flatMap((row,j)=>r.aid&(1<<j)?[L(row[2],row[3])]:[]).join(" · ");
      const entry=div("socPanel riskReceipt",div("riskHeading",hazardArt(r.kind),node("b","D"+r.day+" · "+harborName(r.k)+" · "+title(r.kind)+(r.sheltered?L(" · 已保护"," · Protected"):""))),
        line(L("损失","Lost"),goods(r.lost)),line(L("保住","Saved"),goods(r.saved)),
        line(L("繁荣 −","Prosperity −")+r.decline,L("待诊 +","Patients +")+r.patients),
        line(L("动用备品","Supplies used"),items||L("无","None")));
      if(r.closed)entry.append(line(L("洪水曾导致封航","Route closed by flooding")));
      entry.dataset.day=r.day;entry.dataset.k=r.k;entry.append(store(r.k));box.append(entry);
    }
  }else if(section===14){
    const k=index,goods=lifeGoods(),stock=v.ports[k].stock,town=v.living.towns[k],plans=game.villageInfo.reserves;
    const local=(s.stores||[]).filter(b=>b.k===k),busy=local.some(b=>b.status===0),floor=[Math.max(18,2*(1+Math.floor(town.residents/8))),9,9,6];
    const tabs=[L("本港设施","Built here"),L("粮仓与物资","Supplies"),L("野外与防灾","Habitats"),L("救助与教育","Relief"),L("社区与航运","Community")];
    const modes=[L("自动","Auto"),L("只存","Fill only"),L("只用","Use only"),L("封存","Seal")];
    const states=[L("施工中","Building"),L("空仓","Empty"),L("余量不足","Short of surplus"),L("入库","Stocked"),L("已发放","Released"),L("封存","Sealed"),L("援助入库","Aid received"),L("待命","On hand")];
    const tab=islandView.group??(local.length?0:1);
    islandView.group=tab;
    const open=i=>{islandView.group=i;showDeck(10)};
    const total=local.reduce((acc,b)=>acc+b.made+b.gifts-b.used,0);
    box.append(btn("← "+subjects[3],()=>view(3,k),"backToTown"),
      btn(L("查看港口预警","Harbor warnings")+" ↗",()=>view(15),"openWarnings"),
      node("h3",L("城镇储备","Public stores")+" · "+local.length+"/8 · "+L("备品 ","Goods ")+total),selector(ports,k,14),
      line(...goods.map((g,j)=>g+" "+stock[j]+" / "+floor[j])),
      line(L("上方为库存 / 生产保留量。清晨先按需发放，未发放时可用余料制备 1 份。每座最多存 4 份。","Stock / production floor. At dawn, release one item if needed or make one from surplus. Each store holds four.")),
      line(L("每港 8 块永久用地，每次建 1 座。建造直接用港口木材与铜矿。封存时停止收发。","Eight permanent plots per port. Build one at a time with local wood and ore. Sealing stops all deposits and releases.")),
      div("socTabs depotTabs",...tabs.map((label,i)=>btn(label,()=>open(i),i===tab?"on":"depotGroup"))));
    const grid=div("depotGrid");
    for(const [n,row] of depotBook.entries()){
      const b=local.find(x=>x.site===n);
      if(tab?Math.floor(n/8)!==tab-1:!b)continue;
      const [wood,ore,days,a,z]=plans[n],title=L(row[0],row[1]),product=L(row[2],row[3]),cost=wood+" "+goods[1]+" · "+ore+" "+goods[3];
      const counts=goods.map((_,j)=>+(a===j)+(z===j));
      const bill=goods.flatMap((g,j)=>counts[j]?[g+" ×"+counts[j]]:[]).join(" + ");
      const short=goods.flatMap((g,j)=>counts[j]&&stock[j]<floor[j]+counts[j]?[g+" "+(floor[j]+counts[j]-stock[j])]:[]);
      const card=div("depotCard"+(b?" established":""),div("depotCaption",depotArt(n),div("lifeLines",node("b",title),line(product+(b?" · "+(b.made+b.gifts-b.used)+"/4":"")))),
        node("span",L(row[4],row[5])),line(bill+" → "+product));
      card.dataset.depot=String(n);
      if(n>=16&&n<=22)card.append(line(L("自动模式预留 1 格接收来信余援","Auto keeps 1 slot for unused letter aid")));
      if(b){
        if(!b.status)card.append(node("b",states[0]+" · D"+(b.start+days)));
        else{
          card.append(line(states[b.status],L("制作 ","Made ")+b.made,L("援助 ","Aid ")+b.gifts,L("发放 ","Used ")+b.used));
          if(b.used)card.append(line(L("上次发放 ","Last release ")+"D"+b.last));
          if(b.mode<2&&b.made+b.gifts-b.used<(b.mode===0&&n>=16&&n<=22?3:4)&&short.length)card.append(line(L("补货还缺 ","To restock, need ")+short.join(" · ")));
          card.append(div("depotModes",...modes.map((m,j)=>action(m,"depotMode"+(j===b.mode?" on":""),{kind:"reserve",port:k,site:n,revision:b.revision,mode:j},title+" · "+m+"?",j===b.mode))));
        }
      }else{
        const blocked=busy?L("施工队忙碌","Crew busy"):local.length>=8?L("用地已满","No plots left"):stock[1]<wood||stock[3]<ore?L("建材不足","Need materials"):"";
        card.append(line(cost,days+L(" 天"," days")),action(blocked||L("建造","Build"),"startDepot",{kind:"reserve",port:k,site:n,revision:0,mode:0},
          harborName(k)+" · "+title+"\n"+cost+"\n"+L("占用一块永久用地，确认开工？","Use one permanent plot and start construction?"),!!blocked));
      }
      grid.append(card);
    }
    if(!grid.childElementCount)box.append(line(L("本港尚未建设，选择分类查看方案。","Choose a category to plan your first store.")));
    box.append(grid);
  }else if(section===13){
    const hero=index,arm=q.armory||{owned:0,equipped:Array(9).fill(null),revision:0};
    const held=arm.equipped[hero],catalog=game.villageInfo.armory;
    const names=trophyBook.map(row=>L(row[0],row[1]));
    const material=raidOres();
    box.append(btn("← "+subjects[6],()=>view(6,hero),"backToRaids"),
      node("h3",L("战利品工坊","Trophy workshop")),
      line(L("守卫胜利 +1，首领胜利 +3。每处遗迹有自己的材料。最早的胜场也计入，重做同一件装备不会增加副本。","Earn 1 shard per guard or 3 per boss at that ruin, including past wins. Each piece is unique.")),
      line(L("每人一个装备位。只有出战的佩戴者为全队提供加成。治疗在敌人反击后作用于生命最低的队友。","One slot per hero. Only deployed wearers help the team. Healing goes to the weakest ally after a counterattack.")),
      selector(s.heroes.map((_,i)=>islanderName(i)+(arm.equipped[i]!=null?" ◆":"")),hero,13));
    const busy=!!q.party;
    const wearer=islanderName(hero);
    const summary=div("socPanel trophyHero",node("b",wearer+" · "+(held==null?L("空位","Empty slot"):names[held])),
      line(busy?L("已出发，返回后才能更换","Wait for the crew to return"):L("可在休整期暂停并更换，替换下来的装备回到工坊。","Pause between raids. Replaced items return to the workshop.")));
    if(held!=null)summary.append(action(L("卸下","Remove"),"removeTrophy",{kind:"equip",hero,item:held,revision:arm.revision,craft:false},
      wearer+" · "+L("卸下","Remove")+" "+names[held]+"?",busy));
    box.append(summary);
    material.forEach((shard,k)=>{
      const have=catalog.stock[k];
      box.append(node("b",harborName(k)+" · "+shard+" ×"+have),line(L("守卫 ","Guards ")+q.cleared[k],L("首领 ","Bosses ")+q.bosses[k]));
      const grid=div("trophyGrid");
      catalog.cost.forEach((cost,i)=>{
        const item=k*5+i,owner=arm.equipped.indexOf(item),owned=!!(arm.owned&(1<<item)),row=trophyBook[item];
        const label=owner>=0?islanderName(owner)+" ◆":owned?L("佩戴","Equip"):L("打造并佩戴","Craft & equip")+" · "+cost;
        const prompt=wearer+" ← "+names[item]+(owned?"":"\n"+shard+" −"+cost)+(held==null?"":"\n"+L("替换 ","Replace ")+names[held])+"?";
        const card=div("trophyCard"+(owner===hero?" inUse":""),trophyIcon(item),node("b",names[item]),line(L(row[2],row[3])),
          action(label,"useTrophy",{kind:"equip",hero,item,revision:arm.revision,craft:!owned},prompt,busy||owner>=0||(!owned&&have<cost)));
        card.dataset.item=String(item);
        if(owner>=0&&owner!==hero)card.append(btn(L("前往卸下","Go to wearer")+" ↗",()=>view(13,owner),"ownerLink"));
        grid.append(card);
      });
      box.append(grid);
    });
  }else if(section===12){
    const book=s.mail||{},l=book.pending,offer=game.villageInfo.dispatch,letters=harborLetters();
    const labels=[...lifeGoods(),L("港口信任","Trust"),L("城镇健康","Town health"),L("接诊人数","Patients treated"),L("遗迹情报","Scouting"),L("旅人生命","Traveler HP"),L("旅人体力","Traveler energy"),L("当地外交关系","Local standing"),L("居民经验","Worker XP")];
    labels.push(...depotBook.slice(16,23).map(row=>L(row[2],row[3])));
    const effect=([e,n])=>labels[e]+" +"+n;
    box.append(btn("← "+subjects[8],()=>view(8),"backToWork"),node("h3",L("港口来信","Port letters")));
    if(l&&offer){
      const [title,body]=letters[l.n],closed=!offer.open;
      const entry=div("socPanel harborLetter",line(harborName(l.k),"D"+l.posted+" · #"+l.serial),node("b",title),node("p",body));
      const path=l.reply?.[0];
      const {gold,good,qty,effects}=offer;
      const amount=v.ledger[["food","wood","herb","ore"][good]],goods=lifeGoods()[good];
      const costs=[gold+L(" 金"," gold"),goods+" ×"+qty];
      if(path!=null){
        entry.append(line(L("已付 ","Paid ")+costs[path],L("等待回信","Awaiting reply")+" · D"+(l.reply[1]+2)),line(L("预计最高 ","Up to ")+effect(effects[path])));
      }else{
        entry.append(line("D"+era.day,L("截止于第 ","Deadline at dawn on day ")+(l.posted+4)+L(" 天清晨",""),L("两天后回信","Reply in two days")),
          line(L("公账 ","Shared ")+v.ledger.gold+L(" 金"," gold"),goods+" ×"+amount,closed?L("封航，仅可拨款","Route closed · Funding only"):L("通航","Open")),
          line(L("预计上限 · 若已无需援助，则尝试增加 1 点信任。","Maximum gains. If the need passes, the port can gain 1 trust instead.")));
        const data={kind:"reply",serial:l.serial};
        costs.forEach((cost,i)=>{
          const now=offer.current[i],cap=effects[i][1];
          const text=cost+" → "+effect(effects[i])+" · "+(now?L("当前可用 ","Useful now ")+now+"/"+cap:L("目前无需求","No current need"));
          entry.append(action(text,i?"mailGoods":"mailGold",{...data,choice:i},title+"\n"+text+"\n"+L("现在从公账支付，两天后查看实际成果？","Pay from shared stores now and check back in two days?"),i?closed||amount<qty:v.ledger.gold<gold||!offer.room));
        });
        entry.append(action(L("谢绝 · 不扣款","Decline · No cost"),"mailDecline",{...data,choice:2},L("谢绝这封来信？","Decline this letter?")));
      }
      box.append(entry);
    }else box.append(line(L("下次收信日","Next mail day"),"D"+(era.day+6-(era.day+4)%6),L("无人回复不扣款","No charge for unanswered letters")));
    box.append(line(L("拨款 ","Funded ")+(book.paid||0),L("交货 ","Supplied ")+(book.supplied||0),L("谢绝 ","Declined ")+(book.declined||0),L("过期 ","Expired ")+(book.expired||0)));
    for(const r of [...book.recent||[]].reverse()){
      const a=r.letter,story=letters[a.n],choice=a.reply?.[0];
      const note=r.effect?.[0]>=12?L("需求已满足，转入城镇储备。","Need met. Aid went to public stores."):r.fallback?L("需求已变，港口收下了这份心意。","The need passed. The harbor acknowledges your help."):r.effect?story[2+choice]:choice===2?L("已谢绝","Declined"):L("未答复","Unanswered");
      const row=div("socPanel harborReceipt",line("D"+r.day,harborName(a.k),story[0]),node("b",note));
      if(r.effect?.[0]>=12)row.append(btn(L("查看储备","View stores")+" ↗",()=>view(14,a.k),"letterStores"));
      if(r.effect)row.append(line(choice?L("交货","Supplied"):L("拨款","Funded"),effect(r.effect)));
      box.append(row);
    }
  }else if(section===8){
    box.append(askLink());
    const motion=s.forum?.open;
    const lane=s.bills?.active.findIndex(b=>b&&b.payment==null)??-1;
    box.append(btn(L("商船货单","Freight orders")+(lane>=0?" ◆":"")+" ↗",()=>view(18,Math.max(0,lane)),"openBills"));
    box.append(btn("◆ "+L("岛民公议","Island assembly")+(motion?" · "+forumStories()[motion.n][0]+" · "+(motion.vote?L("执行中","Underway"):L("待表决","Open")):"")+" ↗",()=>view(16),"openForum"));
    const letter=s.mail?.pending;
    box.append(btn("✉ "+L("港口来信","Port letters")+(letter?" · "+harborName(letter.k)+" · "+(letter.reply?L("等待回信","In progress"):L("待回复","Pending")):"")+" ↗",()=>view(12),"readDispatch"));
    const r=s.requests;
    const {titles,work,quantities,targets}=requestBook();
    const a=r.open;
    box.append(node("h3",L("委托告示板","Request board")),
      line(L("每三天征集一次，六天内完成。可直接交货或先接单，成果在清晨统计。","New postings every three days. Deliver now or accept a project. Progress updates at dawn. Claim within six days.")));
    if(a){
      const {serial,kind:n,port:k,accepted}=a,p=v.ports[k],i=n%4,qty=quantities[n],need=lifeGoods()[i]+" × "+qty;
      const count=v.ledger[["food","wood","herb","ore"][i]],data={kind:"public_work",serial};
      const reward=L("金 · 好感 +"," gold · Trust +");
      box.append(div("socPanel",
        node("b","#"+serial+"　"+titles[n]+" · "+harborName(k)),
        line("D"+era.day,L("截止于第 ","Expires at dawn on day ")+(a.posted+6)+L(" 天清晨","")),
        line(L("委托方资金 ","Port gold ")+p.cash,L("另已预付 8 金","8 gold held for payment"),p.route?"✓":L("航线中断","Route closed")),
        line(L("公仓持有 ","Shared stock ")+lifeGoods()[i]+" × "+count),
        action(need+" → 5"+reward+1,"workSupply",{...data,route:0},L("从公仓交付 ","Deliver from shared stock ")+need+L(" 并结案？"," and close this request?"),count<qty||!p.route),
        node("b",work[n]+"　"+r.progress+" / "+targets[n]),
        accepted?action(L("结算","Claim")+" · 8"+reward+2,"workClaim",{...data,route:2},L("提交成果，领取 8 金？","Report progress and collect 8 gold?"),r.progress<targets[n]||!p.route):
          action(L("接单","Accept project")+" · 8"+reward+2,"workAccept",{...data,route:1},L("从现在开始统计，仍可改用物资交付。","Start tracking now? You can still deliver supplies.")),
        btn(L("前往","Go to")+" · "+subjects[[0,0,0,6,1,0,2,6,2,2,6,0][n]],()=>view([0,0,0,6,1,0,2,6,2,2,6,0][n],n===1||n===2?k:0),"workLink")));
    }else box.append(line(L("等待有资金且通航的港口发布新委托","Waiting for a funded port with an open route"),"D"+(era.day+3-(era.day+2)%3)));
    box.append(node("h3",L("结案簿","Receipts")),line(L("已完成 ","Completed ")+(r.serial-r.expired-Number(!!a)),L("已过期 ","Expired ")+r.expired));
    for(const [serial,n,k,project,d] of [...r.recent].reverse())box.append(div("socPanel",node("b","D"+d+" · #"+serial+"　"+titles[n]),
      line(harborName(k),project?L("成果 · +8 金","Project · +8 gold"):L("交货 · +5 金","Supplies · +5 gold"))));
  }else{
    const labels=[L("中标","Contract"),L("到港","Delivery"),L("加工","Processing"),L("成为好友","Friendship"),L("争执","Dispute"),L("恋爱","Dating"),L("结婚","Marriage"),L("出生","Birth"),L("成年","Adulthood"),L("和解","Truce"),L("升为城镇","Town charter"),L("选举","Election"),L("临时政策","Mandate"),L("旅人加入","New traveler"),L("改变心愿","New wish"),L("修港","Pier repaired")];
    box.append(line(L("最近 72 条事件，点击查看当事人或港口。","Latest 72 events. Select a person or port for details.")));
    for(const e of [...s.history].reverse()){
      const {kind:n,a,b,k}=e;
      const text=n<2?firms[a]+" · "+e.value+L(" 金"," gold"):n===2?products[k]:n<10?
        (n===7?villagerName(e.value):villagerName(a)+(a===b?"":" / "+villagerName(b))):n===10?"✦":n<13?parties[a]+" · "+policies[b]:islanderName(a);
      box.append(btn("#"+e.tick+" · "+harborName(k)+" · "+labels[n]+" · "+text,()=>n<=2?view(0,k):n<10?view(2,n===7?e.value:a):n<13?view(3,k):view(1,a),"socStory"));
    }
  }
}
function matchesDisabled(box,cls,disabled){
  for(const row of box.children)for(const b of row.children)if(b.className===cls)b.disabled=disabled;
}

// The square uses the same fractional scale and seasonal light as the harbor.
function districtLife(c,x,y,k,island,night,now,front){
  const villages=game.voyage?.living?.villages,s=villages?.society;
  if(!s||k<2)return;
  const j=island-1, o=s.offices[j], built=villages.districts[j].built, e=s.era;
  const time=game.speed&&!reduced?now:0, wind=game.storm?2:1;
  const winter=game.climate?.index===3;
  const flag=["#67dfae","#f3b868","#c6a1ed"][e.control[j]]||"#fff4b9";
  const base={b:"#302937",d:"#714537",w:"#ffe6ae",l:night?"#fff39c":"#30667a",r:flag,
    f:winter?"#eef5fa":"#f4b74d",g:winter?"#93c6d3":"#59804c",h:"#a3ce5c",s:"#ffa987",p:"#df6046"};
  const put=(dx,dy,rows,pal=base,z=k)=>sprite(c,rows,pal,Math.round(x+dx*k),Math.round(y+dy*k),z);
  const tile=(dx,dy,w,h,color)=>rect(c,x+dx*k,y+dy*k,w*k,h*k,color);
  if(!front){
    const roof=["#c55d42","#42b7aa","#5185bc","#c48741","#b46091"][j];
    const townPal={...base,p:roof,m:winter?"#c4e3ee":["#efa657","#93e7cb","#89c9dd","#edc477","#eea3b2"][j]};
    const wards=villages.districts[j].wards||0;
    if(wards){
      for(let n=0;n<wards;n++){
        const side=n%2===0?-1:1;
        const dx=side*(10+Math.floor(n/2)*4),dy=-14-(n%3)*2;
        const top=dy-8-(n%2)*3;
        tile(dx-3,top,7,1-top,base.b);
        tile(dx-2,top+1,5,-top-1,night?"#695775":"#e6ad71");
        for(let r=top+2;r<dy+4;r+=3){
          tile(dx-2,r,2,2,base.l);tile(dx+1,r,1,2,base.l);
          tile(dx-2,r+2,5,1,base.d);
        }
        for(let r=0;r<5;r++)tile(dx-4+r,top-r,9-2*r,1,r===4?base.b:r%2?townPal.m:roof);
      }
    }
    // Stone terraces step down to the main road. Each island has its own skyline.
    if(o.town){
      for(let r=0;r<5;r++){
        tile(-21+r,-r*4,43-2*r,4,r%2?"#ad8058":"#b88b61");
        for(let a=-20+r;a<20-r;a+=4)tile(a,-r*4+1,3,1,"#e8bd81");
      }
      const spires=[
        [".....b.....","....bmb....","...bmppb...","..bmppppb..",".bmppppppb.","bmmmmmmmmmb",".bwblwlbwb.",".bwblwlbwb."],
        [".....g.....","....ghg....","..bgggggb..",".bmpmppppb.","bmmmmmmmmmb",".bwlwlwlwb.",".bwwwwwwwb.",".bwlwlwlwb."],
        [".b.b.b.b.b.",".bmbmbmbmb.",".bpppppppb.",".bmmmmmmmb.",".bwwlwlwwb.",".bwwlwlwwb.",".bwwwwwwwb.",".bwwlwlwwb."],
        ["....bbb....","....bfb....","...bmmmb...","..bmppppb..","bbmppppppbb","bmmmmmmmmmb",".bwlwlwlwb.",".bwwwwwwwb."],
        [".....f.....","....bmb....","..bbmppbb..",".bmppppppb.",".bmppppppb.","..bmmmmmb..","..bwlwlwb..","..bwwwwwb.."]
      ];
      put(-6,-24,spires[j],townPal);
      put(-6,-16,[".bwwwwwwwb.",".bwlwlwlwb.",".bwwwwwwwb.",".bdddddddb."],townPal);
      for(const a of [-22,20]){
        tile(a,-7,1,8,"#50343b");
        tile(a-1,-7,3,3,night?"#fff78e":roof);
        tile(a-1,-8,3,1,"#493139");
        if(night)for(const n of [3,5,8])tile(a-n,-6-n,2*n+1,2*n,"#ffe05a16");
      }
    }
    tile(-17,0,35,3,winter?"#d3e4e9":"#ad7447");
    tile(-17,0,35,2,winter?"#fffaf0":"#f2c681");
    for(let n=-16;n<17;n+=4)tile(n,(n+16)%3*.5,2,.55,"#9362447a");
    if(built[1]){
      for(let row=0;row<3;row++){
        tile(-20,-9+row*3,10,3,"#724636");
        for(let n=0;n<5;n++)put(-20+n*2,-9+row*3,[".f","fg","gh"]);
      }
      put(-21,-12,[".d...d...d","wwwwwwwwww",".d...d...d"]);
    }
    if(o.town){
      put(10,-17,["....b....","...bfb...","..bfrfb..",".bfrwrfb.","bfffffffb",".bwwwddb.",".bwlwlwb.",".bwwwwwb.",".bwlwlwb.",".bwwwwwb.","bbbbbbbbb"]);
      const p=Math.floor(time*wind/260)%2;
      put(14,-22,p?["brrr..","brrrrr","b..rr.","b.....","b....."]:["b..rrr","brrrr.","brr...","b.....","b....."]);
    }
    return;
  }
  if(e.charters?.realms.some(r=>r.seat===j)){
    put(-19,-34,[".f..f..f.",".ff.f.ff.",".fffffff.",".fbbfbbf.",".fffffff.",".bbbbbbb."],{b:base.b,f:"#ffd76c"});
    if(time&&Math.floor(time/410)%4===1)tile(-17,-36,1,1,"#fffce8");
  }
  if(o.town){
    put(9,-7,[".bbbbbbbb.","bprwprwprb","bprwprwprb",".dddddddd.",".d.fgh..d.",".dssssssd.",".bbbbbbbb."]);
    if(e.relations.some(r=>r.zone===j&&r.war))put(-2,-23,["w...w",".wpw.","..b..",".dbd.","d...d"]);
  }
  if(k>=3&&!night&&!game.storm){
    const count=Math.min(3,Math.floor(game.voyage.living.towns[j].residents/6));
    for(let n=0;n<count;n++){
      const phase=(time/(2400+n*700)+j*.4+n*.66)%2;
      const pos=-13+Math.round(26*Math.abs(phase-1));
      const step=Math.floor(time/170+n)%2;
      put(pos,-2+n*.45,[".bbb.","bfffb",".ssb.",".rrr.","drrrd",step?".b.b.":"..bb."],
        {...base,r:["#477c86","#ca6051","#5d5785"][n]},Math.max(1,Math.round(k*.65)));
    }
  }
  if(!game.storm&&!night&&built[1]&&k>=3){
    const a=time*wind/340;
    for(let i=0;i<4;i++){
      const theta=a+i*Math.PI/2;
      for(let n=1;n<=4;n++)tile(-16+Math.cos(theta)*n,-14+Math.sin(theta)*n,1,1,n===1?"#865440":"#ffefba");
    }
    tile(-16,-14,1,1,"#683831");
  }
}
function drawRuinFight(now,w,h){
  const p=game.voyage?.living?.villages?.society?.era.quest.party;
  if(!p)return;
  const site=game.sites.find(s=>s.kind==="ruin"&&s.island===p.k+1);
  const [x,y]=point(site.pos);
  if(x<-90||x>w+90||y<-90||y>h+90)return;
  const k=scale>=22?3:scale>=14?2:1;
  const active=game.speed&&!reduced,t=active?now:0;
  const i=p.boss?p.k:5;
  // Each mask runs from the left silhouette to the spine, including the middle pixel.
  const mask=[
    ["..b........",".brb.......","bfrb..b...f","bfrb.brb.bf","brdb.bfrbrf","brdb.brrrrr",".bb.bbrrrrf","...bbrrrwbb","..brdrbbfwb",".bbbdrrbbbd","brb.bddrfrf","bb.brbddrrf","..brb.bdddd",".bdb.brbb.b",".bb.bdb....","....bb....."],
    ["b.........b","brb......bf","bwrb....bfr",".bfrb...brd",".brfrb.bbrf","..brfrbbfrf","..bdrfrbrbr","..bbdrfbrwb","bbrrfrfbrbw",".brfrbbrdrf","..brdb.bbrf","...bd.brbbr","....b.br.bf",".....brb.bb",".....bb..bf","..........b"],
    ["......b...b","....bbfbbbf","....brrfrfr","....bfddddb",".bb.bdrwwrr","bfrbbdrrbbb","brrrbbddrrd","brfrbrbbddd","brrdbrrrbbf","bdddbrrrbfw","brfrbbdrbbf","bdddb.bbrrd",".bbb..brddd",".....brrb.b",".....bddb..","....bbbbbb."],
    ["...b...b...",".b.br.bh..b",".brbhrbhb.f","..brhrbbrbf","bb.bbrbrrrf","bhrb.bfrhrf",".brhbrbrbbb","..bbrrbrwwd",".bhrrrdrbbr","bhrbbrdrddd","bb..brbrrbf","...bdbbdrfw","...bb.bhrbf",".....brbdrd","....bhb.brb","....bb..bb."],
    [".b....b....",".brb..brb.b","..brb.brrbf","..bfrbbfrfr","...brrbrrrf","...bdrfrbbb","....bdrbwwf","..bb.bdrbbd",".brb..bdrfr","bfrb.brrbrf","brb.brrb.bf","bdrbbrb.bdr",".bdrbb.brrf","..bbdrbrrdd","....bbddrrr","......bbbbb"],
    [".......bbb.","......brrfb",".....brfrrr","....brrrfff","....bbrbbbb","....bdrbwwf","...bbrdrbbd","..brfbrdddr","..brrbrffrf","..bddbbrrrf","...bb.bdddr",".....brrb.b",".....bbbb.."]
  ][i];
  const colors=[
    ["#ed5841","#8e3244","#ffae37","#ffdf7e"],["#259ec2","#33468c","#7fe4ed","#dbffff"],
    ["#9a80bc","#524672","#ffb961","#ffee91"],["#53a46b","#214d50","#dfb744","#a9e75a"],
    ["#855cd3","#503280","#f491c7","#fce0ff"],["#a27b58","#603e46","#ffd173","#ffea86"]
  ][i];
  const [r,d,f,hue]=colors;
  const pal={b:"#201d35",r,d,f,w:"#fff9db",h:hue};
  const drift=Math.round(Math.sin(t/310)*(i===1||i===4?1.5:.6));
  const base=Math.round(y-7*k), top=base-(mask.length+drift)*k;
  const px=(u,v,width,height,col)=>rect(ctx,Math.round(x+u*k),Math.round(base+v*k),width*k,height*k,col);
  // Dark ground, rising motes and a rotating, broken summoning ring.
  for(let j=-3;j<=3;j++){
    const half=12-j*j;
    px(-half,j,2*half,1,"#211831ac");
  }
  for(let n=0;n<48;n++){
    const a=n*Math.PI/24+t/950;
    px(Math.cos(a)*12,Math.sin(a)*3,1,1,n%4?f:hue);
  }
  for(let n=0;n<10;n++){
    const age=(t/108+n*7)%16;
    px((n%2?1:-1)*(10+n%4+Math.sin(age/3)),-age,1,1,n%2?hue:f);
  }
  const rows=mask.map(row=>{const side=row.padEnd(11,".");return side+[...side.slice(0,-1)].reverse().join("");});
  sprite(ctx,rows,pal,Math.round(x-10.5*k),top,k);
  // A crown and separate health pips distinguish a guardian from its sentinel.
  const bar=top-5*k;
  rect(ctx,x-11*k,bar,22*k,3*k,"#201d35");
  rect(ctx,x-10*k,bar+k,20*k*Math.min(1,p.hp/p.max_hp),k,p.boss?"#ff6559":"#ffc667");
  for(let n=-1;n<=1;n++)rect(ctx,x+5*n*k,bar+k,1,k,"#40324d");
  if(p.boss)sprite(ctx,["f.h.f","fffff",".fff."],pal,Math.round(x-2.5*k),bar-3*k,k);
  const tell=p.boss&&game.voyage.living.villages.society.era.quest.signals?.active;
  if(tell){
    const rows=[
      ["..ff..ff..",".f..ff..f.","f..f..f..f",".ff....ff.","..ffffff.."],
      ["....ff....","...ff.....","..ffffff..",".....ff...","....ff...."],
      ["...ffff...","..f....f..","..f.ww.f..","..f....f..","...ffff..."],
      ["..f....f..","..ff..ff..","....ff....","...ffff...",".....f...."],
      ["....fff...","...ff.....","..ff......","...ff.....","....fff..."]
    ][p.k];
    const blink=game.villageInfo?.maneuvers?.[tell.topic][0]===p.round+1;
    const j=active&&blink?Math.floor(t/270)%2:0;
    const y0=bar-(7+j)*k;
    for(const side of [-1,1]){
      const x0=x+(side*10-5)*k;
      rect(ctx,x0-k,y0-k,12*k,7*k,"#201d35");
      sprite(ctx,rows,{f:blink?"#ffac55":hue,w:"#fff"},Math.round(x0),Math.round(y0),k);
    }
  }
  if(p.round&&active&&p.next-game.tick<=12&&p.next>=game.tick){
    const step=1-(p.next-game.tick)/12;
    for(let n=0;n<7;n++){
      const a=Math.max(0,step-n/28);
      const dx=(p.round%3-1)*8*a+Math.sin(a*Math.PI)*[4,-6,0,7,-4,2][i];
      px(dx,-7+12*a,2,2,n===0?"#fff":n<4?f:r);
    }
  }
}

const pilotTitles=[
  ["苇湾初灯","Reedbank light"],["浅滩药箱","Shallows clinic"],["旧船归路","The wreck's way home"],
  ["双钟礁","Twin bells"],["穿林支流","Timber creek"],["矿车渡口","Copper crossing"],
  ["商队急流","Trader's race"],["白帆转角","The white sail"],["折桅湾","Broken mast bay"],
  ["绕道还愿","A promise kept"],["狼迹岬","Wolftrack point"],["回声窄门","Echo narrows"],
  ["林哨水闸","Watchman's lock"],["工匠夜渡","Night ferry"],["浮桥药船","Pontoon rescue"],
  ["祭坛潮尺","Shrine tide gauge"],["三灯议港","Three lights"],["领航的继承人","The pilot's heir"]
];
let pilotView={id:null,chart:0},pilotBusy=false;
const pilotLit=(b,n)=>Math.floor(b.lights/2**n)%2===1;
function pilotPaint(canvas,c,track){
  const ctx=canvas.getContext("2d"),b=c.boat,grid=c.board;
  const pal={d:"#10283a",t:"#247981",s:"#54bdbb",w:"#fff5cf",f:"#f7b24d",r:"#e66247",b:"#995335",
    g:"#4f765e",l:"#a2cc79",q:"#9f9178",h:"#38ebcc",p:"#ffdf6d",a:"#8de3da"};
  canvas.width=336;canvas.height=288;
  ctx.imageSmoothingEnabled=false;
  const next=(c.phase+b.turn+1)%4;
  for(let i=0;i<42;i++){
    const x=i%7*48,y=Math.floor(i/7)*48,t=grid[i];
    const patch=(u,v,w,h,col)=>rect(ctx,x+u,y+v,w,h,col);
    const stamp=rows=>sprite(ctx,rows,pal,x+24-Math.floor(rows[0].length*1.5),y+24-Math.floor(rows.length*1.5),3);
    patch(0,0,48,48,"#134058");patch(1,1,46,46,["#1a576f","#1a5a70","#1b6075"][(i*19+i%7)%3]);
    for(let j=0;j<4;j++){
      const u=4+(i*19+j*23)%32,v=4+(i*13+j*11)%37;
      patch(u,v,6,2,"#317d90");patch(u+6,v-2,3,2,"#317d90");
    }
    if(t==="#"){
      patch(3,10,42,30,"#58b5ab");patch(10,4,28,41,"#58b5ab");
      stamp([".....ddd.......","...ddlllddd....","..dlggggllld...","..dggdddgggdd..",".dgddqqqddglld.","dddqqwwqqqddgd.","dqqwwqqbbqqdgd.","dqqqbbqddbbqd..",".dbbbdddbbddd..","..dddddddddd...","..aassssaaaaa.."]);
    }else if(t==="~"){
      patch(1,1,46,46,next<2?"#967048":"#21888c");
      for(const offset of [10,21,32])sprite(ctx,["..aa....aa...","aa..aaaa..aa."],pal,x+5,y+offset,3);
      if(next<2){patch(4,37,40,5,"#704f3b");patch(5,5,38,4,"#c89b63");}
    }else if(t==="H"){
      stamp(["....rrr.....","...rrrrr....","..ddddddd...","..dwpppwd...","..dwwwwwd...","...drrrd....","...dwwwd....","...drrrd....","..dwwwwwd...","..dwwdddwwd.",".ddqqqqqqdd.","dggggggggggd","aaaaaaaaaaaa"]);
    }else if(t==="B"){
      const on=pilotLit(b,i);
      stamp(on?["....p....",".p..w..p.","..ppwpp..","..pwwwp..","..ppwpp..","...dhd...","...dhd...","..dwwwd..",".dhhhhhd.","ddddddddd","..aaaaa.."]:
        ["....d....","...dfd...","..dfffd..","..dfffd..","...drd...","...drd...","..dwwwd..",".drrrrrd.","ddddddddd","..aaaaa.."]);
    }else if(t==="R"&&!b.rescued){
      stamp(["....ddd....","..ddwwwdd..",".drwwwrrrd.",".drrdddrwd.","dwwd...dwwd","dwwd...dwwd",".dwrdddrrd.",".drrrwwwrd.","..ddwwwdd..","....ddd...."]);
    }else if(t==="K"&&!b.key){
      stamp(["..dddd.....",".dppppd....","dppddppdddd","dpd..dppppd","dppddpppppd",".dppppddpdd","..dddd.dp.d"]);
    }else if(t==="L"){
      for(const u of [4,36]){patch(u,6,8,37,"#513836");patch(u,6,8,6,"#f7c17a");}
      if(!b.key)for(let u=10;u<=35;u+=6)patch(u,14,5,20,"#c08155");
    }else if("^>v<".includes(t)){
      ctx.save();ctx.translate(x+24,y+24);ctx.rotate("^>v<".indexOf(t)*Math.PI/2);
      sprite(ctx,["....w....","...www...","..wwwww..",".www.www.","wwww.wwww","...www...","...www...","...www..."],pal,-13,-12,3);ctx.restore();
    }else if(t==="S"){patch(10,22,28,4,"#68a5ac");patch(22,10,4,28,"#68a5ac");}
    if(c.moves.includes(i)&&b.pos!==i){
      for(const u of [3,36])for(const v of [3,36]){
        patch(u,v===3?3:42,9,3,"#fff6bb");patch(u===3?3:42,v,3,9,"#fff6bb");
      }
    }
  }
  let pos=grid.indexOf("S");
  for(const a of track){
    if(grid[pos]===".")rect(ctx,pos%7*48+21,Math.floor(pos/7)*48+21,6,6,"#86d4d1");
    pos+=[-7,1,7,-1,0][a];
  }
  const x=b.pos%7*48,y=Math.floor(b.pos/7)*48;
  ctx.fillStyle="#09203099";ctx.fillRect(x+1,y+1,46,46);
  sprite(ctx,["......drrrr..",".....wd......","....wwd.w....","...wwwd.ww...","..wwwwd.www..",".wwwwwd.wwww.","wwwwwwd......","......d......","dfffffffffffd",".dbbbbbbbbbd.","..ddddddddd..","..aaaaaaaaa.."],pal,x+5,y+5,3);
  ctx.lineWidth=3;ctx.strokeStyle="#ffd063";ctx.strokeRect(x+2,y+2,44,44);
}
function pilotLink(v){
  const charts=game.villageInfo?.pilotage?.charts;
  if(!charts?.length)return null;
  const book=v.living.pilotage,clear=book?.medals.filter(Boolean).length||0;
  return btn(L("引航图","Pilot charts")+" · "+clear+"/"+charts.length+" ↗",()=>{
    const current=charts.findIndex((c,i)=>c.boat.turn&&!c.boat.home);
    const free=charts.findIndex((_,i)=>!book?.medals[i]);
    pilotView={id:v.id,chart:current>=0?current:free>=0?free:charts.length-1};
    showDeck(15);
  },"pilotLink");
}
function pilotPage(v){
  const info=game.villageInfo?.pilotage,list=info?.charts;
  if(!list?.length)return showDeck(11);
  if(pilotView.id!==v.id||pilotView.chart>=list.length)pilotView={id:v.id,chart:0};
  const i=pilotView.chart,c=list[i],b=c.boat,book=v.living.pilotage,medal=book?.medals[i]||0;
  const track=book?.tracks[i]||[],mode=v.living.villages.mode;
  const jump=n=>{pilotView.chart=n;draw();journal.scrollTop=0;page.querySelector(".pilotArea")?.focus({preventScroll:true})};
  const change=(label,n)=>{
    const el=btn(label,()=>jump(n),"pilotNav");
    el.disabled=n<0||n>=list.length;
    return el;
  };
  const current=game.generation,tick=game.tick,chart=i,revision=info.revision;
  const frozen=game.speed||game.grotto?.active||mode!==2;
  const handle=async action=>{
    if(frozen||pilotBusy||tab!==15||chart!==pilotView.chart||!journal.open)return;
    if(action===6&&!b.home&&!confirm(L("清空本次路线？已获奖励保留。","Clear this route? Keep all earned rewards.")))return;
    pilotBusy=true;
    const top=journal.scrollTop;
    try{
      const ok=await command({action:"Enterprise",instance:v.id,generation:current,order:{kind:"pilot",chart,tick,revision,action}});
      if(!ok)await poll();
      if(game.voyage?.id===v.id&&journal.open&&tab===15&&chart===pilotView.chart){
        draw();journal.scrollTop=top;
        page.querySelector(".pilotArea")?.focus({preventScroll:true});
      }
    }finally{pilotBusy=false;}
  };
  const controls=div("pilotControls");
  const names=["↑","→","↓","←",L("等潮","Wait"),L("撤回","Undo"),b.home?L("再试","Replay"):L("重置","Reset")];
  const buttons=names.map((label,a)=>{
    const el=btn(label,()=>handle(a),"helm helm"+a);
    el.disabled=!!frozen||(a<5?c.moves[a]==null:!track.length||a===5&&b.home);
    el.setAttribute("aria-label",a<4?[L("向北","North"),L("向东","East"),L("向南","South"),L("向西","West")][a]:label);
    return el;
  });
  controls.append(...[0,1,2,3,4].map(a=>buttons[a]));
  const canvas=node("canvas","");
  pilotPaint(canvas,c,track);
  canvas.onclick=e=>{
    const rect=canvas.getBoundingClientRect();
    const x=Math.floor((e.clientX-rect.left)*7/rect.width),y=Math.floor((e.clientY-rect.top)*6/rect.height);
    if(x<0||x>6||y<0||y>5)return;
    const n=c.moves.indexOf(x+y*7);
    if(n>=0)buttons[n].click();
  };
  const area=div("pilotArea",canvas);
  area.tabIndex=0;
  const high=(b.turn+c.phase+1)%4>=2;
  const marks=[...c.board].flatMap((x,n)=>x==="B"?[n]:[]);
  const lit=marks.filter(n=>pilotLit(b,n)).length;
  const status=node("strong",b.home?L("已回港","Home")+" · "+"★".repeat(!b.rescued?1:b.turn<=c.par?3:2):
    !c.moves.some(n=>n!=null)?L("搁浅，请撤回","Stranded · Undo"):
    high?L("下一步涨潮","Next · High tide"):L("下一步落潮","Next · Low tide"));
  status.setAttribute("aria-live","polite");
  const stats=node("small",L("航标 ","Lights ")+lit+"/"+marks.length+" · "+(b.rescued?L("已救援","Rescued"):L("待救援","SOS"))+
    (c.board.includes("K")?(b.key?L(" · 已开闸"," · Open"):L(" · 锁闸"," · Locked")):""));
  canvas.setAttribute("aria-label",L("船位 ","Boat ")+(b.pos%7+1)+","+(Math.floor(b.pos/7)+1)+" · "+stats.textContent);
  const next=Array.from({length:4},(_,j)=>node("span",(j+1)+" "+((b.turn+c.phase+j+1)%4>=2?L("涨","High"):L("落","Low"))));
  const panel=div("pilotPanel",status,stats,node("small",L("步数 ","Turns ")+b.turn+"/"+c.limit+" · "+L("三星 ","★★★ ")+c.par),
    div("pilotTides",...next),controls,div("pilotActions",buttons[5],buttons[6]));
  if(game.grotto?.active)panel.prepend(btn(L("返回潮窟","Resume cave"),()=>showDeck(7)));
  else if(mode!==2)panel.prepend(btn(L("切换至管理模式 ↗","Switch to Manage ↗"),()=>openCouncil(v,7)));
  else if(game.speed)panel.prepend(btn(L("暂停并引航","Pause to steer"),()=>command({action:"Speed",value:0}),"pilotPause"));
  else if(b.home&&i+1<list.length)panel.append(btn(L("下一图 →","Next chart →"),()=>jump(i+1),"pilotNext"));
  const title=div("pilotTitle",change("‹",i-1),node("b",(i+1)+"/"+list.length+" · "+pilotTitles[i][+en]),change("›",i+1));
  const help=div("pilotNotes",node("small",L("点选亮角水格或按方向键移动。点亮全部浮标才能进灯塔。救生圈多一星，救人并在三星步数内返港得满星。","Click a marked square or use arrows. Light every buoy to enter the lighthouse. Pick up the life ring for two stars and beat or match par with it for three.")),
    node("small",L("浪纹格仅在涨潮时可进入或停留。按 W 等一回合，Z 撤回。箭头强制下一步方向。取金钥匙开闸。","Waves require high tide on arrival or when waiting. W waits one turn. Z undoes. Currents force your next move. A gold key opens gates.")),
    node("small",code(c.event)+" · "+story(c.event)[0]+" · "+harborName(c.port)+" · "+L("最高 ","Best ")+medal+"/3 · "+L("每颗新星加 1 信任和 1 ","Each new star adds 1 trust and 1 ")+lifeGoods()[i%3]+L("，达到上限则不再增加。"," up to the caps.")),
    node("small",L("每章前六次决定各解锁一张图。决定会影响起潮和受益港。","Your first six choices each chapter unlock charts and set their tide and beneficiary.")));
  const wrap=div("pilotBook",title,div("pilotPlay",area,panel),help,
    div("pilotList",...list.map((_,n)=>btn((n+1)+" · "+(book?.medals[n]||0)+"★",()=>jump(n),i===n?"on":"pilotPick"))),
    div("actions",btn(L("返回航程","Back to story"),()=>showDeck(0),"pilotBack"),btn(L("指南","Guide"),()=>showDeck(11))));
  const wasFocused=page.contains?.(document.activeElement);
  page.replaceChildren(wrap);
  if(wasFocused||!journal.contains(document.activeElement))area.focus({preventScroll:true});
}
journal.addEventListener?.("keydown",e=>{
  if(tab!==15||!journal.open||e.altKey||e.ctrlKey||e.metaKey||e.repeat||game?.saveHold||!page.querySelector(".pilotBook"))return;
  const action=["arrowup","arrowright","arrowdown","arrowleft","w","z"].indexOf(e.key.toLowerCase());
  if(action<0)return;
  e.preventDefault();
  page.querySelector(".helm"+action)?.click();
});
function firstVoyageHelp(v,s){
  if(pref("learn."+v.id,"1")==="0")return [btn(L("重新显示入门指南","Show getting started"),()=>{keep("learn."+v.id,"1");draw()},"learnReset")];
  const list=div("learnSteps",node("b",L("入门指南","Getting started")));
  const step=(n,title,note,fn)=>list.append(div("learnStep",btn(n+"  "+title,fn,"learnLink"),node("small",note)));
  step(1,L("读信","Read a letter"),L("金色选项会推进剧情。先看成本和影响，选择前时间会暂停。","Review costs before choosing. Guided decisions pause time."),()=>showDeck(0));
  step(2,L("看市场","Open market"),L("对照港口的短缺与船上余粮，保留应付风暴的物资。","Compare port shortages with your hold. Keep food for stormy days."),()=>showDeck(1));
  if(s)step(3,L("看世界","Explore the world"),L("暂停后可切换自治权限。扩建会消耗当地木材、铜矿和粮食。","Pause to change council permissions. Urban growth consumes local wood, ore and food."),()=>openCouncil(v,7));
  step(s?4:3,L("再次启航","Return later"),L("在存档页核对航程编号与天数。按 ","Check your voyage slot and day under Saves. Press ")+keyFor("g")+L(" 随时回到指南。"," to return here."),()=>showDeck(4));
  list.append(btn(L("收起入门指南","Hide getting started"),()=>{keep("learn."+v.id,"0");draw()},"learnHide"));
  return [list];
}
// Read-only inventory. Never duplicate stock in a save. A port filter affects
// physical warehouse stock only, not shared stores or gear held by a traveler.
const tradeInputs=()=>[L("谷粉","Flour"),L("草木油","Herbal oil"),L("铜钉","Copper nails"),L("木匣","Wood cases"),L("海盐","Sea salt")];
const tradeOutputs=()=>[L("腌渍口粮","Preserved rations"),L("药饼","Herbal cakes"),L("防锈工具","Treated tools"),L("加固梁","Braced beams"),L("随行药箱","Medicine kits")];
const tradeUses=()=>[L("补充 4 粮","Adds 4 food"),L("救治两人或繁荣 +2","Treats two or adds 2 prosperity"),L("回收 2 铜","Recovers 2 ore"),L("补充 2 木","Adds 2 wood"),L("补充 2 药","Adds 2 herbs")];
const raidOres=()=>[L("礁晶","Reef crystal"),L("风鸣石","Gale stone"),L("铁髓","Iron core"),L("荆棘芽","Briar bud"),L("月鳞","Moon scale")];
function stockRows(v,port){
  const s=v.living?.villages?.society,q=s?.era.quest,f=v.frontier,info=game.villageInfo,rows=[];
  const add=(group,id,title,qty,origin,detail,link,art)=>rows.push({group,id,title,qty,origin,detail,link,art});
  const goods=lifeGoods(),council=(section,k=0)=>()=>openCouncil(game.voyage,section,k);
  const ports=v.ports.map((_,k)=>k).filter(k=>port<0||k===port);
  const list=(ns,count)=>ns.map(k=>harborName(k)+" ×"+count(k)).join(" · ");
  const portLink=(k,i)=>()=>buyFromGuide(k,i);
  const jump=(section,index,attr,id,group=0)=>async()=>{
    islandView={id:game.voyage.id,section,index,group,tradeGroup:section===11?group:0};
    await showDeck(10);
    const item=page.querySelector("[data-"+attr+"='"+id+"']");
    if(item){
      item.tabIndex=-1;
      item.focus({preventScroll:true});
      item.scrollIntoView({block:"center"});
    }
  };
  goods.forEach((title,i)=>{
    const amount=k=>v.ports[k].stock[i],wallet=v.ledger[["food","wood","herb","ore"][i]];
    add(1,"goods"+i,title,ports.reduce((n,k)=>n+amount(k),0),list(ports,amount),
      L("公账另有 ","Shared cargo, separate ")+wallet,portLink(ports[0],i));
  });
  if(s){
    const inputs=tradeInputs(),products=tradeOutputs(),benefits=tradeUses(),ores=raidOres();
    inputs.forEach((title,k)=>{
      const to=(k+1)%5,o=s.offices[k],next=s.offices[to];
      const stock=(port<0||port===k?o.intermediate:0)+(port<0||port===to?next.imported:0);
      add(1,"semi"+k,title,stock,harborName(k)+" · "+goods[[0,2,3,1,0][k]]+" ×2 → "+title,
        harborName(k)+" ×"+o.intermediate+" → "+harborName(to)+" ×"+next.imported+" · "+products[to],council(0,port===to?to:k));
      add(1,"final"+k,products[k],port<0||port===k?o.goods:0,harborName(k)+" · "+inputs[(k+4)%5]+" + "+goods[[0,2,3,1,2][k]],
        benefits[k]+" · "+L("已用 ","Used ")+o.used,council(0,k));
    });
    for(const [n,row] of depotBook.entries()){
      const bins=(s.stores||[]).filter(b=>ports.includes(b.k)&&b.site===n);
      const amt=b=>b.made+b.gifts-b.used;
      const source=bins.find(b=>amt(b)>0)?.k??bins[0]?.k??ports[0];
      const [, , ,a,b]=info.reserves[n];
      const open=jump(14,source,"depot",n,1+Math.floor(n/8));
      const where=bins.map(b=>harborName(b.k)+" ×"+amt(b)).join(" · ");
      add(2,"store"+n,L(row[2],row[3]),bins.reduce((v,b)=>v+amt(b),0),L(row[0],row[1])+" · "+goods[a]+" + "+goods[b],
          [L(row[4],row[5]),where].filter(Boolean).join(" · "),open,()=>depotArt(n));
    }
    const bag=q.satchel,arm=q.armory;
    const ore=info.armory;
    ores.forEach((title,k)=>add(3,"shard"+k,title,ore.stock[k],harborName(k),
       L("守卫 +1，首领 +3。打造装备和补给共用。","Guard +1, boss +3. Shared by trophies and supplies."),council(17,k)));
    trophyBook.forEach(([cn,enName,a,b],n)=>{
      const owner=arm?.equipped.indexOf(n)??-1;
      add(4,"trophy"+n,L(cn,enName),Number(!!(arm?.owned&(1<<n))),ores[Math.floor(n/5)]+" ×"+ore.cost[n%5]+(owner>=0?" · "+islanderName(owner):""),
        L(a,b),jump(13,Math.max(0,owner),"item",n),()=>trophyIcon(n));
    });
    supplyBook.forEach(([cn,enName,a,b],n)=>{
      const k=Math.floor(n/6);
      add(5,"dose"+n,L(cn,enName),bag?bag.made[n]-bag.used[n]:0,ores[k]+" ×"+ore.provisions[n%6]+(bag?.armed===n?L(" · 已装入"," · Armed"):""),
        L(a,b),jump(17,k,"supply",n),()=>supplyArt(n));
    });
  }
  const equipment=[L("护甲","Armor"),L("救援索","Rope"),L("探灯","Lamp")];
  ["armor","rope","lamp"].forEach((key,i)=>{
    const remaining=v.people.map(p=>p[key]);
    const source=port<0?marketOffers(v,[3,1,2][i],[2,2,1][i])[0].k:port;
    const material=goods[[3,1,2][i]]+" ×"+[2,2,1][i];
    add(8,"gear"+i,equipment[i],remaining.reduce((a,b)=>a+b,0),
      L("剩余次数 · ","Uses left · ")+remaining.map((q,n)=>travelerName(n)+" ×"+q).join(" · "),
      material+L(" · 市场购入增加 3 次 · "," · Buy 3 uses at market · ")+storyGear(["plate","line","lantern"][i]),
      ()=>buyFromGuide(source,i+4));
  });
  if(f&&game.outer)for(let k=0;k<f.rare.length;k++){
    const open=()=>openOuter(k);
    for(let i=k*3;i<k*3+3;i++){
      const d=findInfo(v,i);
      add(10,"find"+i,d.name,d.qty,d.spot+" · "+d.how+" → "+d.cost,d.use+" / "+d.gift,d.open);
    }
    if(s){
      const post=f.posts?.find(x=>x.island===k),o=game.outer.islands[k];
      const [input,,output,qty]=o.exchange;
      const link=async()=>{await openOuter(k);page.querySelector(".outpost")?.scrollIntoView({block:"center"})};
      add(6,"crate"+k,postGoods(k),post?.crates??0,isleName(k)+L(" · 商站原料 ×3"," · Station raw ×3"),
          harborName(o.home)+" · "+goods[output]+" +"+qty+" / "+goods[input]+" −1",link);
    }
    add(6,"mineral"+k,oreName(k),f.rare[k],isleName(k),L("调查后返港入库，用于打造","Survey and return to craft")+" "+relicName(k),open);
    const owners=f.gear.flatMap((x,i)=>x===k?[travelerName(i)]:[]);
    add(6,"outer"+k,relicName(k),owners.length,oreName(k)+" ×3"+(owners.length?" · "+owners.join(" · "):""),relicBonus(k),open);
  }
  if(game.grotto){
    const cores=game.grotto.cores,open=()=>showDeck(7),forge=L("潮核锻坊","Tide forge");
    add(7,"core",L("潮核","Tide core"),cores.filter(a=>!a.made).length,forge,L("潮窟胜利后可锻造一次","One craft after a cave victory"),open);
    for(const tool of ["plate","line","lantern"]){
      const forged=cores.filter(a=>a.made?.tool===tool);
      add(7,tool,toolName(tool),forged.length,forge+(forged.length?" · "+forged.map(q=>travelerName(q.made.owner)).join(" · "):""),
          storyGear(tool),open,()=>toolIcon(tool,!!forged[0]?.rare));
    }
  }
  if(s)billBook.forEach((_,i)=>{
    const d=billInfo(v,i);
    add(11,"bill"+i,d.name,d.b?.payment!=null&&d.b.sailed==null?1:0,d.route+" · "+d.input+" / "+d.charge,
        (d.when?d.when+" · ":"")+d.benefit+" · "+d.bonus,d.open);
  });
  if(s)benchBook.forEach((_,n)=>{
    const shops=(s.guild||[]).filter(b=>b.craft===n&&ports.includes(b.k));
    const ready=shops.filter(b=>toolSpec(n,b).left>0);
    const k=ready[0]?.k??shops[0]?.k??ports[0];
    const {title,detail,cost,life}=toolSpec(n);
    const uses=ready.map(b=>harborName(b.k)+" "+toolSpec(n,b).left+"/"+life).join(" · ");
    add(9,"kit"+n,title,ready.length,tradeLabel(n)[0]+" · "+cost,
      detail+" · "+(uses||life+L(" 次"," uses")),jump(11,k,"craft",n,Math.floor(n/6)),()=>shopPicture(n,ready.length?5:0));
  });
  return rows;
}
let stockView=null;
function openStock(v,reset=false){
  if(reset||!stockView||stockView.id!==v.id)stockView={id:v.id,group:0,port:-1,held:false,query:"",offset:0};
  return showDeck(13);
}
function inventoryPage(v){
  if(!stockView||stockView.id!==v.id)return openStock(v,true);
  const state=stockView;
  const lang=en?"en":"zh";
  const old=page.querySelector(".itemLedger");
  if(old&&old.dataset.lang===lang&&old.ledgerState===state){
    $("caption").textContent=old.dataset.caption;
    old.refresh();return;
  }
  const title=L("物品图鉴","Field guide");
  const search=node("input","");
  search.type="search";
  search.placeholder=L("查名称、用途或来源","Search name, effect or source");
  search.setAttribute("aria-label",search.placeholder);
  search.value=state.query;

  const holdings=node("small","");
  holdings.setAttribute("aria-live","polite");
  const filters=div("socTabs stockFilter");
  const list=div("stockList");
  const prev=btn(L("上一页","Previous"),()=>turn(-1),"stockPrev");
  const more=btn(L("下一页","Next"),()=>turn(1),"stockNext");
  const hold=btn(L("只看持有","In stock"),()=>{state.held=!state.held;reset()},"stockOwned");
  const where=node("select","");
  where.setAttribute("aria-label",L("港仓范围","Port stock"));
  [L("五港合计","All ports"),...v.ports.map((_,k)=>harborName(k))].forEach((label,i)=>{
    const o=node("option",label);o.value=String(i-1);where.append(o)
  });
  where.value=String(state.port);
  const latest=()=>game.voyage?.id===state.id?game.voyage:null;
  const groups=[L("全部","All"),L("商贸","Trade"),L("储备","Stores"),L("战利品","Shards"),L("装备","Trophies"),L("补给","Supplies"),L("外岛","Isles"),L("潮窟","Caves"),L("行装","Gear"),L("工坊工具","Shop tools"),L("回访","Finds"),L("货单","Freight")];
  const size=8;
  const panel=div("islandCouncil itemLedger",
    div("stockTools",btn(L("← 指南","← Guide"),()=>showDeck(11),"stockBack"),search,where,hold),filters,
    node("small",L("港口筛选只影响商贸、城镇储备和可用工坊工具的数量，不含在途货物。其余物品显示全队持有量，含已佩戴装备。","Port selection affects trade, public stock and usable shop tools. Shipments are excluded. Other counts cover the whole party, including equipped gear.")),
    div("stockHeader",prev,holdings,more),list);
  panel.dataset.lang=lang;
  panel.ledgerState=state;
  const buttons=groups.map((label,i)=>{
    const b=btn(label,()=>{state.group=i;reset()},"stockGroup");
    filters.append(b);return b;
  });
  let last="";
  const render=()=>{
    const voyage=latest();
    if(!voyage)return;
    const all=stockRows(voyage,state.port);
    const needle=state.query.trim().toLowerCase();
    const matched=all.filter(r=>(!state.held||r.qty>0)&&[r.title,r.detail,r.origin].some(s=>s.toLowerCase().includes(needle)));
    const rows=matched.filter(r=>state.group===0||state.group===r.group);
    state.offset=Math.min(Math.max(0,state.offset),Math.max(0,Math.ceil(rows.length/size)-1)*size);
    const view=rows.slice(state.offset,state.offset+size);
    const counts=groups.map((_,j)=>matched.filter(r=>j===0||r.group===j).length);
    const key=JSON.stringify([state.group,state.offset,state.held,counts,view]);
    if(key===last)return;
    last=key;
    panel.dataset.caption=title+" · "+all.length;
    $("caption").textContent=panel.dataset.caption;
    hold.setAttribute("aria-pressed",String(state.held));
    buttons.forEach((b,j)=>{
      b.hidden=j!==0&&!all.some(x=>x.group===j);
      b.textContent=groups[j]+" "+counts[j];
      b.setAttribute("aria-pressed",String(j===state.group));
    });
    const end=state.offset+view.length;
    prev.disabled=state.offset===0;
    more.disabled=end>=rows.length;
    holdings.textContent=rows.length?(state.offset+1)+"–"+end+" / "+rows.length:L("没有匹配项","No matching items");
    const cards=view.map(r=>{
      const badge=r.art?r.art():node("b",["","⚓","◈","✦","◆","✚","✧","◇","✥","⚒","❖","▤"][r.group]);
      const open=btn(L("前往","Open")+" ↗",()=>{if(latest())r.link()},"stockOpen");
      open.setAttribute("aria-label",r.title+" · "+open.textContent);
      if(game.grotto?.active&&(r.group===8||r.id.startsWith("goods")))open.disabled=true;
      const row=div("inventoryRow",div("stockStamp",badge),div("stockText",node("b",r.title+" ×"+r.qty+(r.group===8?L(" 次"," uses"):"")),node("small",r.origin),node("small",r.detail)),open);
      row.dataset.entry=r.id;row.dataset.qty=r.qty;
      return row;
    });
    if(!cards.length)cards.push(btn(L("清除筛选条件","Clear all filters"),()=>openStock(voyage,true),"stockClear"));
    list.replaceChildren(...cards);
  };
  const turn=n=>{state.offset+=n*size;render();journal.scrollTop=0};
  const reset=()=>{state.offset=0;render()};
  search.oninput=()=>{state.query=search.value;reset()};
  where.onchange=()=>{state.port=Number(where.value);reset()};
  panel.refresh=render;
  page.replaceChildren(panel);
  render();
}
// Only a local preference. Progress always comes from the current voyage snapshot.
function milestonePanel(v,s,specs,earned){
  const c=v.living?.villages,r=s?.requests,known=v.frontier?.known?.slice(0,3);
  const key="milestone."+v.id, pinned=pref(key,"");
  const entries=specs.map(([id,zh,en,n,max])=>{
    const won=earned.has(id);
    const progress=max?Math.min(max,won?max:n||0)+"/"+max:"";
    return {id,label:L(zh,en),won,progress};
  });
  const selected=entries.find(e=>e.id===pinned);
  const pin=id=>{
    keep(key,id);
    draw();
    const focus=id?page.querySelector(".pinnedGoal"):page.querySelector(".guideAwards");
    if(focus){focus.tabIndex=-1;focus.focus({preventScroll:true});focus.scrollIntoView({block:"center"});}
  };
  const row=({id,label,won,progress})=>{
    const track=btn(selected?.id===id?L("取消追踪","Unpin"):L("追踪","Track"),()=>pin(selected?.id===id?"":id),"goalTrack");
    track.title=track.ariaLabel=track.textContent+" · "+label;
    const card=div(won?"badgeWon":"badgeOpen",node("b",won?"✦":"◇"),node("span",label),node("small",progress));
    if(card.dataset)card.dataset.goal=id;
    if(!won)card.append(track);
    return card;
  };
  const list=div("guideAwards",...entries.map(row));
  if(!selected)return {list};
  const {id,won,label,progress}=selected;
  const target=div("pinnedGoal",div("goalHead",node("strong",won?L("✦ 已达成","✦ Earned"):L("◆ 追踪中","◆ Tracking")),
    node("b",progress),btn(L("取消追踪","Unpin"),()=>pin(""),"goalClear")),node("span",label));
  if(won)return {list,target};
  const notes=[];
  let go=()=>showDeck(0),where=tabs()[0];
  const deck=(i,text)=>{where=text;go=()=>showDeck(i)};
  const council=(i,text)=>{where=text;go=()=>openCouncil(v,i)};
  const blocked=note=>{notes.push(note);go=null};
  const has=ids=>ids.split(" ").includes(id);
  if(has("NINE_BEACONS CHARTERED")){
    notes.push([0,1,2].map(i=>isleName(i)+" "+(known?.[i]||0).toString(2).replace(/0/g,"").length+"/3").join(" · "));
    if(game.outer&&known){
      where=L("外岛航图","Outer chart");
      go=()=>openOuter(v.frontier.trip?.island??Math.max(0,known.findIndex(x=>x!==7)));
    }else blocked(L("需要带外岛航图的航程。","This goal requires an outer chart."));
  }else if(id==="UNDERTOW"&&v.difficulty!==2){
    notes.push(L("本局不是逆潮难度。可在空存档另开逆潮航程。","Start an Undertow voyage in a free slot for this goal."));
    deck(4,tabs()[4]);
  }else if(id==="NEW_SEASON"){
    notes.push(L("终章后让外岛船队返港，选好传承再启航。","After the ending, recall your island ship and choose a legacy."));
  }else if(id==="BUILDER"){
    const best=(v.works||[]).map(w=>w.buildings.filter(x=>x!=null).length);
    const k=Math.max(0,best.indexOf(Math.max(...best)));
    notes.push(harborName(k)+L(" · 在集市查看工程，缺料可按港口报价购买。"," · Visit the market for construction and missing materials."));
    where=tabs()[1];go=()=>{port=k;return showDeck(1)};
  }else if(has("THREE_DEPTHS CAVE_SMITH CAVE_GIFT DEEP_LIGHT LIFELINE KEEP_WORD RUBBING")){
    if(!game.grotto)blocked(L("请在启用远征的航程中挑战。","Enable expeditions when starting a voyage."));
    else if(has("LIFELINE KEEP_WORD RUBBING")){
      if(id==="RUBBING")notes.push(L("手动派出调查员，抵达后先按行列线索填图，再交卷。","Send a scout manually. After arrival, use row and column clues before submitting."));
      if(v.ending!=null)notes.push(L("主线已结束。还没出现的机会要等下一季。","The story has ended. New opportunities return next season."));
    }else{
      deck(7,L("潮窟","Caves"));
      notes.push(L("三处潮窟分别在第 1、9、17 幕开放，每处最多尝试三次。","Caves open at chapters 1, 9 and 17. Each allows three attempts."));
    }
  }else if(!has("LANDFALL FIRST_CHOICE UNDERTOW")){
    if(!v.living){
      if(game.grotto)deck(8,L("开启生计","Enable livelihoods"));
      else blocked(L("需要启用远征和生计的航程。","Requires expeditions and livelihoods."));
    }else if(id==="REFUGE"){
      where=L("物候历","Almanac");
      notes.push((v.living.habitats||[]).flatMap((h,i)=>h.refuges?[]:[harborName(i)]).join(" · "));
      go=()=>{closeDeck();$("weather").click()};
    }else if(has("LESSON REOPEN PORT_CALL STORM_RUN")){
      deck(8,L("五港生计","Livelihoods"));
      if(id==="REOPEN")notes.push(L("周转金低于 3 金或禁止经商会停业。允许经商并攒到 12 金后才能重开。","Under 3 gold or a trade ban closes a stall. Reopening requires trade permission and 12 gold."));
    }else if(!c)deck(9,L("村庄","Villages"));
    else if(!s)council(0,L("开启群岛自治","Enable society"));
    else if(has("TWO_WAYS ALL_CAUSES PUBLIC_WORK SUPPLY_ORDER")){
      council(8,L("委托","Requests"));
      if(r&&has("TWO_WAYS ALL_CAUSES")){
        const {titles}=requestBook();
        const left=r.deliveries.flatMap((n,i)=>(id==="TWO_WAYS"?!!n!==!!r.projects[i]:!n&&!r.projects[i])?[titles[i]]:[]);
        notes.push((id==="TWO_WAYS"?L("只完成一种方式的委托　","One route completed for "):L("还缺　","Still needed　"))+(left.join(L("、",", "))||"—"));
      }
    }else if(has("EMBASSY COMMONWEALTH"))council(5,L("外交","Diplomacy"));
    else if(has("LONG_TIDE METROPOLIS"))council(7,L("世界管理","World"));
    else if(has("TWELVE VETERAN"))council(1,L("旅人","Travelers"));
    else if(has("FIELD_MEDIC MASTERWORK DELVER FIVE_CROWNS")){
      council(6,L("遗迹远征","Raids"));
      if(id==="MASTERWORK")notes.push(L("先训练职业。三次精炼需 0、6、15 经验和 1、2、3 铜矿，队伍出发前操作。","Train a role. Temper before departure at 0, 6 and 15 XP for 1, 2 and 3 ore."));
      if(id==="FIELD_MEDIC")notes.push(L("战斗开始后，队员生命降到 70 或以下时用 2 药草救援。","After combat starts, use 2 herbs when a member has 70 HP or less."));
    }else if(id==="TRADE_WINDS")council(0,L("商会","Trade"));
    else if(id==="FIVE_TOWNS")council(3,L("城镇","Town halls"));
    else{
      council(2,L("家庭","Families"));
      if(id==="HEIR")notes.push(L("为有积蓄的成年人指定在世的配偶或孩子。财产实际转交后才计入。","Name a living spouse or child. The transfer of savings must take place."));
    }
  }
  for(const note of notes)if(note)target.append(node("small",note));
  if(go){
    if(game.grotto?.active)deck(7,L("继续潮窟","Resume cave"));
    target.append(btn(where+" ↗",go,"goalGo"));
  }
  return {list,target};
}
// Only loaded state. Never advance or settle the world to reconstruct a visit.
function returnBrief(v){
  $("caption").textContent=L("航程回顾","Voyage recap");
  const record=v.history.at(-1),e=v.event;
  const crew=div("briefCrew");
  game.agents.forEach((a,i)=>{
    const face=node("canvas","");
    face.width=48;face.height=44;
    const pose=activityPose(i);
    traveler(face.getContext("2d"),22,38,i,2,pose,0,0,false);
    const row=btn("",()=>{selected=i;closeDeck();closePort();setFollow(true);show()},"briefTrack");
    row.append(face,div("briefName",node("b",travelerName(i)+" ↗"),node("small",activityTitle(pose)),node("small",tr(a.mind.aim))));
    row.title=L("跟随旅人","Follow traveler");
    crew.append(row);
  });
  const snapshot=div("briefBody");
  const pause=!game.speed?L("时间已暂停","Paused"):L("世界运行中 ×","Running ×")+game.speed;
  const status=div("briefHead",node("b","D"+(1+Math.floor(game.tick/360))+"   ·   #"+game.tick+"   /   "+pause),
    node("small",v.auto?L("旅人自行决定","Automatic choices"):L("等待你来决定","Guided choices")));
  const special=game.post?.active||game.watch||game.rescue||game.field||game.tactics;
  const due=()=>{
    if(e===25)return L("故事已结束，五港的生活还在继续。","The story has ended. Life in the ports continues.");
    if(e===7&&!v.waiting&&game.agents.slice(1).some(a=>a.path.length))
      return L("两位旅人正在赶往码头。抵达后才能派船。","The crew is heading to the docks. Wait for their arrival to assign a boat.");
    if(special)return L("有一项行动正在进行。查看来信中的任务和剩余时间。","An assignment is in progress. Open the letter for details and timing.");
    if(v.waiting&&!v.auto)return L("来信需要答复，作出选择后才会继续。","Reply to the letter to continue.");
    if(e===8&&!v.waiting&&v.fleet&&!v.fleet.on_time)
      return L("风暴抵达还剩 ","Storm arrives in ")+Math.max(0,v.opened+90-game.tick)+L(" 步"," steps");
    return (v.waiting?L("自动决定还剩 ","Automatic choice in "):L("下一封信最早还需 ","Next letter in at least "))+Math.max(0,(v.waiting?v.opened+20:v.due)-game.tick)+L(" 步"," steps");
  };
  const main=btn(e===25?L("查看结局","View ending"):L("查看来信","Open letter"),()=>showDeck(0),"briefLetter primary");
  const actions=div("actions",main,btn(L("当前要事","Priorities"),()=>showDeck(11),"briefGoals"));
  if(!(surveyWaiting()||v.waiting)||v.auto){
    if(!game.speed)actions.append(btn(L("以正常速度继续","Resume at 1×"),async()=>{
      if(going||tab!==18||game.voyage?.id!==v.id)return;
      going=true;
      try{
        const epoch=game.playSession;
        if(await command({action:"Speed",value:1})&&tab===18&&epoch===game.playSession){
          if(!game.voyage.auto&&(surveyWaiting()||game.voyage.waiting))showDeck(0);
          else closeDeck();
        }
      }finally{going=false}
    },"briefResume"));
    else actions.append(btn(L("暂停阅读","Pause to read"),()=>command({action:"Speed",value:0}),"briefPause"));
  }
  let going=false;
  const next=div("briefNext",status,node("strong",code(e)+"  ·  "+(e===25?endings[v.ending][+en]:story(e)[0])),
    node("span",due()),actions);
  snapshot.append(next);
  if(record){
    const line=story(record.event);
    const recent=div("briefLast",node("small",L("最近一次主线决定  ·  ","Last story decision  ·  ")+code(record.event)+"  "+line[0]+"   #"+record.tick),
      node("b",line[2+record.choice]));
    const spent=cargo(record.cost);
    if(spent)recent.append(node("span",L("实际支出  ","Spent  ")+spent));
    if(record.witnesses.length)recent.append(node("small",L("在场  ","Witnessed by  ")+record.witnesses.map(n=>travelerName(n-1)).join(" / ")));
    if(v.fleet)recent.append(node("span",L("风暴航次  ","Storm crossing  ")+verdict(v)));
    recent.append(btn(L("查看年表","Chronicle"),()=>showDeck(3),"briefHistory"));
    snapshot.append(recent);
  }else snapshot.append(node("small",L("还没作出第一个主线决定。","Your first story decision is still ahead.")));
  snapshot.append(node("small",L("共用物资  ","Shared stores  ")+provision(v)),crew);
  const s=v.living?.villages?.society;
  const rows=priorityRows(v,s);
  if(rows.length)snapshot.append(node("strong",L("接下来可以做什么","What to do next")),...rows.slice(0,3));
  page.replaceChildren(snapshot);
}
function priorityRows(v,s){
  const q=s?.era.quest, raid=q?.party, calls=[];
  const war=s?.era.relations.find(r=>r.war);
  const focus=(k,kind)=>{
    const site=game.sites.find(a=>a.island===k+1&&a.kind===kind);
    if(!site)return;
    closeDeck();closePort();recalled=null;setFollow(false);
    cx=X(site.pos);cy=Y(site.pos)-1;scale=26;
  };
  const add=(title,detail,label,act,k=null,kind="village")=>{
    const row=div("guideRow",div("guideText",node("b",title),node("small",detail)),btn(label,act,"guideAction"));
    if(k!==null)row.append(btn(L("定位","Locate"),()=>focus(k,kind),"guideLocate"));
    calls.push(row);
  };
  if(game.grotto?.active)add(L("远征进行中","Expedition active"),L("先结束潮窟行动，再参与议事。","Finish the expedition before council actions."),L("返回潮窟","Caves"),()=>showDeck(7));
  else if(v.waiting)add(L("船队等待你的决定","Your crew awaits a choice"),L("查看选项、消耗和影响。","Review options, costs and consequences."),L("作出选择","Choose"),()=>showDeck(0));
  if(s&&v.ending!=null&&game.villageInfo?.stationPlans)add(L("五港接力","Port legacy"),stationGoal(v),L("建设","Build"),()=>openCouncil(v,24));
  const visit=v.living?.echoes?.entries.at(-1);
  if(visit?.status<=1&&game.villageInfo?.echoes){
    const d=echoInfo(visit.topic);
    add(d.title,echoDue(visit)+" · "+d.work,L("读信","Read letter"),()=>openCouncil(v,23),d.k,d.site);
  }
  if(q?.signals?.active&&game.villageInfo?.maneuvers){
    const d=moveInfo(q.signals.active.topic);
    add(d.boss+" · "+d.title,d.turn+" · "+d.body,L("应对","Respond"),()=>openCouncil(v,6),raid.k,"ruin");
  }else if(raid)add(harborName(raid.k)+L(" · 交战中"," · In battle"),L("敌方生命 ","Enemy HP ")+raid.hp+" / "+raid.max_hp,L("远征","Raids"),()=>openCouncil(v,6),raid.k,"ruin");
  if(war)add(harborName(war.zone)+L(" · 封锁"," · Blockade"),L("剩余天数 ","Days remaining ")+war.war,L("外交","Diplomacy"),()=>openCouncil(v,5),war.zone);
  if(s){
    const needs=s.era.market.flatMap((row,k)=>row.map((m,n)=>({k,n,days:m.streak||0})))
      .filter(a=>a.days).sort((a,b)=>b.days-a.days);
    for(const {k,n,days} of needs.slice(0,2))add(harborName(k)+" · "+lifeGoods()[n],
      L("晨间短缺连续 ","Short at dawn for ")+days+L(" 天，当前库存 "," days · Stock ")+v.ports[k].stock[n],
      L("查供需","Market"),()=>openCouncil(v,0,k),k);
  }
  if(v.frontier?.trip){
    const r=v.frontier.trip;
    add(isleName(r.island),outerStatus(r),L("查看勘探","Survey"),()=>openOuter());
  }
  for(const post of v.frontier?.posts||[]){
    const pending=post.petitions?.current;
    if(pending&&pending.choice==null)add(isleName(post.island)+" · "+petitionName(pending),L("剩余天数 ","Days remaining ")+(pending.posted+3-post.days),L("岛上消息","Local news"),async()=>{await openOuter(post.island);page.querySelector(".localNews")?.scrollIntoView({block:"center"})});
    if(post.lean>0)add(isleName(post.island)+L(" · 商站缺粮"," · Food shortage"),L("居民 ","People ")+post.people+L(" · 连续天数 "," · Days hungry ")+post.lean,L("查看商站","Trading post"),()=>openOuter(post.island));
  }
  if(s?.forum?.open&&!s.forum.open.vote){
    const m=s.forum.open;
    add(harborName(m.k)+" · "+forumStories()[m.n][0],L("公议截止于清晨 D","Vote by dawn on D")+(m.day+3),L("查看公议","Assembly"),()=>openCouncil(v,16),m.k);
  }
  if(s)for(const [d,k,n] of game.villageInfo?.warnings||[]){
    add(harborName(k)+" · "+disasterName(n),L("预警 · D","Warning · D")+d,L("查看防护","Protection"),()=>openCouncil(v,15),k);
  }
  if(s?.mail?.pending&&!s.mail.pending.reply){
    const l=s.mail.pending;
    add(harborName(l.k)+" · "+harborLetters()[l.n][0],L("剩余天数 ","Days remaining ")+(l.posted+4-s.era.day),L("查看来信","Read letter"),()=>openCouncil(v,12),l.k);
  }
  if(s?.requests?.open){
    const t=s.requests.open;
    add(harborName(t.port)+L(" · 限时委托"," · Timed request"),L("剩余天数 ","Days remaining ")+(t.posted+6-s.era.day),L("查看委托","Requests"),()=>openCouncil(v,8),t.port);
  }
  if(!calls.length){
    if(s)add(L("五港暂无紧急消息","No urgent alerts"),L("查看最近的选举、家庭和远征记录。","Catch up on elections, families and raids."),L("看年表","Chronicle"),()=>openCouncil(v,4));
    else add(L("继续航行","Continue sailing"),L("打开日志，查看旅人和当前目标。","Open your journal to review your crew and objective."),L("日志","Journal"),()=>showDeck(0));
  }
  return calls;
}
function voyageGuide(v){
  const s=v.living?.villages?.society;
  const q=s?.era.quest,calls=priorityRows(v,s);
  const earned=new Set(game.achievements||[]);
  const districts=v.living?.villages?.districts;
  const sites=v.frontier?.known?.slice(0,3);
  const work=s?.requests;
  const specs=[
    ["FIRST_CHOICE","作出第一次航行选择","Make your first voyage choice"],
    ["LANDFALL","达成航行结局","Reach a voyage ending"],
    ["TWELVE","集齐十二名旅人","Recruit all twelve travelers",s?s.heroes.length+3:3,12],
    ["NEW_LIFE","迎接首名新生儿","Welcome a newborn"],
    ["TRADE_WINDS","商会完成 100 单货运","Deliver 100 guild shipments",s?.delivered,100],
    ["FIVE_TOWNS","五港全部升为城镇","Develop all five towns",s?.offices.filter(o=>o.town).length,5],
    ["DELVER","首次攻克遗迹","Clear a ruin"],
    ["FIVE_CROWNS","在五岛各击败一名首领","Defeat a boss on every island",q?.bosses.filter(n=>n>0).length,5],
    ["LONG_TIDE","自治历达到 180 天","Reach council day 180",s?.era.day,180],
    ["DEEP_LIGHT","赢下一场潮窟战斗","Win a tide cave fight"],
    ["CAVE_SMITH","用洞窟战利品锻造装备","Forge a piece of cave gear"],
    ["CAVE_GIFT","向港口捐赠洞窟战利品","Donate a cave prize"],
    ["THREE_DEPTHS","征服全部三处潮窟","Win at all three cave sites",game.grotto?.sites?.filter(x=>x.won).length,3],
    ["CHARTERED","带回前三座外岛的调查成果","Survey the first three outer islands",sites?.filter(Boolean).length,3],
    ["NINE_BEACONS","发现前三座外岛的九处地标","Find all nine sites on the first three outer islands",sites?.reduce((n,x)=>n+x.toString(2).replace(/0/g,"").length,0),9],
    ["RUBBING","不使用提示完成一幅拓印","Solve a rubbing without hints"],
    ["LIFELINE","派出接应者抵达救援地点","Reach a stranded scout with a helper"],
    ["KEEP_WORD","履行一封信中的约定","Fulfill a promise from a letter"],
    ["BUILDER","在同一港口建成两种公共工程","Finish two different port works in one port",Math.max(0,...(v.works||[]).map(w=>w.buildings.filter(x=>x!=null).length)),2],
    ["UNDERTOW","用逆潮难度达成结局","Reach an ending on Undertow"],
    ["NEW_SEASON","带着传承开始新旅程","Start a voyage with a legacy"],
    ["PORT_CALL","每名主角各完成一次贸易航行","Complete trade trips with all three travelers",v.living?.people.filter(p=>p.trips>0).length,3],
    ["REOPEN","停业后重新开店","Reopen a closed shop"],
    ["STORM_RUN","完成一次遭遇风暴的贸易航行","Complete a stormy trade run"],
    ["REFUGE","在每座主岛设立过保护区","Establish refuges on all five main islands",v.living?.habitats?.filter(h=>h.refuges>0).length,5],
    ["LESSON","旅人根据商路经验改选路线","Let a traveler change a route after reflection"],
    ["THREE_GENERATIONS","家谱中出现第三代","Trace a third generation"],
    ["GRADUATE","培养一名获得行业经验的毕业生","Graduate a student with trade experience"],
    ["HEIR","依照指定传下一笔积蓄","Transfer savings to a named heir"],
    ["MEDIATOR","调解一次邻里争执","Mediate a neighborhood dispute"],
    ["EMBASSY","通过互助约实际调拨物资","Ship supplies through a mutual aid pact"],
    ["COMMONWEALTH","三个势力均建立过国家","Found all three states"],
    ["METROPOLIS","建成全部四十个街区","Build all forty wards",districts?.reduce((n,d)=>n+d.wards,0),40],
    ["FIELD_MEDIC","救治一支交战中的远征队","Heal a party during a raid"],
    ["MASTERWORK","精炼出一件大师级远征装备","Temper raid gear to masterwork quality",Math.max(0,...(q?.academy?.kits||[]).map(t=>t.grade)),3],
    ["VETERAN","一名旅人获得六级战斗装备","Reach combat gear level six",Math.max(0,...(s?.heroes||[]).map(h=>h.brain.gear)),6],
    ["SUPPLY_ORDER","直接交货完成一次委托","Fulfill a public request with supplies"],
    ["PUBLIC_WORK","用实际工作完成一次委托","Complete a public request through work"],
    ["ALL_CAUSES","完成全部十二类港口委托","Resolve all twelve public request types",work?.deliveries.filter((n,i)=>n+work.projects[i]>0).length,12],
    ["TWO_WAYS","用两种方式完成同类委托","Resolve one request type both ways"]
  ];
  const goals=milestonePanel(v,s,specs,earned);
  page.replaceChildren(div("islandCouncil",
    ...(goals.target?[goals.target]:[]),
    ...(!game.grotto?.active?[btn(L("航程回顾","Voyage recap")+" ↗",()=>showDeck(18),"briefOpen")]:[]),
    ...(v.living&&!v.auto&&(v.event<=6||mentor.task)?[mentorCard(v)]:[]),
    btn(L("物品图鉴","Field guide")+" ↗",()=>openStock(v),"stockLink"),
    ...(game.villageInfo?.pilotage?.charts.length?[pilotLink(v)]:[]),
    ...(s&&game.saveFormat>=52?[wildLink(v)]:[]),
    ...(s&&game.saveFormat>=51?[sunLink(v)]:[]),
    ...(s&&game.saveFormat>=50&&v.history.length>=2?[lifeboatLink(v)]:[]),
    ...(s?[btn(L("事件手册","Event guide")+" ↗",()=>showDeck(14),"eventLink")]:[]),
    node("h3",L("当前要事","Priorities")),...calls,
    ...firstVoyageHelp(v,s),
    node("h3",L("本航程成就","Voyage achievements")+" · "+earned.size+" / "+specs.length),
    node("small",game.steam?L("Steam 账号存档 · 平台解锁以客户端为准","Steam profile · Check unlocks in the client"):L("本地存档 · 每个航程独立记录","Local profile · Tracked per voyage")),
    goals.list,
    node("small",["g","m","f"," "].map(k=>keyFor(k)+" "+mapLabels()[mapKeys.indexOf(k)]).join("　"))));
}

// Outer islands have their own walkable cells. Their harbors do not become
// village IDs, which also keeps saved trade routes stable across upgrades.
const isleName=k=>L(["霜镜岛","萤沼岛","赤帆岛","鲸歌屿","风磨礁","兰雾岛","雷港"][k],["Frostglass","Firefly Fen","Red Sail","Whalesong","Windmill Cay","Orchid Mist","Thunder Quay"][k]);
const oreName=k=>L(["冰髓晶","萤丝","余烬珀","潮音贝","风纹钢","紫露珠","雷砂"][k],["Frost crystal","Glow silk","Ember amber","Echo shell","Windsteel","Violet dew","Spark sand"][k]);
const relicName=k=>L(["霜镜肩甲","萤丝披风","赤帆星冠","潮音耳坠","风磨护臂","兰雾花环","引雷背旗"][k],["Frost guards","Firefly cloak","Ember crown","Shell drops","Mill bracers","Orchid wreath","Storm pennant"][k]);
const outerColors=[
  ["#b7ebfc","#70b6d5","#376e99","#f5ffff","#3390bc"],
  ["#b6dc83","#539872","#1d625c","#f7e55e","#90e58e"],
  ["#fcbd77","#d57846","#884044","#ffeb94","#e46a36"],
  ["#f7ced7","#da779d","#854d7b","#ffefc1","#e4c2e5"],
  ["#f5db80","#a7a650","#585e48","#fff8ce","#deb774"],
  ["#dbbcff","#926dd1","#4b4c95","#fae2ff","#e990f1"],
  ["#74deec","#388ca9","#294b74","#d9f8ff","#fdd15b"]
];
const outerScenes=[
  [["碎冰营地","雪橇下压着一只密封药箱。","Broken sled","A sealed chest lies under a splintered sled."],
   ["回声冰峡","风声沿着蓝冰裂隙折回，标出一条背风水道。","Echo channel","A whistle in the blue ice points to a sheltered passage."],
   ["极光镜塔","旧镜背面刻着一封未发出的家书。","Mirror spire","A letter home is etched into the back of a mirror."]],
  [["空心树屋","屋檐挂满了萤茧，地板下藏着干粮。","Hollow lodge","Cocoons glow above a hidden food cache."],
   ["芦苇渡口","舟工留下的萤火浮标还在闪烁。","Reed ferry","The ferryman’s luminous buoys still mark the way."],
   ["沉钟祠","潮水退去，露出刻有失踪者姓名的铜钟。","Sunken bell","Low water reveals a bell inscribed with the missing crew’s names."]],
  [["温泉驿站","旧驿站的水池仍受地下热泉滋养。","Steam baths","Warm water rises through cracks in a ruined bathhouse."],
   ["熔岩海门","潮沟旁搁浅着一截带有航标的桅杆。","Cinder gate","A stranded mast marks the mouth of a tidal channel."],
   ["焚风烽台","烽台上压着一卷商船队的失航记录。","Ash beacon","A logbook tells how a merchant convoy vanished."]],
  [["渔人灶","灶边的刻痕标着鲸群归来的月份。","Fisher’s hearth","Notches by the fire mark the return of the whales."],
   ["听潮石","侧耳贴上石壁，礁石外有低沉的鲸歌。","Listening rock","A low song carries through the rock from beyond the reef."],
   ["晒网棚","一排空筐正等着最后一网。","Net loft","Empty baskets await the last haul."]],
  [["木轨车站","一段弯轨通向海边的堆木场。","Timber tram","A bent rail leads to a log yard by the sea."],
   ["折翼风磨","换上铜轴，旧磨坊就能重新锯木。","Broken mill","A new axle could set the saws turning again."],
   ["铆钉坞","木梁上烙着橡木集船匠的印章。","Rivet dock","A shipwright from Oak Market marked these beams."]],
  [["雾室","玻璃瓶里藏着一株还活着的兰苗。","Mist house","An orchid seedling survives under a glass bell."],
   ["山泉井","泉水流过紫色的根须，汇入药圃。","Spring well","A spring runs through violet roots into the garden."],
   ["行医亭","药师的最后一页手记写着解毒剂的配方。","Field surgery","An antidote fills the final page of the healer’s journal."]],
  [["信号房","远处的商船已经升起了求助旗。","Signal hut","A distant merchant ship hoists a distress flag."],
   ["断索桥","一道斜拉索垂进急流，划出安全的转弯线。","Cable bridge","A trailing cable marks a safe turn through the rapids."],
   ["避雷塔","塔顶的铜针仍在放出火花。","Storm spire","Sparks still flare from the copper rod."]]
];
const isleScene=(k,n)=>outerScenes[k][n].slice(en?2:0,en?4:2);
const relicBonus=k=>L(["受伤时抵消 2 点伤害，勘探船免风暴延误","采集休整减少 2 步，全队登岛体力 +2","点灯或探遗迹后恢复 5 体力","捕鱼后恢复 6 体力","伐木或采矿后恢复 4 体力","采药后恢复 3 生命","点灯后休整减少 4 步，本港信任 +1"][k],
  ["Block 2 damage. Survey ship ignores storm delays.","Gathering recovery −2 ticks. Survey stamina +2.","Recover 5 stamina after ruins or beacon work.","Fishing restores 6 energy.","Woodcutting and mining restore 4 energy.","Gathering herbs restores 3 health.","Beacon work saves 4 recovery ticks and gives the port 1 trust."][k]);
const outerStatus=r=>r.phase==="ashore"?L("已登陆 · 等待调查","Ashore · Survey ready"):
  (r.phase==="returning"?L("返航","Homebound"):L("出航","Outbound"))+" · "+(r.phase==="returning"?r.progress:r.path.length-1-r.progress)+L(" 海格"," tiles");
let outerIndex=0,outerWorld="",outerBusy=false;
function openOuter(k){
  const v=game.voyage;
  if(!v?.frontier||!game.outer)return;
  if(outerWorld!==v.id){outerWorld=v.id;outerIndex=0;}
  outerIndex=k??v.frontier.trip?.island??outerIndex;
  return showDeck(12);
}
function outerHit(x,y){
  if(!game?.outer||!game.voyage?.frontier||game.grotto?.active)return null;
  const i=game.outer.islands.findIndex(o=>{
    const [u,v]=point(o.center),a=Math.round((x-u)/scale)+4,b=Math.round((y-v)/scale)+4;
    return a>=0&&a<9&&b>=0&&b<9&&(o.land[b*9+a]==="1"||(a===4&&b===4));
  });
  return i<0?null:{isle:true,i};
}
function outerMini(){
  if(!game.outer)return;
  game.outer.islands.forEach((o,k)=>{
    const x=X(o.center)*2,y=Y(o.center)*2;
    for(let p=0;p<81;p++)if(o.land[p]==="1")rect(mini,x+(p%9-4)*2,y+(Math.floor(p/9)-4)*2,2,2,outerColors[k][1]);
    rect(mini,x-2,y-2,5,5,o.unlocked?"#ffed9f":"#344a59");
  });
  const r=game.voyage?.frontier?.trip;
  if(r){const p=r.path[r.progress];rect(mini,2*X(p)-2,2*Y(p)-2,5,5,"#fff");}
}
function isleGlyph(c,k,n,x,y,z){
  const [a,m,d,l,t]=outerColors[k];
  const ink={a,m,d,l,t,c:"#52c7ca",b:"#202b40",s:"#633c32",g:"#ffbb54",w:"#fff7db"};
  const rows=k>=3?[
    [
      ["...g.....","..ogg..w.","..sos....",".sbbbs...",".baaasb..","..sss....","bssbssbsb"],
      ["....a....","..aam..l.",".laam.md.","..dmmad..",".madmddm.","bdddadddb","..ccc...."],
      ["...sss...","..sagms..",".sagggms.","ssbbbbbs.","s.waw..s.","s.awaw.s.","sssssssss"]
    ],[
      ["m.......m","ss.....ss",".bgggggb.",".bwwwwgb.","..bsssb..","sbsbsbsbs","..b...b.."],
      ["..w...s..","..sw.sw..","...sgsw..","wsssgsssw","..wsgs...","..ws.ss..",".ssbggbs.","..sgggs..",".bsbbbsb."],
      ["...bb....","...bgsssb","...bs...g","...bs...s",".sssbs..b","bgssbsssg","bssbbsssb","..ccccc.."]
    ],[
      ["....m....","..bwawb..",".bwawawb.","bwacacawb","baammmaab","bwmtmtmwb","bmmtttmmb","bbbbbbbbb"],
      ["...tc....","..tcct...",".tgcccgt.","btccccctb","bssgsgssb",".bmcccmb.","..bbbbb.."],
      ["....b....","...bg....","..bwwwb..",".bwwgwwb.","btttttttb",".s.wgw.s.",".s..w..s.","bsssssssb"]
    ],[
      ["..s......","..sggg...","..sgg....","..s..w...","bbabbbb..","bwwbggb..","bmmbaab..","bbbbbbbbb"],
      ["s.......s","ss.....ss","swss.ssws","s.wsssw.s","s..ggg..s","bsbbbbbsb",".cc...cc."],
      ["....t....","...lt....","....t....","...gtg...","..bwwwb..","...bgb...","..bmamb..","..baamb..",".bbdddbb."]
    ]
  ][k-3][n]:n===0?[
      ["....g....","...bwb...","..bwwab..",".bwmaamb.","bwmmbammb","bambgbmmb","bbbbsbbbb"],
      ["...mmma..",".ammmtmm.","mmtmmtaam","mtmsssmmm",".msgggsm.",".swaaws..","..sbgs.l.",".bsssbsb.","bbbsbsbbb"],
      ["..w...w..",".w...w...","..w...w..",".ssbbsss.","bscccccsb","bcwcccwcb",".sbbsssb.","..bbbbb.."]
    ][k]:n===1?[
      ["..b...b..","..bl.ll..","..bg..b..","..b...b..","ssgggggss","bbbsbsbbb",".s.....s."],
      ["...b....l","...bs....","...bgg...","...bwwg..","l..bwwwg.",".s.b....s","bsssssssb",".bgggggb.","..bbbbb.."],
      ["...ddd...","..dttdd..",".dggtttd.","bdttddtdb","btdb.bdtb","bdb...bdb","bgb...bgb","bdb.c.bdb","bbscccbbb"]
    ][k]:
    [
      ["....l....","...lal...","..laaml..",".blaaaamb",".bammmadb","..bmddb..","...bdb...","..bgggb..",".bsbsbsb."],
      ["...ggg...","..bgggb..",".bammamb.","bmmmmmmmb",".sllllls.",".sggwggs.",".s.ggg.s.",".s..g..s.","bsssssssb"],
      ["....w....","...wg....","..gglg...","..tggtt..",".btttttb.","..bdddb..","..bgsgb..",".bdssddb.","bdddddddb"]
    ][k];
  sprite(c,rows,ink,Math.round(x-4*z),Math.round(y-(rows.length-1)*z),z);
}
function isleTerrain(c,o,k,x,y,z,time){
  const [a,m,d,l,t]=outerColors[k],size=Math.ceil(z);
  const cell=(p)=>[x+(p%9-4)*z,y+(Math.floor(p/9)-4)*z];
  for(let p=0;p<81;p++)if(o.land[p]==="1"){
    const [u,v]=cell(p);
    rect(c,u-z*.65,v-z*.48,z*1.32,z*1.4,"#59d2c0");
    rect(c,u-z*.53,v-z*.43,z*1.08,z*1.16,d);
  }
  for(let p=0;p<81;p++)if(o.land[p]==="1"){
    const [u,v]=cell(p),beach=[p-9,p+9,p-1,p+1].some(q=>o.land[q]!=="1");
    rect(c,u-z/2,v-z/2,size+.5,size+.5,beach?a:m);
    if(beach&&o.land[p+9]!=="1")rect(c,u-z/2,v+z*.5,size,Math.ceil(z*.14),d);
    if(z<10)continue;
    const f=Math.max(1,Math.floor(z/11));
    for(let j=1;j<5;j++)rect(c,u+z*((p*31+j*47)%19-9)/25,v+z*((j*31+p*29)%17-8)/23,2*f,f,j===1?l:d+"64");
    if(o.sites.includes(p)||p===67)continue;
    if((p+k)%3!==1){
      const rows=[
        ["...l..","..law.","l.amw.","wlamda","aamdmd",".dddd."],
        ["..aa..",".aamm.","ammmaa",".dddm.","..s...",".ss..."],
        ["..d...","..ta..",".datd.","dadmm.","mdsddt","dddddd"],
        ["....l.","a..lt.","al.t.a",".mttta","..mdm.","ddmddd"],
        [".a..a.","aalaal",".mamm.",".smms.","..ss..","ddssdd"],
        ["..l.t.","tlttl.",".tltt.","..mt..","m.ms.m",".dmmd."],
        ["...l..","t..al.",".tlma.","..adm.","..dmd.","dddddd"]
      ][k];
      sprite(c,rows,{a,m,d,l,t,s:"#714c46",w:"#f6fafa"},Math.round(u-3*f),Math.round(v-4*f),f);
    }
    if((p+k)%5===0)rect(c,u,v-z*.36+Math.sin(time/500+p)*2,f+1,f+1,l);
  }
  if(z>=8)o.sites.forEach((p,n)=>{const [u,v]=cell(p);isleGlyph(c,k,n,u,v,Math.max(1,Math.round(z/7)));});
  const post=game.voyage?.frontier?.posts?.find(b=>b.island===k);
  if(post&&z>=7){
    const [a,b]=cell(58),f=Math.max(1,Math.round(z/10));
    const house=(x,y)=>sprite(c,[
      "....bb.....","....bg.....","...rrr.....","..rlllr....",".rlllllr...","rbwwwwwbr..",".wbbwggw...","bwdwwggwb..","bwdwwwwwb..","bbbbbbbbb.."
    ],{b:"#242639",r:t,l:aColor,w:"#fce1aa",g:post.lean?"#eb5343":"#6ee3bb",d:"#533c32"},Math.round(x-4*f),Math.round(y-7*f),f);
    const aColor=outerColors[k][0];
    house(a,b);
    if(post.people>=6)house(a-z,b-z*.82);
    if(post.people>=10)house(a+z,b-z*.82);
    for(let i=0;i<Math.min(4,post.crates);i++){
      rect(c,a+z*.46+f*(i%2)*4,b+z*.17-Math.floor(i/2)*3*f,3*f,3*f,"#6e4229");
      rect(c,a+z*.46+f*(i%2)*4,b+z*.17-Math.floor(i/2)*3*f,2*f,2*f,"#f3b458");
    }
    if(post.mode!==3)for(let i=0;i<3;i++){
      const y=b-8*f-i*f*2;
      rect(c,a+Math.round(f*Math.sin(time/450+i)),y,2*f,f,"#fef4d470");
    }
  }
  const [u,v]=cell(67);
  for(let j=0;j<4;j++)rect(c,u-.4*z,v+(j-1)*z*.24,z*.82,Math.ceil(z*.2),j%2?"#945336":"#da9a59");
}
function drawOuter(now,w,h,labels){
  const v=game.voyage,chart=v?.frontier;
  if(!game.outer||!chart)return;
  const r=chart.trip,time=reduced||!game.speed?0:now;
  game.outer.islands.forEach((o,k)=>{
    const [x,y]=point(o.center);
    if(x< -6*scale||y< -6*scale||x>w+6*scale||y>h+6*scale)return;
    isleTerrain(ctx,o,k,x,y,scale,time);
    if(scale>=9)labels.push([x,y-4.7*scale-3,(o.unlocked?"◆ ":"◇ ")+isleName(k)]);
    if(r?.island===k&&r.phase==="ashore"){
      const p=r.trail.at(-1);
      sprite(ctx,[".bbb.","byyyb",".wsw.",".rar.","brrrb",".b.b."],{b:"#192936",y:"#ffd075",r:"#d85541",s:"#f7ac89",w:"#fff",a:"#ffcf61"},
        x+(p%9-4)*scale-5,y+(Math.floor(p/9)-4)*scale-10,2);
    }
  });
  if(!r||r.phase==="ashore")return;
  r.path.forEach((p,i)=>{if(i%2===0){const [x,y]=point(p);rect(ctx,x-2,y-2,4,4,"#fff5bcbd");}});
  const [x,y]=point(r.path[r.progress]),k=scale>=15?3:2;
  sprite(ctx,["....brrr.","...wb....","..wwbr...",".wwwbrr..","wwwwbrrr.","....b....","byyyyyyyb",".bsssssb.","..bbbbb.."],
    {b:"#21303d",s:"#ac6136",y:"#ffc263",r:"#ef604a",w:"#fff2ce"},x-4*k,Math.round(y-7*k+Math.sin(time/410)*2),k);
}

const petitionBook=[
  ["冰河涨潮","Rising ice","浮冰挤住渡口。守夜人想把一箱铜砂压在堤脚。","Ice crowds the ferry. The watch wants a copper crate as ballast.","压住堤脚","Ballast the pier","凿冰捕鱼","Cut fishing holes"],
  ["镜塔偏光","A crooked beam","镜塔的光偏向海面，鱼群和铜砂矿脉同时显形。","The mirror swings seaward, exposing a shoal and an ore seam.","照亮鱼群","Light the shoal","标出矿脉","Mark the seam"],
  ["冰窖裂缝","The cracked icehouse","冻土裂开，冰窖只够抢救一批货。","A crack runs through the cold store. Only one lot can be moved in time.","存下冻鱼","Save frozen fish","送铜支援母港","Donate copper"],
  ["长夜信号","The long night","一盏灯从海雾里靠近。船上有人想留下过冬。","A lantern approaches through fog. The crew ask to stay the winter.","收留船员","Host the crew","请教夜航","Learn night sailing"],
  ["树屋的客人","Guests in the canopy","拾丝人带着孩子来到空心树屋，想换一点吃的。","Silk gatherers bring their children to the hollow tree for a meal.","留宿一家","Offer a home","交换萤丝","Trade for silk"],
  ["芦苇结网","A weaver’s bargain","涨水带来整片芦苇，织工只能赶制一样东西。","Floodwater brings reeds. The weavers have time for a single order.","织鱼笼","Weave fish traps","做板材绑带","Bind panels"],
  ["夜渡无声","The silent ferry","水雾使渡口看不清岸边。老船工建议架一道绳桥。","Fog hides the landing. The ferryman proposes a rope bridge.","架桥引渡","Rig the bridge","暂留采丝","Gather silk ashore"],
  ["沉钟复响","The bell sounds twice","沉钟响了两次，鱼群跃出沼面，商队也听见了钟声。","The sunken bell rings twice. Fish leap and a caravan answers.","招徕商队","Invite traders","下网","Cast nets"],
  ["隔火带","The firebreak","炭窑的火星飘向屋顶。两队人都来借木梁。","Sparks drift onto the roofs. Two crews request beams.","搭遮棚","Cover the store","补修栈桥","Brace the pier"],
  ["温泉梯田","Hot spring terraces","泉眼分出一道支流。村民想引进育苗池或鱼塘。","A spring divides. The new channel can feed a nursery or a fishpond.","浇灌树苗","Water saplings","灌满鱼塘","Fill the fishpond"],
  ["熔岩封路","Lava across the road","熔岩封住下坡路，高地堆满待发的木料。","Lava cuts the downhill road. Stacks of timber wait on the ridge.","沿崖架索","Rig a cliff line","就地烧炭","Char on site"],
  ["烽台轮值","Beacon duty","烽台缺人值夜，海边的商船正在等信号。","The beacon lacks a night watch. A merchant ship waits for a signal.","请人值夜","Hire a watch","打出旗语","Signal by flag"],
  ["回游季","The returning shoal","黄昏海面全是鱼鳞的反光，晒场快装不下了。","Silver scales fill the bay at dusk. The drying racks are almost full.","备下鱼干","Dry the catch","分给渔户","Feed families"],
  ["鲸歌远去","Fading whale song","鲸群正在转向，渔人只来得及记下一条海流。","The whales turn. Fishers can chart just one current.","沿岸浅流","Chart the shallows","返港海流","Chart the crossing"],
  ["晒网棚漏雨","Rain on the racks","棚布破了一个洞，渔人担心湿网会发霉。","A torn awning leaves the nets wet and prone to rot.","加高网架","Raise the racks","拆网编笼","Weave new traps"],
  ["听潮石下","Under the tide stone","石脚下的鱼箱被藤壶包住。潮水只退一刻钟。","Barnacles cover the boxes. Low tide will last just minutes.","拆箱取鱼","Open the boxes","整箱送港","Dispatch the haul"],
  ["逆风磨盘","The mill turns backward","风向突然反转，磨盘需要人手重新装配。","The wind reverses. Millstones must be reset by hand.","校准磨盘","Align the stones","加固磨坊","Brace the mill"],
  ["轨道的尽头","End of the track","车站外的旧轨还能延伸到山坡或码头。","The old track could reach the hillside or the pier.","通向麦田","Reach the fields","通向码头","Reach the pier"],
  ["粮袋失窃","A missing sack","粮袋旁留下小兽脚印，守仓人想保护剩余的口粮。","Small tracks surround a torn sack. The keeper proposes two fixes.","改用吊仓","Hang the sacks","取回散粮","Gather spilled grain"],
  ["风车招工","Hands for the mill","两名水手会修磨轴，想用工时换食宿。","Sailors offer to repair the spindle for board and lodging.","安排住处","Settle a sailor","只修磨轴","Repair the shaft"],
  ["雾室凝露","Mist-house dew","兰花室里凝满露水，天亮前只能收集一槽。","Dew fills the orchid house. One trough can be saved before sunrise.","送往果园","Irrigate the orchard","分给居民","Share the water"],
  ["泉水的去处","The diverted spring","一股清泉从石下涌出。井边排起长队。","Fresh water wells up. A line forms by the spring.","开辟鱼塘","Dig a fishpond","搭建新屋","Build a home"],
  ["行医亭的药糖","Lozenges for the clinic","医师想带一批蜜饯回母港，帮孩子咽下苦药。","The doctor asks for sweets to help children swallow bitter medicine.","优先送医","Send to the clinic","留下做口粮","Keep for meals"],
  ["霉雨季","A damp season","阴雨已持续数日，果农们需要新的烘房。","Days of drizzle leave the growers needing a drying shed.","封好地窖","Seal the cellar","赶制蜜饯","Boil preserves"],
  ["引雷针","The lightning rod","雷击在山脊露出一条铜矿脉，也烧坏了塔顶。","A strike reveals copper on the ridge and burns the tower roof.","沿脉开采","Follow the seam","修补塔顶","Repair the tower"],
  ["桥上的旧缆","Cable on the bridge","桥索只剩半截。工程师可以修桥，也能改成长线钓组。","Half a cable remains. The engineer can mend the bridge or rig a longline.","连通船坞","Reconnect the dock","改制钓组","Rig the line"],
  ["雷声下的熔炉","The thunder forge","熔炉升温。学徒想试着锻造整批铜锭。","The furnace runs hot. Apprentices want to cast a batch of ingots.","连夜开炉","Cast through the night","邀请师傅","Invite a master"],
  ["信号房值守","A signal in the dark","母港传来急促的灯号，海边也有船只求援。","The port flashes an urgent code while boats call for help offshore.","答复母港","Answer the port","补给渔船","Resupply fishers"]
];
function petitionName(r){return L(...petitionBook[r.topic].slice(0,2))}
function postNews(v,b,o,request,managed){
  const book=b.petitions;
  const now=book?.current;
  const costs=[L("口粮","rations"),L("原料","raw"),L("货箱","crates")];
  const have=[b.food,b.raw,b.crates];
  const effects=["",
    L("晴天多捕 2 粮","Catch 2 extra food in fair weather"),
    L("有余粮时多采 2 原料","Gather 2 extra raw if food remains"),
    L("通航时按原价加运一箱，可超目标","Trade one extra crate above target on open routes"),
    L("吃饱后优先用 2 份原料加工一箱，随后照常装箱","If fed, pack one crate from 2 raw before normal packing"),
    L("有两日余粮时接纳 1 人，仅一次","Settle one person once with two days of food"),
    L("首次清晨补 6 粮，仅一次","Receive 6 food on the first dawn only"),
    L("每日保住 1 粮","Recover 1 food per dawn"),
    L("通航时加送一箱，母港免费收货，信任 +1","Donate one extra crate on open routes for +1 trust")
  ];
  const units=["",L("粮","food"),L("原料","raw"),L("箱","crates traded"),L("箱","crates packed"),L("人","settler"),L("粮","food"),L("粮","food"),L("箱","crates donated")];
  const plan=r=>o.petitions[r.topic%4];
  const desc=(r,a)=>{
    const x=plan(r),row=petitionBook[r.topic];
    const n=1+a*3;
    return {name:L(row[4+a*2],row[5+a*2]),cost:costs[x[n]]+" −"+x[n+1],poor:have[x[n]]<x[n+1],effect:x[n+2]};
  };
  const receipt=r=>{
    if(r.choice==null)return L("逾期，未扣款","Expired, no charge");
    const a=desc(r,r.choice);
    return a.name+" · "+a.cost+L(" · 实得 "," · Actual ")+r.result+" "+units[a.effect];
  };
  const label=L("岛上消息","Local news");
  const card=div("socPanel localNews",node("b",label));
  if(!now)card.append(node("small",L("暂无待处理消息","No open requests")));
  if(now){
    const row=petitionBook[now.topic];
    const deadline=now.choice==null?now.posted+3:now.started+4;
    card.append(node("b",petitionName(now)+" · "+L("还剩 ","Remaining ")+(deadline-b.days)+L(" 天"," days")),node("small",L(row[2],row[3])));
    if(now.choice==null){
      card.append(node("small",L("费用从当地库存扣除，持续四个清晨。满仓、封航或物资不足会影响实际效果。逾期不收费。","Pay once from local stock for four dawns. Capacity, blocked routes or shortages can limit results. Expiry is free.")));
      const parts=div("petitionChoices");
      for(const choice of [0,1]){
        const a=desc(now,choice);
        const blocked=b.mode===3&&[3,8].includes(a.effect)?L("请先复航","Reopen the pier first"):a.effect===5&&b.people>=12?L("住满了","At capacity"):a.poor?L("库存不足","Insufficient stock"):"";
        const button=request(a.name+" · "+a.cost,{kind:"petition",island:b.island,topic:now.topic,posted:now.posted,choice,tick:game.tick},"petitionAnswer",!managed||!!blocked);
        parts.append(div("socPanel",node("small",effects[a.effect]+(blocked?" · "+blocked:"")),button));
      }
      card.append(parts);
    }else card.append(node("small",effects[desc(now,now.choice).effect]),node("b",receipt(now)));
  }
  for(const r of [...book?.recent||[]].reverse())card.append(node("small","D"+r.posted+" · "+petitionName(r)+" · "+receipt(r)));
  return card;
}
function postGoods(k){
  return L(["冰脉铜砂","萤丝板","炭化木梁","鲸湾鱼干","风磨麦粉","兰露蜜饯","雷淬铜"][k],
    ["Glacial copper","Silkwood panels","Charred beams","Bay stockfish","Stoneground flour","Orchid preserves","Storm copper"][k]);
}
function outpostPanel(v,k,o,request){
  const c=v.frontier,b=c.posts?.find(p=>p.island===k);
  const village=v.living?.villages,managed=village?.society&&village.mode===2;
  const box=div("outerForge outpost",node("b",isleName(k)+" · "+L("常驻商站","Trading post")));
  if(!village?.society&&!b){
    box.append(node("small",L("在群岛生活中开放。","Available in Archipelago life.")));
    return box;
  }
  const [input,floor,output,qty,target]=o.exchange,p=v.ports[o.home],goods=lifeGoods();
  const text=s=>box.append(node("small",s));
  text(postGoods(k)+" ×1 → "+harborName(o.home)+" · "+goods[output]+" +"+qty+" / "+goods[input]+" −1");
  text(L("母港库存 ","Port stocks ")+goods[output]+" "+p.stock[output]+" / "+target+" · "+goods[input]+" "+p.stock[input]+L("，至少保留 "," · Reserve ")+floor);
  if(!managed)text(L("切换到世界管理的管理模式才能下令。","Switch to Manage in World to issue orders."));
  if(!b){
    const need=c.known[k]!==7?L("调查三个地标并返航。","Chart all three sites and return."):c.trip?L("等待船队返港。","Wait for the boat to return."):"";
    const cash=v.ledger,poor=cash.gold<4||cash.food<4||cash.wood<2;
    text(L("四名当地居民定居，开站口粮来自公账。每岛一座，永久保留。","Four locals settle here with food from shared cargo. One permanent post per island."));
    text(L("公账 ","Shared ")+cash.gold+L(" 金 · "," gold · ")+cash.wood+L(" 木 · "," wood · ")+cash.food+L(" 粮"," food"));
    if(need||poor)text(need||L("公账物资不足","Not enough shared cargo"));
    box.append(request(L("设站 · 4 金 2 木 4 粮","Found post · 4 gold, 2 wood, 4 food"),{kind:"found",island:k,tick:game.tick},"foundPost",!managed||!!need||poor));
    return box;
  }
  const status=[L("等待首个清晨","Awaiting first dawn"),L("已换货","Exchanged"),L("自主闭港","Pier held"),L("风暴停航","Gale"),L("航线受阻","Route blocked"),L("等待装箱","Waiting for a crate"),L("母港须保留物资","Below reserve"),L("母港库存充足","Port stocked"),L("缺粮停工","Hungry")];
  box.append(div("postCounters",
    ...[[L("居民","People"),b.people+"/12"],[L("口粮","Food"),b.food+"/24"],[L("商站原料","Local raw"),b.raw+"/16"],[postGoods(k),b.crates+"/8"]]
      .map(([label,n])=>div("socPanel",node("small",label),node("b",n)))));
  const [fish,raw,packed,sold]=b.last;
  const extras=b.petitions?.gains;
  text(L("最近清晨 · ","Last dawn · ")+status[b.status]+(b.lean>0?L(" · 缺粮 "," · Hungry ")+b.lean+"/3":"")+" · "+L("捕鱼 +","Food +")+fish+L(" · 采集 +"," · Raw +")+raw+L(" · 装箱 "," · Packed ")+packed+L(" · 交付 "," · Sent ")+sold);
  text(L("开站天数 ","Days ")+b.days+L(" · 缺粮 "," · Hungry ")+b.hunger+L(" · 迁入 "," · Arrivals ")+b.arrivals+L(" · 离开 "," · Departures ")+b.departures+L(" · 交付 "," · Exchanged ")+b.sold);
  if(extras?.some(n=>n>0))text(L("消息累计 · 口粮 +","Local news totals · Food +")+extras[0]+L(" · 原料 +"," · Raw +")+extras[1]+L(" · 另装箱 "," · Special batches ")+extras[2]+L(" · 入住 "," · Settled ")+extras[3]+L(" · 另交付 "," · Extra deliveries ")+extras[4]);
  text(L("每四人每天需要 1 粮。商站自采原料，每 3 份装一箱，与勘探船分账。风暴停捕停航，连续三天缺粮会有人离开。","One daily ration per four residents. Three local raw units make a crate. Survey cargo stays separate. Gales stop fishing and shipping. Three hungry days drive one resident away."));
  text(L("换货六次且每次有两日余粮，可吸引一名新居民。缺粮会打断进度。","Six exchanges with two days of food attract one settler. Hunger resets progress.")+" "+b.stable+"/6");
  const modes=[L("均衡","Balanced"),L("优先捕鱼","Fish first"),L("优先出口","Export"),L("闭港备货","Hold")];
  const help=[L("口粮低于两日需求加 2 时增派渔民。","More fishers below two days of food plus two units."),L("不足四日口粮时全员捕鱼。","Everyone fishes below four days of food."),L("只留一名渔民，缺粮时全员捕鱼。允许母港超目标收货，最多 60。","One fisher unless supplies run low. Deliver beyond the port target, up to 60."),L("维持均衡生产，暂停换货。","Balanced production without trade.")];
  text(modes[b.mode]+" · "+help[b.mode]);
  box.append(div("outerTabs",...modes.map((name,mode)=>request((b.mode===mode?"✓ ":"")+name,{kind:"manage_post",island:k,mode,tick:game.tick},mode===b.mode?"managePost active":"managePost",!managed||mode===b.mode))));
  box.append(postNews(v,b,o,request,managed));
  return box;
}
function outerBook(v){
  const c=v.frontier,r=c.trip,k=outerIndex,o=game.outer.islands[k],here=r?.island===k;
  const generation=game.generation,lock=game.speed!==0||game.grotto?.active;
  const cooldown=Math.max(0,c.ready[k]-game.tick);
  const supply=["ore","herb","wood","food","ore","herb","wood"][k],material=tr(names[supply]),cost=material+" ×1";
  const heading=(text)=>node("b",text);
  const hint=(text)=>node("small",text);
  const nFound=i=>c.known[i].toString(2).split("1").length-1;
  const request=(label,order,cls,disabled=false)=>{
    const b=btn(label,async()=>{
      if(b.disabled||outerBusy)return;
      if(["found","petition","recover","distribute"].includes(order.kind)&&!confirm(isleName(k)+" · "+label+"?"))return;
      outerBusy=true;b.disabled=true;
      try{
        const ok=await command({action:"Outer",instance:v.id,generation,revision:c.revision,order});
        if(!ok)await poll();
        if(ok&&order.kind==="investigate")chime();
      }finally{
        outerBusy=false;
        if(tab===12&&game.voyage?.id===v.id)draw();
      }
    },cls);
    b.disabled=!!(disabled||lock);return b;
  };
  const focus=()=>{
    closeDeck();closePort();recalled=null;setFollow(false);
    const point=here&&r.phase!=="ashore"?r.path[r.progress]:o.center;
    cx=X(point);cy=Y(point);scale=25;
  };
  const book=div("outerBook");
  page.replaceChildren(book);
  const tabs=div("outerTabs",...game.outer.islands.map((isle,i)=>{
    const pending=c.posts?.find(p=>p.island===i)?.petitions?.current;
    const b=btn(isleName(i)+"　"+(isle.unlocked?nFound(i)+"/3":"◇")+(pending&&pending.choice==null?" ✉":""),()=>openOuter(i),i===k?"on":"outerPick");
    b.dataset.island=i;return b;
  }));
  book.append(tabs);
  const info=div("outerInfo"),left=div("outerMap");
  const view=node("canvas","");view.width=view.height=288;
  const pen=view.getContext("2d");rect(pen,0,0,288,288,"#174957");
  for(let n=0;n<61;n++){
    const x=(n*107)%288,y=(n*193)%288;
    rect(pen,x,y,8,2,"#5ed1c359");rect(pen,x+9,y-2,4,2,"#8ce7d93c");
  }
  isleTerrain(pen,o,k,144,144,32,0);
  left.append(view);
  const ashore=here&&r.phase==="ashore";
  if(ashore){
    const grid=div("outerGrid");
    const pos=r.trail.at(-1),distances=new Map([[pos,0]]),queue=[pos];
    for(const p of queue)for(const q of [p-9,p+9,p-1,p+1]){
      if(o.land[q]!=="1"||distances.has(q)||Math.abs(q%9-p%9)>1)continue;
      distances.set(q,distances.get(p)+1);queue.push(q);
    }
    for(let p=0;p<81;p++){
      if(o.land[p]!=="1"){grid.append(node("span",""));continue;}
      const n=o.sites.indexOf(p),d=distances.get(p),done=n>=0&&r.events[n]!=null;
      const title=(n>=0?isleScene(k,n)[0]:p===67?L("码头","Jetty"):L("小径","Trail"))+" · "+d+L(" 步"," steps");
      const b=request(p===pos?"⚑":done?"✓":n>=0?String(n+1):r.trail.includes(p)?"·":"",
        {kind:"walk",cell:p},"outerCell",p===pos||d>r.energy);
      b.dataset.cell=p;b.title=title;b.ariaLabel=title;
      b.dataset.state=p===pos?"here":done?"done":n>=0?"event":"trail";
      grid.append(b);
    }
    left.append(grid);
  }
  const stock=div("outerStock",heading(oreName(k)+" ×"+c.rare[k]),hint(L("公账 ","Fund ")+v.ledger.gold+L(" 金"," gold")+" · "+material+" ×"+v.ledger[supply]));
  info.append(stock);
  if(!v.ledger[supply]&&!lock&&(!r||ashore)){
    const good=["food","wood","herb","ore"].indexOf(supply);
    const offer=v.ports.flatMap((p,h)=>p.stock[good]?[{h,price:game.prices[h][good]+(p.route?0:3)}]:[]).sort((a,b)=>a.price-b.price)[0];
    const person=game.agents.findIndex((_,i)=>!rescueLocked(i)&&game.field?.mission.agent!==i&&
      !(game.post?.active&&v.mail.at(-1).agent===i)&&v.contracts.current?.agent!==i&&
      !(i>0&&(v.event===7||v.event===8&&!v.waiting)));
    if(offer&&person>=0){
      const price=offer.price,title=L("补购 ","Buy ")+cost+" · "+harborName(offer.h)+" · "+price+L(" 金"," gold");
      const buy=btn(title,async()=>{
        if(buy.disabled||outerBusy||!confirm(title+"?"))return;
        buy.disabled=true;outerBusy=true;
        try{
          await command({action:"Trade",instance:v.id,port:offer.h,good,person,order:v.supplies,quote:price});
          await poll();
        }finally{outerBusy=false;if(tab===12&&game.voyage?.id===v.id)draw();}
      },"outerBuy");
      buy.disabled=price>v.ledger.gold;
      info.append(buy);
      if(buy.disabled)info.append(hint(L("公账不足，可选择免费调查。","Short on gold. A free survey is still available.")));
    }else info.append(hint(L("暂时无法补购，可选择免费调查。","No purchase available. A free survey is still available.")));
  }
  if(o.sequence){
    const plan=[
      L("在渔人灶休整，带回 6 粮。","Rest at the hearth to bring back 6 food."),
      L("深入调查风磨，带回 4 木 2 铜。","Excavate the mill for 4 wood and 2 ore."),
      L("在行医亭送回记录，深入调查雾室。带回 3 药，救治最多 3 人。","Deliver the field notes and excavate the mist house. Bring back 3 herbs and treat up to 3 patients."),
      L("在断索桥标记水道，返航时至少剩 2 体力。修复航线并增加 4 信任。","Mark the bridge channel. Keep 2 stamina for the return. Reopen the route and add 4 trust.")
    ][k-3];
    const done=here?r.sequence||[]:[],order=o.sequence;
    const failed=done.some((n,i)=>n!==order[i])||(here&&(
        k===3&&r.events[0]>0||k===4&&r.events[1]===0||k===5&&(r.events[0]===0||r.events[2]>0)||k===6&&(r.events[1]>0||r.energy<2&&r.events[0]!=null)));
    const next=o.contract?L("返航可交付","Ready to deliver"):failed?L("本次已错过，仍可采集","Missed this trip. Materials still count."):L("调查顺序 ","Survey order ")+order.map((n,i)=>(i<done.length?"✓":"")+(n+1)).join(" → ");
    info.append(div("outerProject",heading(harborName(o.home)+" · "+L("援助 ","Aid ")+c.projects[k-3]),hint(plan),hint(next)));
  }
  if(game.grotto?.active){
    info.append(btn(L("请先完成潮窟行动","Finish the cave expedition first"),()=>showDeck(7)));
  }else if(game.speed){
    info.append(btn(L("暂停并操作","Pause to interact"),()=>command({action:"Speed",value:0}),"outerPause"));
  }
  const passage=()=>{
    if(game.speed)return;
    if((v.waiting||surveyWaiting())&&!v.auto)
      info.append(btn(L("先处理来信，再继续航行","Resolve the letter to continue sailing"),()=>showDeck(0),"outerStory"));
    else info.append(btn(L("继续时间 · 3 倍速","Resume at 3×"),()=>command({action:"Speed",value:3}),"outerResume"));
  };
  if(here){
    if(r.find!=null)info.append(heading(L("已装船 · ","Aboard · ")+findInfo(v,r.find).name));
    info.append(heading(outerStatus(r)),hint(L("货舱 ","Hold ")+r.hold+" · "+L("风暴延误 ","Storm delays ")+r.weather));
    if(ashore){
      info.append(hint(L("点击地图格子行进，每格消耗 1 体力。剩余 ","Click land to walk. One stamina per tile. Left ")+r.energy));
      const sites=div("outerSites");
      const pos=r.trail.at(-1);
      for(const [n,p] of o.sites.entries()){
        const done=r.events[n]!=null;
        const b=request((done?"✓ ":(o.season||o.tide===n?"★ ":"")+(n+1)+" ")+isleScene(k,n)[0],{kind:"walk",cell:p},"outerWalk",
          p===pos||left.children[1].children[p].disabled);
        b.dataset.point=n;sites.append(b);
      }
      info.append(sites);
      const n=o.sites.indexOf(pos);
      if(n>=0){
        const [title,scene]=isleScene(k,n);
        info.append(heading(title),hint(scene));
        const item=3*k+n,d=findInfo(v,item);
        if(d.known&&r.find==null){
          info.append(heading(d.title+" · "+d.name),hint(d.story),hint(d.how+" → "+d.cost));
          if(r.events[n]!=null){
            if(d.why)info.append(hint(d.why));
            else info.append(request(L("装船 · ","Load · ")+d.name+" · "+d.cost,{kind:"recover",item,tick:game.tick},"findRecover"));
          }
        }
        if(r.events[n]==null){
          const light=L(["营地休整 · 体力 +4","标记水道 · 返程免风暴延误","送回记录 · 母港信任 +2"][n],
              ["Rest · +4 stamina","Mark safe passage home","Deliver log · +2 trust at home"][n]);
          info.append(request(light+" · "+oreName(k)+" +1",{kind:"investigate",choice:0},"outerLight"),
            request(L("深入调查","Excavate")+" · "+cost+" → "+oreName(k)+" +"+(o.season||o.tide===n?3:2),
            {kind:"investigate",choice:1},"outerDig",!v.ledger[supply]));
        }else info.append(hint(L("已调查 · ","Surveyed · ")+oreName(k)+" +"+(1+r.events[n])));
      }else info.append(hint(L("到达编号地标可触发事件。","Walk to a numbered site. ")+(o.season?L("★ 全岛丰产","★ Rich season"):L("★ 高产点 ","★ Rich site ")+(o.tide+1))));
      info.append(request(L("召回小艇并返航","Recall skiff and return")+" · "+r.hold,{kind:"return"},"outerReturn"));
    }else{
      const bar=node("progress","");bar.max=r.path.length-1;bar.value=r.phase==="returning"?bar.max-r.progress:r.progress;
      info.append(bar,hint(L("航行使用世界时间。返港后货物入库，岛屿休养两天。","Sailing uses world time. Cargo lands on return. Islands recover in two days.")));
      passage();
    }
  }else if(r){
    info.append(btn(isleName(r.island)+" · "+outerStatus(r),()=>openOuter(r.island),"outerBack"));
  }else if(!o.unlocked){
    info.append(heading(L("航线尚未开通","Uncharted waters")),hint(L("在上一座岛调查两处不同地标并返航。","Survey two different landmarks on the previous island and return.")),
      btn(isleName(k-1)+" ↗",()=>openOuter(k-1),"outerPrev"));
  }else{
    info.append(heading(harborName(o.home)+" → "+isleName(k)),
      hint(L(["冰峡里散落着失事勘探队的物资。","萤火照出芦苇间沉没的神祠。","火山灰下埋着一支失踪船队的线索。","跟着鲸群寻找新的渔场。","修好风磨，为船坞备料。","沿药师的足迹寻找解毒花。","沿着失联信号抢修港口。"][k],
        ["Supplies from a lost expedition lie beneath the ice.","Fireflies lead to a shrine lost among reeds.","Volcanic ash hides traces of a missing convoy.","Follow the whales to new fishing grounds.","Repair the mill to supply the shipyard.","Retrace a healer’s search for an antidote.","Follow a distress signal and reopen the harbor."][k])),
      hint(k+1<game.outer.islands.length&&nFound(k)<2
        ?L("调查两处不同地标并返航，解锁下一航线。","Survey two distinct landmarks and return to chart the next passage.")
        :nFound(k)===3
          ?L("地标已全部记录，再次出航可继续收集材料。","All sites charted. Return for more materials.")
          :L("还有 ","Uncharted sites · ")+(3-nFound(k))+L(" 处地标等待调查。","")),
      hint(L("登岛体力 ","Stamina ")+game.outer.endurance+" · "+(o.season?L("丰产季","Rich season"):L("高产点 ","Rich site ")+(o.tide+1))),
      request(cooldown?L("恢复还需 ","Recovers in ")+cooldown+L(" 步"," ticks"):L("派出勘探船 · ","Launch survey · ")+o.cost+L(" 金"," gold"),
        {kind:"sail",island:k},"outerSail",cooldown||v.ledger.gold<o.cost));
    if(v.ledger.gold<o.cost)info.append(hint(L("公账金币不足","Insufficient shared gold")));
    if(c.last)info.append(hint(L("上次返港 ","Last landing ")+isleName(c.last[0])+" · "+oreName(c.last[0])+" +"+c.last[2]));
    if(cooldown)passage();
  }
  info.append(btn(L("在地图上查看","Locate on map"),focus,"outerLocate"));
  book.append(div("outerSplit",left,info),outpostPanel(v,k,o,request),findLocker(v,k,request));
  book.append(div("outerForge",heading(relicName(k)+"　"+oreName(k)+" ×3"),hint(relicBonus(k)),
    hint(L("下方可预览试穿效果。每人一件，拆解返还全部材料。仅限在港时更换。","Preview fit below. One per traveler. Salvage refunds all materials. Refit only while docked.")),
    div("outerTabs",...game.agents.map((a,i)=>{
      const item=c.gear[i];
      const b=item==null?request(travelerName(i)+" · "+L("锻造","Forge"),{kind:"forge",item:k,traveler:i},"outerMake",!!r||c.rare[k]<3):
        request(travelerName(i)+" · "+relicName(item)+" · "+L("拆解","Salvage"),{kind:"salvage",traveler:i},"outerSalvage",!!r);
      const preview=node("canvas","");
      preview.width=80;preview.height=64;preview.setAttribute("aria-hidden","true");
      traveler(preview.getContext("2d"),40,58,i,3,"idle",0,0,false,null,item??k);
      b.prepend(preview);b.dataset.traveler=i;return b;
    }))));
}

function siteStage(c,x,y,z,site,now){
  const fraction=Math.min(1,Math.max(0,(game.tick-site.start)/Math.max(1,site.ready-site.start)));
  const tier=Math.floor(fraction*3);
  const pal={s:"#663e34",d:"#392c36",w:"#ffdb91",m:"#bd9c73",a:"#f58647",b:"#75d7c0",h:"#fff3ce"};
  const stamp=(rows,dx,dy)=>sprite(c,rows,pal,x+z*dx,y+z*dy,z);
  rect(c,x-z,y-2*z,12*z,3*z,"#422b37ac");
  stamp([".wwwwwwww.","mmmmmmmmmm","dmdmdmdmdm"],0,-3);
  if(tier>=1)stamp(["s..s..s..s","s..s..s..s","s..s..s..s","ssssssssss","s..s..s..s","s..s..s..s"],0,-8);
  if(tier>=2)stamp(["....aa....","...awwa...","..awwmaa..",".awwmmaaa.","aaaaaaaaaa","dwwbwwbwwd"],0,-12);
  const lift=Math.round(Math.sin(now/280)*1.5);
  stamp([".s.......s","wwwwwwwwww","s.s......s","s..s.....s","s...s....s","s....s...s","s.....s..s","s......s.s","s.......ss","s........s"],0,-10);
  stamp(["...s........","..sws.......",".swwwwwwwwsw","s..s......w."],-1,-15);
  rect(c,x+9*z,y-11*z,z,z*(4+lift),"#533b34");
  stamp(["swws","dssd"],8,-7+lift);
  stamp([".aaa.","wwwww",".hhs.",".bbb.","sbsbs",".s.s."],-2,-5);
  rect(c,x-z,y+z,12*z,z,"#313344");
  rect(c,x-z,y+z,12*z*fraction,z,"#ffe277");
}
function portArt(c,w,x,y,z,night,now){
  const pal={a:"#ef8355",w:"#ffe8b6",d:"#2e2d3d",s:"#8a4932",g:"#69ad68",b:"#3b8b98",f:"#ffc96a",l:night?"#ffec93":"#52728b",h:"#fbffff"};
  const forms=[
    ["....g....","..ggwgg..",".ggwwwgg.","ggwwhwwgg","dwwhhhwwd","dwlwhwlwd","dwwssswwd","gdgsssgdg"],
    ["..fffff..",".faaaaaf.","faaaaaaaf","dwwssswwd","dwlssslwd","dwwssswwd","sfsfsfsfs","ddddddddd"],
    ["....h....","...fhf...","..fhwhf..","..dsssd..","...dwd...","...dld...","..dwwwd..",".dsssssd."],
    ["..s.....s","..sfffffs","..s...s.s","..s..s..s","w.s.s...w","swwwwwwws",".sssssss.","bdbdbdbdb"]
  ];
  const unit=Math.max(1,Math.round(z*.65));
  if(w.active)siteStage(c,x-23*z,y-4*z,z,w.active,now);
  w.buildings.forEach((done,i)=>{
    if(done==null)return;
    const u=x+(i-2)*11*unit,v=y-3*unit;
    if(i===2&&night){
      const pulse=11+Math.sin(now/500);
      for(let n=1;n<=3;n++)rect(c,u+(4-n)*unit,v-n*unit,2*n*unit,n*2*unit,"#ffdc7425");
      rect(c,u+5*unit,v+unit,pulse*unit,unit,"#ffe39a90");
    }
    sprite(c,forms[i],pal,u,v,unit);
  });
}
function seasonalSky(now,w,h,phase){
  if(scale<10)return;
  const t=reduced||!game.speed?0:now;
  if(game.storm){
    for(let n=0;n<36;n++){
      const x=(n*419+t*.053)%(w+30)-15,y=(n*97)%h,a=(t/700+n*.29)%1;
      rect(ctx,x-7*a,y,4*a+1,1,"#c4f4ff89");
      rect(ctx,x+3*a,y,4*a+1,1,"#c4f4ff89");
      rect(ctx,x-3*a,y+2,6*a+1,1,"#c4f4ff72");
    }
  }
  for(let n=0;n<(game.storm?7:3);n++){
    const x=((n*367+t*(game.storm?.042:.011))%(w+256))-128;
    const y=(n*173+29)%(h*.85);
    const shade=game.storm?"#162b4744":"#182e441c";
    for(const [dx,dy,len] of [[-40,-20,69],[-60,-10,112],[-86,0,164],[-93,10,201],[-64,20,140],[-20,30,42]])
      rect(ctx,x+dx,y+dy,len,10,shade);
    if(game.storm)for(let a=0;a<6;a++){
      const offset=Math.floor((t/60+a*11)%60);
      rect(ctx,x+a*23-60-offset*.45,y+34+offset,1,10,"#cbeffa77");
    }
  }
  if(!game.storm&&phase===1){
    for(let j=0;j<19;j++){
      const x=(j*479+t*.009)%w,y=(j*211+8*Math.sin(t/610+j))%h;
      rect(ctx,x,y,2,2,"#ffffa5ce");
      if(Math.sin(t/300+j)>.4)rect(ctx,x-2,y-2,6,6,"#fffa9f30");
    }
  }
}
// Harbor elevations use a 320 x 120 pixel grid and the same census as the map.
function harborVista(c,k,d,town,era,hour,season,storm,clock){
  const night=hour<6||hour>=19, dusk=hour===6||hour===18, snow=season===3;
  const p=(x,y,w,h,color)=>rect(c,x,y,w,h,color);
  const rand=n=>((Math.imul(n+239*k+83,2654435761)>>>8)%997)/997;
  const ink=night?"#181c38":"#363145",wood=night?"#59394b":"#8f513c",stone=night?"#4b5072":"#a69789";
  const gold=night?"#ffca68":"#ffd178",foam=night?"#59769a":"#b4ecdc";
  const roof=["#ce4a38","#207e76","#42619a","#ae5732","#883d6d"][k];
  const light=["#ff9451","#5fc5a1","#8fc5dd","#f2aa48","#e7889a"][k];
  const skies=storm?["#27304b","#42576a","#647482","#85928e","#aec1af"]:night?
    ["#171c3f","#23265a","#393371","#60447c","#a76488"]:dusk?
    ["#664d89","#aa668b","#ef837e","#f5ae73","#ffdc92"]:
    ["#3886b7","#58aaca","#78c8d9","#a3e0de","#ffedbc"];
  const water=night?["#203051","#24385e","#36507a"]:storm?["#344c62","#416476","#57848b"]:["#116281","#187f91","#399f9f"];
  for(let i=0;i<5;i++)p(0,11*i,320,16,skies[i]);
  const sun=244-33*k;
  if(night&&!storm)for(let n=0;n<76;n++)p(rand(n)*319,rand(4*n+23)*40,1,1,n%4?"#ffe9b6":"#a9d6ed");
  if(!storm){
    for(let y=-10;y<=10;y++){
      const w=Math.round(Math.sqrt(101-y*y));
      p(sun-w,23+y,2*w+1,1,night?"#fffbd9":"#fff2bc");
    }
    if(night)for(let j=0;j<5;j++)p(sun+2-j,17+3*j,2,1,"#d5cdb6");
  }
  for(let i=0;i<8;i++){
    const x=(rand(82+i)*400+clock/(storm?180:670))%400-60,y=6+rand(131+i)*32;
    for(let l=0;l<6;l++){
      const h=3+Math.floor(rand(12*i+l)*6);
      p(x+7*l,y-h,14,h,night?"#615682":storm?"#525a74":"#fff4d4");
      p(x+7*l-3,y,19,2,night?"#433d69":storm?"#40506a":"#e4e5d5");
    }
  }
  for(let layer=0;layer<2;layer++)for(let x=0;x<320;x+=2){
    const height=8+Math.floor(7*Math.cos(x/26+k)+Math.sin(x/8+k*2)*4+rand(x)*3)+layer*5;
    const y=58-height+layer*10;
    p(x,y,2,75-y,layer?(night?"#292c52":"#437983"):(night?"#49446f":"#77a8a5"));
    if(y<44&&snow)p(x,y,2,3,"#eff7ef");
  }
  for(let y=63;y<120;y++){
    p(0,y,320,1,water[y<80?2:y<100?1:0]);
    const shift=Math.sin(y*74+clock/350)*4,span=2+rand(y)*12;
    if(!storm)p(sun-span+shift,y,span*2,1,night?"#b2a7d6":"#f2e7a5");
  }
  for(let n=0;n<230;n++)p((rand(n+25)*320+clock/190)%320,64+rand(n*3)*56,1+rand(n*5)*8,1,n%6?water[n%3]:foam);
  const rock=(x,y,w)=>{
    for(let l=0;l<5;l++)p(x-l*3,y+4*l,w+6*l,5,[snow?"#e8e7db":"#8bb661","#956846","#66453c","#493747",ink][l]);
    for(let n=0;n<w*.5;n++)p(x+rand(n)*w,y+6+rand(n+1)*11,4,1,stone);
    for(let j=0;j<3;j++)p(x-14+j*8,y+21+j,w+28-16*j,1,j===0?foam:water[2]);
  };
  rock(24,73,185);rock(264,62,30);
  function pine(x,y,z){
    p(x-1,y-11*z,2,11*z,ink);
    for(let j=0;j<3;j++)for(let i=0;i<7;i++){
      const w=Math.floor((1+i+j)*z*.7);
      p(x-w,y-18*z+j*4*z+i*z,2*w+1,z,night?"#20374b":"#22554e");
      p(x-w,y-18*z+j*4*z+i*z,w,z,snow?"#f9f7e9":night?"#41586a":season===2?"#ef9a42":"#78a74e");
    }
  }
  for(let i=0;i<36;i++)pine(22+i*5,75+rand(i)*6,1+Number(i%5===0));
  const windows=night?"#ffca6b":"#386079";
  function house(x,y,w,h,tint,cap,high=false){
    p(x-2,y-h-1,w+4,h+2,ink);
    p(x,y-h,w,h,night?"#72617b":"#ffe2ad");
    p(x+w-5,y-h,5,h,night?"#453952":"#bc845d");
    for(let l=0;l<Math.floor(h/7);l++){
      p(x,y-h+7*l,w,1,wood);
      for(let n=2;n<w-5;n+=6){
        p(x+n,y-h+2+7*l,4,5,ink);
        p(x+n+1,y-h+3+7*l,2,3,night&&((x+n+l)%3===0)?"#5c5568":windows);
      }
    }
    p(x+Math.floor(w/2)-2,y-6,5,6,ink);
    p(x+Math.floor(w/2)-1,y-5,3,5,wood);
    const rise=Math.floor(w*.38)+(high?5:0);
    for(let j=0;j<rise;j++){
      const a=Math.floor(j*(w/2+2)/rise),b=y-h-j;
      p(x-3+a,b,w+6-a*2,1,ink);
      if(j>0)p(x-2+a,b,w+4-a*2,1,j>rise-3&&snow?"#f7ffff":j%3===0?cap:tint);
      if(j>0)p(x-2+a,b,Math.max(1,Math.floor(w*.26)-a*.4),1,cap);
    }
    p(x+Math.floor(w/2)-2,y-h-rise,5,1,ink);
  }
  const occupied=Math.min(8,d.wards||0);
  for(let n=0;n<occupied;n++)house(37+n*20,72,16,17+(n%3)*5,roof,light);
  const homes=Math.min(9,2+d.built[0]+Math.ceil(occupied/2));
  for(let n=0;n<homes;n++)house(22+n*20,81,17,10+3*(n%3),n%2?roof:"#995049",n%2?light:"#ef9556");
  const seat=era?.charters?.realms.some(r=>r.seat===k);
  const crest=["#8befaf","#ffbf59","#e3a4fa"][era?.control[k]]||"#fff4dc";
  const flag=(x,y)=>{
    p(x,y,1,13,ink);
    for(let j=0;j<13;j++){
      const f=y+1+Math.round(Math.sin(j*.45-clock/200));
      p(x+1+j,f,1,j>9?4:6,crest);p(x+1+j,f+5,1,1,ink);
    }
  };
  house(86,81,36,23,roof,light);
  house(95,66,16,20,roof,light,true);
  if(k===0){
    // Tide mill with four rotating canvas blades.
    for(let b=0;b<4;b++)for(let i=2;i<18;i++){
      const a=b*Math.PI/2+clock/1400;
      const x=103+Math.sin(a)*i,y=46+Math.cos(a)*i;
      p(x-1,y-1,3,3,wood);if(i>6)p(x+Math.cos(a)*2-1,y-Math.sin(a)*2-1,3,3,"#ffefcd");
    }
    p(101,44,5,5,ink);p(102,45,3,3,gold);
  }else if(k===1){
    for(let j=-11;j<=11;j++){
      const h=Math.floor(Math.sqrt(125-j*j));
      p(103+j,45-h,1,h,j%4?night?"#3aa091":"#97eed4":ink);
    }
    p(101,32,5,1,ink);p(103,28,1,5,ink);
  }else if(k===2){
    for(const x of [78,122]){
      p(x,36,8,41,ink);p(x+1,36,5,40,stone);
      for(let y=38;y<66;y+=8)p(x+1,y,5,3,wood);
      for(let n=0;n<4;n++){
        const j=(clock/220+n*4)%16;
        p(x+1+j*.7,32-j,4+j*.3,3+j*.15,night?"#726984":"#eee2cb");
      }
    }
  }else if(k===3){
    p(150,35,4,45,ink);p(148,35,44,3,wood);p(188,38,1,18,ink);
    for(let n=0;n<16;n++)p(151+n,36+n,3,2,ink);
    p(182,55,13,11,ink);p(183,56,11,9,"#ca8648");p(188,56,1,9,wood);
  }else{
    for(const x of [88,117])house(x,66,9,22,roof,light,true);
    p(98,46,11,11,ink);p(99,47,9,9,gold);p(103,48,1,5,ink);p(103,51,4,1,ink);
  }
  if(seat)flag(103,15);
  for(let n=0;n<6;n++)pine(190+n*4,81,1+(n%3===0?1:0));
  for(let n=0;n<3;n++)pine(262+n*13,67,1);
  for(let y=0;y<26;y++){
    const w=4+Math.floor(y/9);
    p(278-w,39+y,w*2,1,ink);p(279-w,39+y,w*2-2,1,y%14<5?roof:"#ffe8c5");
  }
  p(271,32,14,9,ink);p(273,33,10,6,gold);p(275,34,4,4,"#fffec9");p(270,40,16,2,wood);
  for(let i=0;i<7;i++)p(271+i,32-i,14-i*2,1,roof);
  if(night||storm)for(let j=0;j<64;j++)p(271-j,36-j*.1+Math.sin(clock/1000)*j*.12,1,2+j*.22,"#fff6a534");
  for(let x=42;x<=200;x+=14){p(x,83,3,15,ink);p(x+1,84,1,11,wood);}
  p(38,84,178,4,ink);p(38,84,178,2,"#d59654");
  for(let i=0;i<Math.min(11,Math.ceil(town.residents/10));i++){
    const x=42+(i*23+Math.floor(clock/(170+i*7)))%142;
    p(x,78,3,6,ink);p(x,78,3,2,"#ffc882");p(x-1,80,5,3,i%2?light:gold);
  }
  const ship=(x,y,z)=>{
    for(let n=0;n<4;n++)p(x+n*z,y+n*z,(20-2*n)*z,z,n===1?wood:ink);
    p(x+9*z,y-16*z,z,16*z,ink);
    for(let j=1;j<13;j++){
      p(x+10*z,y-(14-j)*z,Math.ceil(j*.6)*z,z,j===9?roof:"#ffefcd");
      p(x+(9-Math.ceil(j*.5))*z,y-(13-j)*z,Math.ceil(j*.5)*z,z,"#e5ba80");
    }
    p(x+10*z,y-16*z,4*z,z,light);p(x+2*z,y+5*z,17*z,1,foam);
  };
  ship(217+Math.sin(clock/2600)*6,94+Math.sin(clock/340),2);
  ship(308-(clock/190)%95,79+Math.cos(clock/530),1);
  ship(15+Math.sin(clock/1600)*7,103+Math.cos(clock/390),1);
  if(storm||snow)for(let n=0;n<96;n++)p((rand(n)*320+clock/85)%320,(rand(91+n)*120+clock/(storm?6:40))%120,1,storm?4:1,"#efffff99");
  if(night)p(0,0,320,120,"#201c5a29");
}

function requestBook(){
    const titles=[
      L("空仓的码头","Empty wharves"),L("工坊复工","Restart the mill"),L("药师的订单","An apothecary’s order"),
      L("石门下的路","Beyond the stone gate"),L("守夜人的晚餐","Night watch supper"),L("灯油税","The lamplight levy"),
      L("邻里的药箱","A neighbor’s medicine"),L("悬赏令","A bounty at sea"),L("新生礼","A cradle of grain"),
      L("一张和谈桌","A table for two"),L("磨砺新兵","A recruit’s trial"),L("群岛补给线","The last mile")];
    const work=[
      L("商会送达货物","Guild shipments delivered"),L("本港产出原料","Local workshop production"),L("本港加工成品","Finished products made here"),
      L("队伍攻克遗迹","Ruins cleared"),L("旅人在本港积累服务分","Traveler service here"),L("商会缴税","Guild tax paid"),
      L("居民互相照料","Acts of neighborly care"),L("击败遗迹首领","Ruin bosses defeated"),L("群岛新生儿","Children born"),
      L("成功调解争执","Disputes mediated"),L("远征队获得经验","Raider XP earned"),L("五港中最低累计收货量提升","Raise the lowest port delivery total")];
    const quantities=[4,3,2,2,5,2,3,1,3,4,1,3],targets=[3,2,1,1,2,3,1,1,1,1,2,1];
    return {titles,work,quantities,targets};
}
function hazardBook(){
    const title=i=>i===4?L("战区封锁","Blockade"):disasterName(i);
    const threat=[
      L("损失 5 木和 2 药，繁荣 −12，2 人待诊。通航港封航两天。","Lose 5 wood and 2 herbs, 12 prosperity and add 2 patients. Open routes close for two days."),
      L("损失 7 木、3 药和 1 铜，繁荣 −14，3 人待诊。","Lose 7 wood, 3 herbs, 1 ore and 14 prosperity. Add 3 patients."),
      L("损失 6 粮和 1 药，繁荣 −10，3 人待诊。","Lose 6 grain, 1 herb and 10 prosperity. Add 3 patients."),
      L("损失 4 粮、2 木和 3 药，繁荣 −13，2 人待诊。","Lose 4 grain, 2 wood, 3 herbs and 13 prosperity. Add 2 patients.")
    ];
    return {title,threat};
}

// Read-only references. Every preview uses the current snapshot, never a simulated order.
const eventHints=[
  [
    ["有候诊者","Someone is waiting for care"],
    ["粮少于 22 加人口的四分之一","Food below 22 plus one quarter of the population"],
    ["林火或霜冻造成损失未满六天，或药少于 15 加人口的五分之一","Herbs below 15 plus a fifth of residents, or wildfire or frost damage in the last six days"],
    ["封航或洪水造成损失未满六天","Closed route or flood damage within six days"],
    ["铜矿不足 12","Fewer than 12 ore"],
    ["本港旅人体力低于 70","A local traveler below 70 energy"],
    ["处于战区封锁","A blockade"],
    ["首领情报为零","No boss intel"],
    ["木材不足 16","Fewer than 16 wood"],
    ["繁荣低于 80","Prosperity below 80"],
    ["已攻克本港遗迹","Local ruins cleared at least once"],
    ["人口至少 24","At least 24 residents"],
    ["有本港旅人","A traveler calls this port home"],
    ["已成为城镇","Town status"],
    ["相关势力的外交关系低于 2","Local diplomatic standing below 2"],
    ["通航且港款不足 20 金","Open route with less than 20 port gold"]
  ],
  [
    ["当日洪水且航路关闭","Flood today and route closed"],
    ["当日林火","Wildfire today"],
    ["当日赤潮","Red tide today"],
    ["当日霜冻","Frost today"],
    ["处于战区封锁","A blockade"],
    ["粮食不超过两天口粮与 18 中较大者","Food at or below two days of meals or 18, whichever is higher"],
    ["木材不足 10","Fewer than 10 wood"],
    ["药草低于一周用量加 12 和每名候诊者 2 份","Herbs below one week of doses plus 12 and 2 per waiting patient"],
    ["铜矿不足 7","Fewer than 7 ore"],
    ["至少两人候诊","At least two waiting patients"],
    ["繁荣低于 88","Prosperity below 88"],
    ["港款低于 23 金且通航","Open route with less than 23 port gold"],
    ["在世成年居民未满 30 岁且经验不足 10","A living adult below 30 with less than 10 XP"],
    ["本港旅人生命低于 80","A local traveler below 80 HP"],
    ["本港旅人体力低于 60","A local traveler below 60 energy"],
    ["攻克过遗迹且情报少于 2","Local ruins cleared and fewer than 2 intel"],
    ["相关势力的外交关系为负且双方未交战","Negative standing without active war in this zone"],
    ["本港处于休战区","A local truce"],
    ["有未成年居民","A child lives here"],
    ["涉及本港居民的关系中存在单向负信任","A resident has a tie with negative trust in either direction"],
    ["本港有出发后还需超过 30 步才到的货船","An outbound shipment has over 30 ticks left"],
    ["夏季且通航","Open summer route"],
    ["居民至少 60 人","At least 60 residents"],
    ["已成镇且至少 18 粮","Town with at least 18 food"]
  ],
  [
    ["风暴影响商站","Storm at the post"],
    ["当地丰产季","Local harvest season"],
    ["至少 2 箱待运","At least 2 crates"],
    ["不足 12 人且口粮至少 3","Fewer than 12 residents and at least 3 rations"],
    ["已成交过且口粮至少 3","A sale on record and at least 3 rations"],
    ["有原料且无风暴","Raw material in stock without a storm"],
    ["航路中断或至少 4 箱待运","Route closed or at least 4 crates"],
    ["已装过箱且仍有存货","At least one crate packed and still holding cargo"]
  ]
];
const eventGroups=()=>[L("全部","All"),L("委托","Requests"),L("港口来信","Letters"),L("公议","Assembly"),L("商站","Posts"),L("灾情","Hazards"),L("回访","Finds"),L("货单","Freight"),L("邻里","Neighbors"),L("使团","Missions"),L("学堂","School"),L("巡护","Patrol"),L("首领","Bosses"),L("旧日邀约","After the voyage")];
function eventRows(v){
  const s=v.living?.villages?.society;
  if(!s)return [];
  const rows=[],goods=lifeGoods();
  const section=n=>()=>openCouncil(game.voyage,n);
  const add=(group,i,title,condition,detail,when,link)=>{
    rows.push({group,id:group+"-"+i,title,condition,detail,when,link});
  };
  const deadline=(k,d)=>harborName(k)+L(" · 截止于清晨 D"," · Due at dawn D")+d;
  const wait=(k,d)=>harborName(k)+L(" · 结算 D"," · Result D")+d;
  const r=s.requests,a=r.open;
  const {titles,work,quantities,targets}=requestBook();
  titles.forEach((name,n)=>{
    const done=r.deliveries[n]+r.projects[n];
    add(1,n,name,L("每三天征集，需通航且港款至少 18 金。每轮十二类各一次。","Checks every third day. Open route, 18 port gold or more. Each type once per cycle."),
      goods[n%4]+" ×"+quantities[n]+L(" 换 5 金，或 "," for 5 gold or ")+work[n]+" ×"+targets[n]+L(" 换 8 金 · 完成 "," for 8 gold · Completed ")+done,
      a?.kind===n?deadline(a.port,a.posted+6):"",section(8));
  });
  const l=s.mail?.pending;
  harborLetters().forEach(([title,body],n)=>{
    add(2,n,title,L("第 2 天起每六天 · ","Every six days from D2 · ")+L(...eventHints[0][n]),body,
      l?.n===n?(l.reply?wait(l.k,l.reply[1]+2):deadline(l.k,l.posted+4)):"",section(12));
  });
  const m=s.forum?.open;
  forumStories().forEach(([title,body,x,y],n)=>{
    add(3,n,title,L("结局后 · ","After the ending · ")+L(...eventHints[1][n]),
      x+" / "+y+L(" · 提案 "," · Proposed ")+(s.forum?.offered[n]||0),
      m?.n===n?(m.vote?wait(m.k,m.vote[1]+3):deadline(m.k,m.day+3)):"",section(16));
  });
  if(v.frontier&&game.outer)petitionBook.forEach((line,n)=>{
    const k=Math.floor(n/4),post=v.frontier.posts?.find(b=>b.island===k),p=post?.petitions?.current;
    const cond=game.outer.islands[k].petitions[n%4][0];
    const status=p?.topic!==n?"":(p.choice==null?L("截止商站日 D","Due on post day D")+(p.posted+3):L("商站结算 D","Post result D")+(p.started+4));
    add(4,n,L(line[0],line[1]),isleName(k)+" · "+(post?"":L("需设站 · ","Found a post · "))+L(...eventHints[2][cond]),
      L(line[4],line[5])+" / "+L(line[6],line[7])+L(" · 收到 "," · Received ")+(post?.petitions?.offered[n%4]||0),
      status,async()=>{await openOuter(k);(page.querySelector(".localNews")||page.querySelector(".outpost"))?.scrollIntoView({block:"center"})});
  });
  const hazards=hazardBook();
  for(let n=0;n<5;n++){
    const forecast=(game.villageInfo.warnings||[]).filter(([,k,i])=>i===n).map(([d,k])=>harborName(k)+" · D"+d);
    const threat=n===4?L("战争爆发，争议港可能损失 1 木、3 铜和 8 繁荣，新增 1 位候诊者。","When war starts the disputed port can lose 1 wood, 3 ore and 8 prosperity, adding a patient."):hazards.threat[n];
    add(5,n,hazards.title(n),L("结局后 · 可能损失上限","After the ending · Maximum impact"),threat+L(" · 遭遇 "," · Recorded ")+(s.incidents?.events[n]||0),
      forecast.join(" / "),section(15));
  }
  if(v.frontier&&game.outer)findBook.forEach((_,i)=>{
    const d=findInfo(v,i);
    add(6,i,d.title,L("回访 · ","Revisit · ")+d.spot+" · "+d.how+" → "+d.cost,
      d.story+" · "+d.name+" · "+d.use+" / "+d.gift,d.status,d.open);
  });
  billBook.forEach((_,i)=>{
    const d=billInfo(v,i);
    add(7,i,d.title,d.route+" · "+d.reason,d.body+" · "+d.input+" / "+d.charge+" → "+d.benefit+" · "+d.bonus,d.when,d.open);
  });
  if(game.villageInfo.questions)questionBook.forEach((_,i)=>{
    const q=s.questions?.open,d=neighborhoodQuestion(i);
    const when=q?.topic!==i?"":q.answer?wait(q.home,q.answer[1]+3):deadline(q.home,q.day+3);
    add(8,i,d.title,L("六日互助日记 · ","Six-day journal · ")+d.why,d.body+" · "+d.choices.join(" / ")+L(" · 提问 "," · Asked ")+(s.questions?.offered[i]||0),when,section(19));
  });
  if(game.villageInfo.envoys)envoyBook.forEach((_,i)=>{
    const d=envoyDetails(i),pending=s.missions?.active.filter(o=>o?.topic===i)||[];
    const when=pending.map(o=>deadline(o.zone,o.day+(d.state?2:1))).join(" / ");
    add(9,i,d.title,d.phase+" · "+d.body,d.terms.join(" / ")+L(" · 发布 "," · Posted ")+(s.missions?.offered[i]||0),when,section(20));
  });
  if(game.villageInfo.courses)pupilBook.forEach((_,i)=>{
    const d=pupilInfo(i),o=s.schoolhouse?.open;
    const when=o?.topic===i?deadline(o.home,o.day+Math.min(2,18-o.age)):"";
    add(10,i,d.title,d.family+L(" · 年龄 "," · Age ")+d.age+"–"+(d.age+1),d.body+" · "+d.goals.join(" / ")+L(" · 来信 "," · Letters ")+(s.schoolhouse?.offered[i]||0),when,section(21));
  });
  if(game.villageInfo.rangers)rangerBook.forEach((_,i)=>{
    const d=rangerInfo(i),b=s.rangers,o=b?.open;
    const x=b?.recent.findLast(x=>x.choice===1&&x.report.topic===i);
    const end=x&&(x.report.calendar+d.days)*360;
    const when=o?.topic===i?deadline(o.home,o.day+1):x&&v.living.habitats[x.report.home].care?.[d.resource]?.[1]===end&&x.report.day+d.days>s.era.day?wait(x.report.home,x.report.day+d.days):"";
    add(11,i,d.title,d.condition+" · "+d.body,d.cost+" · "+d.local+" / "+d.pay+" · "+d.care,when,section(22));
  });
  if(game.villageInfo.maneuvers)signalBook.forEach((_,i)=>{
    const d=moveInfo(i),b=s.era.quest.signals;
    add(12,i,d.title,d.boss+" · "+d.turn+" · "+d.body,L("抢攻 ","Break ")+d.paths[1]+L(" / 掩护 "," / Cover ")+d.paths[2],b?.active?.topic===i?d.turn:"",section(6));
  });
  if(game.villageInfo.echoes)echoBook.forEach((_,i)=>{
    const d=echoInfo(i),x=v.living.echoes?.entries.at(-1);
    add(13,i,d.title,d.origin+" · "+d.body,d.supply+" / "+d.work+" · "+d.reward,x?.topic===i&&x.status<=1?echoDue(x):"",section(23));
  });
  return rows;
}
let eventView=null;
function eventPage(v){
  if(!v.living?.villages?.society)return showDeck(11);
  if(!eventView||eventView.id!==v.id)eventView={id:v.id,category:0,active:false,query:"",offset:0};
  const state=eventView,old=page.querySelector(".eventIndex");
  if(old?.ref===state&&old.langEN===en){old.refresh();return}
  const search=node("input","");
  search.type="search";
  search.placeholder=L("查名称、条件、港口或效果","Find a name, condition, port or effect");
  search.setAttribute("aria-label",search.placeholder);
  search.value=state.query;
  const change=patch=>{Object.assign(state,{offset:0},patch);render()};
  const active=btn("",()=>change({active:!state.active}),"eventActive");
  const pageSize=6,stats=node("small","");
  stats.setAttribute("aria-live","polite");
  const turn=dir=>{state.offset+=pageSize*dir;render();journal.scrollTop=0};
  const prev=btn(L("上一页","Previous"),()=>turn(-1),"eventPrev"),next=btn(L("下一页","Next"),()=>turn(1),"eventNext");
  const list=div("stockList"),names=eventGroups();
  const buttons=names.map((name,i)=>btn(name,()=>change({category:i}),"eventGroup"));
  const panel=div("itemLedger islandCouncil eventIndex",
    div("stockTools",btn(L("← 指南","← Guide"),()=>showDeck(11),"eventBack"),search,active),
    div("socTabs stockFilter",...buttons),
    node("small",L("符合条件后才有机会出现。商站从当地第 4 天开始，还需能支付至少一种方案。亮起的条目包括待处理、执行中和预警。","Conditions allow an event but do not guarantee it. Posts require day 4 and one affordable choice. Highlights include open decisions, work underway and warnings.")),
    div("stockHeader",prev,stats,next),list);
  panel.ref=state;
  panel.langEN=en;
  let signature="";
  function render(){
    const world=game.voyage;
    if(world?.id!==state.id)return;
    const rows=eventRows(world);
    $("caption").textContent=L("事件手册","Event guide")+" · "+rows.length;
    const needle=state.query.trim().toLowerCase();
    const matches=rows.filter(r=>(!state.active||r.when)&&[r.title,r.condition,r.detail,r.when].some(t=>t.toLowerCase().includes(needle)));
    const chosen=matches.filter(r=>state.category===0||r.group===state.category);
    chosen.sort((a,b)=>Number(!!b.when)-Number(!!a.when));
    const count=chosen.length;
    state.offset=Math.max(0,Math.min(state.offset,(Math.ceil(count/pageSize)-1)*pageSize));
    const slice=chosen.slice(state.offset,state.offset+pageSize);
    const counts=names.map((_,j)=>matches.filter(r=>j===0||r.group===j).length);
    const live=rows.filter(r=>r.when).length;
    const key=JSON.stringify([slice,counts,state.category,state.active,state.offset,live,rows.length]);
    if(signature===key)return;
    signature=key;
    active.textContent=L("当前","Active")+" "+live;
    active.setAttribute("aria-pressed",String(state.active));
    buttons.forEach((b,j)=>{
      b.textContent=names[j]+" "+counts[j];
      b.hidden=j!==0&&!rows.some(r=>r.group===j);
      b.setAttribute("aria-pressed",String(j===state.category));
    });
    prev.disabled=!state.offset;
    next.disabled=state.offset+pageSize>=count;
    stats.textContent=count?(state.offset+1)+"–"+(state.offset+slice.length)+" / "+count:L("没有匹配项","No matches");
    const cards=slice.map(r=>{
      const badge=r.group===5?hazardArt(Number(r.id.split("-")[1])):node("b",["","⚓","✉","◆","⚑","⚠","❖","▤"][r.group]);
      const go=btn(L("前往","Open")+" ↗",()=>{if(game.voyage?.id===state.id)r.link()},"eventGo");
      go.setAttribute("aria-label",r.title+" · "+go.textContent);
      const text=div("stockText",node("b",r.title+" · "+names[r.group]),node("small",r.condition),node("small",r.detail));
      if(r.when)text.append(node("strong",r.when));
      const card=div("inventoryRow"+(r.when?" liveEvent":""),div("stockStamp",badge),text,go);
      card.dataset.event=r.id;
      return card;
    });
    if(!count)cards.push(btn(L("清除筛选条件","Clear all filters"),()=>{search.value="";change({category:0,active:false,query:""})},"eventClear"));
    list.replaceChildren(...cards);
  }
  search.oninput=()=>change({query:search.value});
  panel.refresh=render;
  page.replaceChildren(panel);
  render();
}

const findBook=[
  ["失温的信使","The shivering courier","信使攥着最后一剂药。用药救他，带走那只冻住的药瓶。","Spend a herb to help a stranded courier and take his frozen vial.","冻封药瓶","Frozen vial"],
  ["冰面下的锚声","Tapping under the ice","冰下传来船锚碰撞声。沿旧水道轻装寻回脱落的锚链。","Follow the sheltered channel and recover a length of chain under the ice.","冰锚链","Ice chain"],
  ["未署名的航线","The unsigned course","出高价收购镜塔铭文的拓本，辨读其中的返航坐标。","Buy a rubbing of the mirror tower inscriptions to decipher a route home.","镜塔拓片","Mirror rubbing"],
  ["萤群换巢","A new nest","树屋的梁柱已朽。搭好新巢，收取留在旧巢的茧。","Build a dry nest and collect discarded cocoons from the rotting beams.","空萤茧","Glow husks"],
  ["无人牵的渡船","A rope without a ferryman","船索断了。追上小船，找回装在浮标中的储物筒。","Chase the drifting boat and retrieve a waterproof tube inside the buoy.","浮标筒","Buoy capsule"],
  ["钟下的供盘","Beneath the bell","退潮后，守祠人愿拿盐渍口粮换一顿热饭。","The keeper will trade pickled stores for a hot meal at low tide.","守祠盐篓","Keeper’s salt basket"],
  ["失压的温泉","The silent springs","泉眼不再冒汽。用铜箍封住裂口，收集溢出的矿盐。","Seal a vent with an ore collar and gather the mineral salts left by the leak.","温泉结晶","Spring crystals"],
  ["烧红的龙骨","The glowing keel","废船下埋着耐火木。等潮水浸凉，撬下一截龙骨。","Wait for the tide to cool a wreck before prying loose a section of fire-hardened keel.","耐火龙骨","Charred keel"],
  ["最后一道烽烟","A final smoke signal","风把飞灰吹进哨兵的眼睛。为他敷药，换取完好的火种。","Treat a lookout injured by hot ash. He offers a live ember in a clay box.","蓄火罐","Ember pot"],
  ["不能熄的火","Keep the hearth lit","替搁浅的渔家添柴，他们将最后一锅鱼汤装进竹筒。","Fuel a stranded family's stove. They pack the last pot of broth into bamboo flasks.","竹筒鱼羹","Bamboo broth"],
  ["浅滩鲸歌","Whales in the shallows","沿低鸣寻找困在潮池的小鲸。引它入水，拾起被冲下的鲸须。","Follow a calf’s call, lead it out of a tidal pool and collect washed-up baleen.","漂鲸须","Drift baleen"],
  ["晒网棚的赌约","The net mender’s wager","补网人认为断绳还能救。给他铜针，看他把破网织成兜。","Supply a copper needle and watch a net mender turn torn mesh into a sling.","编绳兜","Braided sling"],
  ["空车倒滑","Runaway tram","沿轨追上失控的空车，拉紧手闸，取下断裂的制动块。","Catch a runaway tram and set its handbrake. Salvage the damaged brake shoe.","铜闸瓦","Brake shoe"],
  ["风磨换齿","A missing tooth","用一份木料试出齿距，磨坊主把剩下的一组齿送给船队。","Cut a wooden template. The miller gives you the spare cogs once the gears mesh.","榆木齿轮","Elm cogs"],
  ["船匠的印记","The shipwright’s mark","找到给铆钉坞打样的老工匠，付工钱取走一包样件。","Pay the retired dock smith for the rivets stamped with his old mark.","试样铆钉","Sample rivets"],
  ["雾中的花粉","Pollen in the mist","给苗床铺上药草防虫，雾散后装好第一批种子。","Protect the seedbed with herbs and gather the first seeds as the mist lifts.","雾兰籽","Mist orchid seeds"],
  ["倒流的井","The backward spring","循水声潜入井底，疏通根系，取回一只封着泉水的瓶子。","Clear roots below the waterline. A sealed flask rises with the spring.","紫泉水","Violet water"],
  ["缺页的药方","The missing page","用口粮招待归来的药师，换取他补写的药方。","Offer the returning healer a meal. He writes out the missing page.","解毒方笺","Antidote slip"],
  ["陌生的旗语","An unfamiliar flag","信号房的旗手饿得无力挥旗。分他一餐，学会他独有的旗语。","Share a meal with the exhausted lookout and learn his code for signaling another ship.","旗语卡","Signal card"],
  ["急流上的结","A knot over the rapids","在桥的断口换上新铜扣，回收浸过油的旧索。","Fit a new copper shackle at the break and recover a length of oiled cable.","浸油缆","Oiled cable"],
  ["雷击后的蓝光","Blue after lightning","搜索雷击留下的蓝光，趁潮涨前把熔砂装进陶罐。","Follow a blue glint in the sand. Collect lightning glass before the tide comes in.","雷熔砂","Lightning glass"]
];
function findInfo(v,i){
  const k=Math.floor(i/3),n=i%3,o=game.outer.islands[k],c=v.frontier,r=c.trip;
  const [a,price,fee,crew,take,port,give,trust]=o.finds[n];
  const [zh,enName,zs,es,zi,ei]=findBook[i],name=L(zi,ei);
  const goods=[...lifeGoods(),L("金","Gold"),L("体力","Stamina")];
  const known=!!(c.known[k]&(1<<n)),local=r?.island===k&&r.phase==="ashore";
  const here=local&&r.trail.at(-1)===o.sites[n],done=local?r.events[n]:null;
  const available=price===5?r?.energy:v.ledger[["food","wood","herb","ore","gold"][price]];
  const qty=c.finds?c.finds.landed[i]-c.finds.gifts[i]-c.finds.crew[i]:0;
  const spot=isleName(k)+" · "+isleScene(k,n)[0];
  const how=[L("轻装调查","Light survey"),L("深入调查","Excavate"),L("任意调查","Either survey")][a];
  const cost=goods[price]+" ×"+fee;
  const home=v.ports[o.home],over=home.stock[port]+give>60;
  const use=L("入公账","Keep")+" · "+goods[crew]+" +"+take;
  const gift=harborName(o.home)+" · "+goods[port]+" +"+give+L(" · 信任 +"," · Trust +")+Math.min(trust,Math.max(0,100-home.trust));
  const why=!known?L("首次调查后需返港","First survey and return required"):
    r?.find===i?L("已装船","Aboard"):
    qty>=3?L("仓满，先分配","Locker full"):
    r?.find!=null?L("本航次已有货物","Skiff full"):
    done==null?how:
    a!==2&&a!==Number(done>0)?L("调查方式不符，下次回访再试","Wrong survey. Try again next trip"):
    !here?L("返回地标取货","Return to the site"):
    available<fee?L("物资或体力不足","Insufficient supplies or stamina"):"";
  const status=!why?L("可装船","Ready to load"):r?.find===i?why:(!r&&qty>0?L("待分配 ×","In port ×")+qty:"");
  const open=async()=>{
    await openOuter(k);
    const el=page.querySelector('[data-find="'+i+'"]');
    if(el){el.focus({preventScroll:true});el.scrollIntoView({block:"center"})}
  };
  return {title:L(zh,enName),story:L(zs,es),name,known,spot,how,cost,use,gift,qty,over,why,status,open};
}
function findLocker(v,k,request){
  const box=div("outerForge findLocker",node("b",L("地标回访","Return surveys")),
    node("small",L("调查地标并返港，再次到访时按提示调查，另付装船费用。每航次一件，每种最多存三件。返港后可分配给船队或母港。","Survey and return first. On a later trip survey as shown, then pay to load one find. Store three per type. Allocate to crew or home port when docked.")));
  for(let i=k*3;i<k*3+3;i++){
    const d=findInfo(v,i),card=div("findCard",node("b",d.name+" ×"+d.qty+" / 3 · "+d.title),
      node("small",d.spot+" · "+d.how+" → "+d.cost+" · "+(d.status||d.why)),node("small",d.story));
    card.dataset.find=i;card.tabIndex=-1;
    if(d.qty&&!v.frontier.trip){
      const order={kind:"distribute",item:i,tick:game.tick};
      card.append(request(d.use,{...order,gift:false},"findUse"),
        request(d.gift+(d.over?L(" · 仓满"," · Full"):""),{...order,gift:true},"findGift",d.over));
    }else card.append(node("small",d.use+" / "+d.gift));
    box.append(card);
  }
  return box;
}

const billBook=[
  ["谷仓的长队","Lines at the granary","搬运工只能在卸货间隙进食。把谷粉蒸成能单手拿的饭团。","Dockhands eat between loads. Steam grain into cakes they can hold in one hand.","蒸谷团","Steamed grain cakes"],
  ["被压弯的药架","The sagging herb rack","仓库的木架在连日潮气中弯折，送一套烘干撑条。","Humid air has warped the dispensary shelves. Send kiln-dried braces.","烘木撑条","Kiln braces"],
  ["筛粉工的咳嗽","The miller's cough","药铺想试试用米浆包住苦药，让磨坊帮工也肯服下。","The clinic wants to coat bitter remedies in rice starch for mill workers.","米衣丸","Rice-coated pills"],
  ["断齿的石磨","A mill with broken teeth","磨坊暂借药碾磨粉，急需整套金属轴套。","Workers are using an apothecary’s mortar until new mill bearings arrive.","磨轴套","Mill bearings"],
  ["河堤上的诊棚","A tent on the levee","村民打算把义诊棚搬上河堤。送去能拆装的桌架。","A traveling clinic needs portable frames for its tables above the high water line.","行医桌架","Clinic trestles"],
  ["下井前的一餐","Before the descent","采矿班要提前一更下井，食堂请人送耐放的香草饼。","The mine shift starts early. Send herb flatbread that keeps through the night.","香草饼","Herb flatbread"],
  ["坑口缺枕木","A gap in the rails","矿车陷在湿泥中。给坑口送涂过草木油的短枕木。","Ore carts sink in the mud. Treat short sleepers with plant oil to keep rails level.","油浸枕木","Oiled sleepers"],
  ["灯下的灼痕","Lamp burns","换灯油时几位学徒烫伤手背，药师需要洁净的敷料。","Apprentices burned their hands refilling lamps. Send clean dressings.","薄荷敷贴","Mint dressings"],
  ["油槽的裂纹","Cracks in the oil vat","作坊用砂袋围住漏油的铜槽，急等一套补片。","Sandbags surround a leaking copper vat. Patch the seam with shaped plates.","槽壁补片","Vat patches"],
  ["雨季的脚步","Wet boots","井下石阶湿滑，脚伤反复发作。药铺征集防潮药膏。","Miners return with sores from wet boots. The dispensary needs waterproof salve.","防潮膏","Boot salve"],
  ["封住鼠道","A trail through the sacks","木仓粮袋屡被咬破，敲制一批带铜封的口粮罐。","Rats gnaw through sacks in the timber yard. Send sealed tins of grain.","铜封粮罐","Sealed grain tins"],
  ["工匠用餐券","A meal for the sawyers","木匠愿用一捆锯好的板材换码头工带来的一餐。","Sawyers offer a bundle of cut planks in exchange for a meal from the docks.","锯齐板","Trimmed planks"],
  ["木刺难拔","Splinters","船坞的夹板耗尽，新学徒受伤后只能等木工赶制。","New hires wait for treatment. The shipyard has run out of splints.","手指夹板","Finger splints"],
  ["锈蚀的钉箱","Rust in the nail chest","旧钉全锈在一起，用药液除去锈壳再封箱。","Clean the rust off a chest of seized nails with an herbal wash.","除锈钉","Restored nails"],
  ["锯棚向海边延伸","The seaward sawmill","工头要让新收的徒工有地方落锯，请船队带一套框架。","The foreman needs a bay for new apprentices. Pack a timber frame with metal ties.","锯棚构件","Sawmill frame"],
  ["粮船进水","A leaking grain boat","湿粮不能久存，换用衬好木片的干粮匣。","Water spoiled the last grain shipment. Send fresh rations in lined boxes.","衬木粮匣","Lined ration boxes"],
  ["盐场的挡风墙","Windbreak for the salt pans","盐花被风卷走，送去可以用铜扣连成墙的板材。","Wind scatters the harvest. Fit boards with metal clasps to build a windbreak.","扣合木屏","Linked windbreaks"],
  ["白光刺眼","Glare off the flats","晒盐人从白地里回来后眼睛刺痛，诊所征集洗眼液。","The flats reflect the noon sun. Workers need eye wash when they return.","清眸水","Eye wash"],
  ["车床的余料","Offcuts at the lathe","用废木烧炭，替盐工把旧铜线熔成新锭。","Fire the kiln with offcuts to recast old copper wire for the salt workers.","回炉锭","Recast ingots"],
  ["给巡盐员的行囊","The salt patrol","巡盐员要连走几晚。用两份口粮换一批药囊送到集合点。","A long patrol is forming. Trade food for medicine pouches before the march.","巡路药囊","Patrol pouches"],
  ["腌菜坛的盖子","The pickle crock","第一批咸菜腌好，把多余的菜和口粮一起捎回田埂。","Pack the season’s first pickles with a meal for the field crews.","田头腌菜","Field pickles"],
  ["虫蛀的谷斗","Weevils in the measure","装谷的木斗被虫蛀空，备好药熏过的新木料。","Boring beetles have ruined the grain measures. Send fumigated timber.","熏蒸木方","Treated timber"],
  ["挑盐人的旧伤","The salt carrier's shoulder","挑盐人的肩伤总复发。用平整的木条托住敷盐包。","A carrier’s shoulder keeps giving out. Fit a warm salt pack to a wooden support.","热盐托","Salt compress"],
  ["秋播换犁","Before the furrows","铁匠愿用一套犁刃换两份现成口粮，赶在开垦前送到。","The smith will trade plowshares for two meals. Send them before tilling begins.","犁刃组","Plowshares"],
  ["密封药窖","The apothecary cellar","地下药窖不断受潮，送带金属盖的干燥药罐。","Damp has reached the medicine cellar. Pack dry herbs in metal-capped jars.","封蜡药罐","Waxed herb jars"]
];
function billInfo(v,i){
  const s=v.living.villages.society,k=Math.floor(i/5),h=(k+1)%5;
  const [signal,kind,qty,fee,effect,units,rep]=game.villageInfo.bills[i],g=lifeGoods();
  const [zh,eng,story,translation,cargo,crate]=billBook[i];
  const lane=s.bills?.active[k],b=lane?.item===i?lane:null;
  const title=L(zh,eng),name=L(cargo,crate),body=L(story,translation);
  const route=harborName(k)+" → "+harborName(h);
  const reason=[L("粮低于 22 加半数人口（向下取整）","Grain below 22 plus half the population, rounded down"),
    L("木少于 18、停工多于加工，或至少 48 人的港口每三天检修","Under 18 wood, more stalls than finishes, or maintenance every third day at 48+ residents"),
    L("有候诊者，或药少于 12 加四分之一人口（向下取整）","Patients waiting, or herbs below 12 plus a quarter of the population, rounded down"),
    L("铜少于 12、有进口余料，或城镇每四天保养设备","Under 12 ore, imported inputs on hand, or town upkeep every fourth day"),
    L("通航且至少 12 人","Open route with 12+ residents")][signal];
  const input=g[kind]+" ×"+qty,charge=L("金","Gold")+" ×"+fee;
  const benefit=effect===4?L("诊疗 ×","Treat ×")+units+L("，余量转药"," with surplus as herbs"):
    effect===5?g[1]+" +"+Math.ceil(units/2)+" · "+g[3]+" +"+Math.floor(units/2):g[effect]+" +"+units;
  const bonus=L("准时信任上限 +","Timely trust up to +")+rep;
  const available=v.ledger[["food","wood","herb","ore"][kind]];
  const when=!b?"":b.payment==null?L("预订截止于清晨 D","Book before dawn D")+(b.posted+4):
    (b.sailed==null?L("待装船","Queued"):L("在途","At sea"))+" · "+(s.era.day>b.posted+4?L("已延误","Late"):L("准时至 D","On time through D")+(b.posted+4));
  const open=async()=>{
    await openCouncil(game.voyage,18,k);
    const el=page.querySelector('[data-bill="'+i+'"]');
    if(el){el.focus({preventScroll:true});el.scrollIntoView({block:"center"})}
  };
  return {k,h,title,name,body,route,reason,when,open,b,input,charge,available,fee,qty,kind,effect,benefit,bonus};
}
function billPanel(v,k,view,action){
  const s=v.living.villages.society,board=s.bills;
  const line=text=>node("small",text);
  const waiting=board?.active.filter(b=>b&&b.payment==null).length||0;
  const box=div("billPanel",btn(L("← 商会与产业","← Trade"),()=>view(0,k),"billBack"),
    node("h3",L("商船货单","Freight orders")+" · "+L("待答复 ","Open ")+waiting),
    line(L("每条航线每五天查一次需求。选一种方式预订下一班商船，发船前可全额撤单。风暴或目的港封闭会延误。晚到仍交货，不加信任。","Each lane checks demand every five days. Reserve space on the next ship with goods or gold. Cancel for a full refund before sailing. Storms and closed destinations delay arrival. Late deliveries grant no trust.")));
  const tabs=div("socTabs");
  v.ports.forEach((p,j)=>{
    const a=board?.active[j];
    const label=harborName(j)+(a?(a.payment==null?" ◆":a.sailed==null?" ◷":" ➜"):"");
    tabs.append(btn(label,()=>view(18,j),k===j?"on":"billLane"));
  });
  const h=(k+1)%5,p=v.ports[h],ship=s.fleet.find(f=>f.from===k),goods=lifeGoods();
  box.append(tabs,node("b",harborName(k)+" → "+harborName(h)+" · D"+s.era.day),
    line((!v.ports[k].route||!p.route?L("航路受阻","Route blocked"):L("航路开放","Route open"))+" · "+
      (ship?L("当前船只预计还需 ","Current ship ETA in ")+Math.max(0,ship.eta-game.tick)+L(" 步"," ticks"):L("等待商会竞标","Awaiting tender"))),
    line(L("接收港 · ","Destination · ")+goods.map((g,n)=>g+" ×"+p.stock[n]).join(" · ")+L(" · 候诊 "," · Patients ")+p.patients));
  const ids=Array.from({length:5},(_,j)=>5*k+j);
  for(const i of ids.sort((a,b)=>Number(b===board?.active[k]?.item)-Number(a===board?.active[k]?.item))){
    const d=billInfo(v,i),b=d.b;
    const card=div("socPanel billCard"+(b?" activeBill":""),node("strong",d.title+" · "+d.name),
      line(d.body),line(d.reason),line(d.benefit+" · "+d.bonus));
    card.dataset.bill=i;card.tabIndex=-1;
    const costs=d.input+L(" 或 "," or ")+d.charge;
    if(b){
      card.append(node("b",d.when));
      const order={kind:"waybill",item:i,revision:board.revision};
      const act=(label,cls,choice,disabled=false)=>action(label,cls,{...order,choice},d.route+" · "+d.name+" · "+label+"?",disabled);
      if(b.payment==null){
        card.append(div("socTabs",act(L("交料 ","Send ")+d.input+" / "+d.available,"billSupply",0,d.available<d.qty),
          act(L("委制 ","Hire ")+d.charge+" / "+v.ledger.gold,"billFund",1,v.ledger.gold<d.fee)));
        if(d.available<d.qty){
          const a=marketOffers(v,d.kind,d.qty-d.available)[0];
          card.append(btn(L("采购 · ","Market · ")+harborName(a.k)+" ↗",()=>buyFromGuide(a.k,d.kind),"billBuy"));
        }
      }else{
        const paid=b.payment?d.charge:d.input;
        card.append(line(L("已付 ","Paid ")+paid));
        if(b.sailed==null)card.append(act(L("撤单并退回 ","Cancel and refund ")+paid,"billCancel",2));
      }
    }else card.append(line(costs+" · "+L("已交付 ","Delivered ")+(board?.landed[i].reduce((a,b)=>a+b,0)||0)));
    box.append(card);
  }
  box.append(node("h3",L("最近 15 张回执 · 本航线","This lane in the last 15 receipts")));
  const recent=(board?.recent||[]).filter(r=>Math.floor(r.bill.item/5)===k).reverse();
  if(!recent.length)box.append(line(L("暂无回执","No receipts yet")));
  for(const r of recent){
    const d=billInfo(v,r.bill.item);
    const details=[r.treated&&L("诊疗 ","Treated ")+r.treated,r.fittings&&goods[3]+" +"+r.fittings,
      r.gain&&goods[[0,1,2,3,2,1][d.effect]]+" +"+r.gain,L("信任 +","Trust +")+r.trust].filter(Boolean);
    box.append(div("socPanel billReceipt",node("b",d.name+" · D"+r.bill.sailed+" → D"+r.day),
      line((r.bill.payment?d.charge:d.input)+" · "+details.join(" · "))));
  }
  return box;
}

const responseScenes=[
 ["药箱过溪","Medicine at the ford","栈桥的踏板漂走了。先拉绳过溪，还是替等药的人找干地？","The footbridge lost its planks. Stretch a line across the ford or find dry ground for the patients?","探水深|护药箱|拉绳桥","Sound ford|Guard doses|Rig line"],
 ["林场归途","The mill trail","护林人的哨声从烟里传来。幼狼和伐木队要走两条路。","A whistle cuts through smoke. The cubs and the mill hands need separate paths.","寻狼径|送伤员|搭围栏","Find tracks|Carry hurt|Set fences"],
 ["名单背面","Overleaf","失散者的名字写在背面。避难所的屋顶漏了，火盆旁只剩一块干毯。","Missing names cover the back of the list. The roof leaks. Only one dry blanket remains.","找失散者|分干毯|补棚顶","Find crew|Give warmth|Patch roof"],
 ["夜班交接","The late shift","新一班护理员认不出药瓶上的字。诊所还有三户没敲门。","The night shift cannot read the labels. Three families are still waiting for a knock.","沿街巡查|分药品|刻瓶签","Visit homes|Sort doses|Mark bottles"],
 ["双船靠岸","Two hulls","两船挤进同一个泊位。绳子绷紧了，甲板上有人摔倒。","Two ships crowd a berth. The ropes strain and someone slips on deck.","分泊位|扶伤员|解缆绳","Guide ships|Aid fallen|Free lines"],
 ["断音的钟","Silent bell","钟绳断在雾里。码头上有人靠听钟声找路。","The bell rope snapped in fog. Several passengers navigate by ear.","沿岸呼应|接行人|换钟绳","Call bearings|Lead walkers|Reeve rope"],
 ["栅门之外","Outside the gate","狼群已经退进林子。还有人困在木墙外的树上。","The pack slipped into the woods. A voice calls from a tree beyond the wall.","探林道|接人下树|架长梯","Scout path|Lower folk|Set ladder"],
 ["三处灯火","Three lit doors","三盏灯还在等巡诊。昨夜的雨把山路冲成两截。","Three lamps signal for help. A washout split the uphill path overnight.","踏勘山道|巡诊|填沟","Scout slope|Make rounds|Fill ditch"],
 ["最后一道闸","The last sluice","闸后的水还在涨。先带人离开，还是先去撑住开裂的墙？","Water rises behind the sluice. Lead people out or brace the cracked wall first?","找出口|撤离|撑闸墙","Find way|Evacuate|Brace wall"]
];
let responseIndex=0,responseBusy=false;
function lifeboatLink(v){
  const list=game.villageInfo?.lifeboat?.sites;
  return btn(L("三人救援","Crew rescue")+(list?" · "+list.reduce((n,r)=>n+r.best,0)+"/"+list.length*3+" ★":"")+" ↗",()=>{
    const n=list?.findIndex(r=>r.moves.length&&!r.finished);
    responseIndex=n>=0?n:Math.max(0,(list?.length??responseScenes.length)-1);
    showDeck(16);
  },"rescueDesk");
}
function lifeboatPage(v){
  $("caption").textContent=L("三人救援","Crew rescue");
  const book=game.villageInfo?.lifeboat,list=book?.sites;
  const back=btn(L("返回航程","Back to story"),()=>showDeck(0),"crewBack");
  if(game.speed||game.grotto?.active||v.living?.villages?.mode!==2||!list?.length){
    const action=game.grotto?.active?btn(L("返回潮窟","Resume cave"),()=>showDeck(7)):
      v.living?.villages?.mode!==2?btn(L("切换至管理模式","Switch to Manage"),()=>openCouncil(v,7)):
      game.speed?btn(L("暂停并调度","Pause to assign"),()=>command({action:"Speed",value:0})):back;
    page.replaceChildren(div("crewDesk",node("p",L("完成第二幕，暂停后在管理模式下分派旅人。","After scene two, pause in Manage mode to assign your crew.")),action,back));
    return;
  }
  const i=responseIndex=Math.min(responseIndex,list.length-1),mission=list[i],s=mission.state;
  const names=[0,1,2].map(travelerName);
  const line=responseScenes[i],jobs=line[4+Number(en)].split("|");
  const revision=book.revision,generation=game.generation,tick=game.tick,site=i;
  const jump=n=>{responseIndex=n;draw();journal.scrollTop=0};
  const send=async action=>{
    if(responseBusy||tab!==16||!journal.open||game.saveHold||i!==responseIndex)return;
    if(action===20&&!mission.finished&&!confirm(L("清空本次调度记录？保留最高星。","Clear these orders? Keep your best score.")))return;
    responseBusy=true;
    try{
      const ok=await command({action:"Enterprise",instance:v.id,generation,order:{kind:"lifeboat",tick,site,revision,action}});
      if(!ok)await poll();
      if(journal.open&&tab===16&&game.voyage?.id===v.id&&responseIndex===i){draw();journal.scrollTop=0;}
    }finally{responseBusy=false}
  };
  const pick=(text,a,enabled,cls)=>{
    const x=btn(text,()=>send(a),cls+" crew"+a);
    x.disabled=!enabled;
    return x;
  };
  const prev=btn("‹",()=>jump(i-1),"crewPrev"),next=btn("›",()=>jump(i+1),"crewNext");
  prev.disabled=i===0;next.disabled=i+1===list.length;
  const grade=s.remaining.filter(x=>!x).length;
  const status=mission.finished?L("收队","Done")+" · "+grade+"/3 ★":L("第 ","Turn ")+(s.round+1)+"/8";
  const header=div("crewTitle",prev,node("b",(i+1)+"/"+list.length+" · "+line[+en]+" · "+status),next);
  header.setAttribute("aria-live","polite");
  const crew=div("crewTeam",...names.map((name,j)=>div("crewSlot",node("b",(j+1)+" · "+name+" "+s.energy[j]+"/3"),node("small",jobs[j]+" · "+tr(["谨慎","勇敢","好奇","仁慈","精明"][mission.team[j]])))));
  const risks=div("crewRisks",...mission.surge.map((j,n)=>node("span",n<s.round||mission.finished?"·":String.fromCharCode(65+j))));
  const lines=div("crewTasks");
  const modes=[L("守预警线","cover alert"),L("领队剩 2 体力","lead at 2 energy"),L("搜寻线 A","search A"),L("救助线 B","care B"),L("工程线 C","repair C")];
  const label=(a,short)=>{
    if(a===18)return L("全员休息","Team rest");
    const lead=Math.floor(a%6/2),mate=(lead+1+a%2)%3;
    return (short?[lead+1,mate+1]:[names[lead],names[mate]]).join(" + ");
  };
  jobs.forEach((job,j)=>{
    const hazard=!mission.finished&&mission.surge[s.round]===j&&s.remaining[j]>0;
    const row=div("crewLane"+(hazard?" urgent":""),node("strong","ABC"[j]+" · "+job+" "+(s.remaining[j]||"✓")+(hazard?" !":"")));
    if(!mission.finished&&s.remaining[j])for(let n=0;n<6;n++){
      const a=6*j+n,opt=mission.options[a];
      if(!opt)continue;
      const power=s.remaining[j]-opt.remaining[j];
      const button=pick(label(a,true).replaceAll(" ","")+"  −"+power,a,true,"crewOrder");
      const desc=job+" · "+label(a,false)+" −"+power+" · "+L("下一轮余量 ","Next loads ")+opt.remaining.join("/");
      button.title=desc;button.setAttribute("aria-label",desc);
      row.append(button);
    }
    lines.append(row);
  });
  const controls=div("crewButtons",pick(label(18),18,!!mission.options[18],"crewRest"),
    pick(L("撤回","Undo"),19,s.round&&!mission.finished,"crewUndo"),
    pick(mission.finished?L("重玩","Replay"):L("重置","Reset"),20,s.round>0,"crewReset"));
  const title=story(mission.event),choice=v.history[mission.event-1].choice;
  const text=div("crewNotes",
    node("b",line[2+Number(en)]),
    node("small",code(mission.event)+" · "+title[0]+" · "+title[choice+2]),
    node("small",L("这次决定影响八轮预警顺序和开局压力线 ","This choice sets the alert order and starting pressure on ")+"ABC"[mission.weak]+" · "+harborName(mission.port)+" · "+L("最高 ","Best ")+mission.best+"/3 ★"),
    node("small",L("数字为剩余工作。先选任务栏内的一组人。领队消耗 2 体力，支援消耗 1，轮休者回满。未处理的预警线 +1，归零后永久安全。全员休息也用一轮。","Numbers show work left. Choose a pair in a lane. Lead spends 2 energy, support 1, the third rests to full. An unattended alert adds 1 work. Cleared lanes stay safe. Team rest takes a turn.")),
    node("small",L("基础进度 2，含专长者 +1，支援符合性格再 +1。首次派人锁定本场性格。","Base 2, plus 1 with the lane specialist and 1 if support meets their condition. First dispatch locks traits.")),
    ...mission.team.map((t,n)=>node("small",(n+1)+" · "+names[n]+" · "+modes[t])),
    node("small",L("收队时每清空一条任务线得一星。每颗新星使本港信任 +1，下列伙伴关系各 +1，达到上限后停止。","Each cleared lane earns a star at the end. Each new star adds 1 port trust and 1 to each bond below, up to caps.")),
    node("small",names.map((name,n)=>name+" → "+names[(n+1+i%2)%3]).join(" · ")),
    node("small",L("调度记录","Order log")+" · "+mission.moves.map(a=>a===18?label(a):"ABC"[Math.floor(a/6)]+" "+label(a,false)).join(" / ")));
  const brief=node("small",L("领队 + 支援　− 进度　｜　! 未处理 +1","Lead + support  − work  ·  ! left alone adds 1"));
  page.replaceChildren(div("crewDesk",header,crew,brief,lines,div("crewForecast",node("small",L("预警","Alerts")),risks),controls,text,back));

}

let mentor={id:null},mentorEpoch=0;
const mentorKinds=["food","fish","herb"];
const mentorJobs=()=>[L("采果","Pick berries"),L("钓鱼","Fish"),L("采药","Gather herbs")];
function mentorPlace(site){
  return tr(site.name)+" · "+harborName(site.island-1)+" ("+X(site.pos)+", "+Y(site.pos)+")";
}
function marketImpact(m){
  const goods=en?["Food","Wood","Herbs","Ore","Relics"]:["口粮","木材","药草","铜矿","遗物"];
  const changes=m.stock_before.flatMap((n,k)=>m.stock_after[k]!==n?[goods[k]+" "+n+" → "+m.stock_after[k]]:[]);
  if(m.treated)changes.push(L("救治 ","Treated ")+m.treated);
  if(m.trust)changes.push(L("信任 +","Trust +")+m.trust);
  return changes.length?L("交货时　","At handoff · ")+changes.join(" · "):L("交货时港口库存未变","No change to port stock at handoff");
}
function mentorMarket(t,v,box,follow){
  const r=t.receipt,a=game.agents[t.index],s=t.settled;
  const good=t.job===2?2:0;
  const goods=en?["Food","Wood","Herbs","Ore","Relics"]:["口粮","木材","药草","铜矿","遗物"];
  const stock=xs=>xs.flatMap((n,i)=>n?[goods[i]+" ×"+n]:[]).join(" · ")||L("无","None");
  if(s){
    const m=s.market;
    const service=m.sale+m.grant-m.personal-m.public;
    box.append(div("mentorResult",
      node("b",L("到港结算 ","Port receipt ")+"#"+s.tick+" · "+tr(game.sites[s.site].name)),
      node("span",L("售出 ","Sold ")+stock(m.sold)+L("　收入 "," · Sale ")+m.sale),
      node("span",marketImpact(m)),
      ...(m.gifts?[node("span",L("赠药 ","Herbs donated ")+m.gifts+L("　补助 "," · Grant ")+m.grant)]:[]),
      ...(m.ration||m.unsold.some(Boolean)?[node("span",L("余货 ","Unsold ")+stock(m.unsold)+L("　补领口粮 "," · Rations taken ")+m.ration)]:[]),
      node("b",L("金币分配　旅人 ","Gold · Traveler ")+m.personal+L("　公账 "," · Party ")+m.public+L("　港务 "," · Services ")+service),
      node("small",L("含抵港时全部货物。两份随身口粮不参与出售。","All cargo on arrival. Two personal rations are kept out of the sale."))),
      btn(L("定位到港地点","Locate port"),()=>follow(t.index,s),"mentorPort"));
    return;
  }
  if(t.interrupted){
    box.append(node("small",L("心愿已变更，已停止追踪到港结算。","The wish changed. Port tracking has stopped.")));
    return;
  }
  if(v.auto)return;
  const next=()=>{
    if(v.waiting||surveyWaiting())return btn(L("先处理来信","Resolve the letter"),()=>showDeck(0),"mentorStory");
    if(!game.speed)return btn(L("继续航行","Resume travel"),async()=>{
      if(await command({action:"Speed",value:1})&&mentor.task===t&&!t.settled)follow(t.index);
    },"mentorRun");
    return btn(L("跟随旅人","Follow traveler"),()=>follow(t.index),"mentorFollow");
  };
  if(t.home!=null){
    box.append(node("b",L("建议返港　","Suggested port  ")+harborName(t.home)),
      node("small",L("已重新规划路线。下次抵港时看实际结算，紧急任务可能改变目的地。","Rerouted. Check the next port receipt. Urgent tasks may change the destination.")),next());
    return;
  }
  if(game.speed){
    box.append(btn(L("暂停，比较五港","Pause to compare ports"),()=>command({action:"Speed",value:0}),"mentorPause"));
    return;
  }
  const amount=good===2?a.bag.herb:Math.max(0,a.bag.food-2);
  const fresh=game.activities[t.index].find(x=>x.site!=null)?.tick===r.tick;
  if(!fresh||!amount||a.hp<43||game.onDuty?.[t.index]||a.feelings?.remaining||a.revision!==t.revision){
    box.append(node("small",L("旅人已转做别的事、需要休息或没有余货。仍可等下一次到港的结算。","The traveler is busy, resting or out of spare cargo. You can still watch for the next port receipt.")),next());
    return;
  }
  const row=div("mentorPrices"),confirm=div("mentorPlan");
  box.append(node("b",L("4　建议返港 · 随身余货  ","4  Suggest a port · Spare cargo  ")+goods[good]+" ×"+amount),
    node("small",L("距离按地图横纵格数相加。选港看当前收购上限。沿途消耗、赠药和市价变化会影响收入。","Distances count horizontal and vertical tiles. Pick a port for its buying limit. Meals, donations and price changes affect payment.")),row,confirm);
  confirm.append(node("small",L("也可以不指定港口，让旅人自行决定。","Or let the traveler decide.")),next());
  const identity={instance:v.id,generation:game.generation,index:t.index,revision:t.revision,tick:game.tick,good,harvest:r.tick};
  for(const [port,p] of v.ports.entries()){
    const loc=game.sites.find(s=>s.island===port+1&&s.kind==="village");
    const distance=Math.abs(X(loc.pos)-X(a.pos))+Math.abs(Y(loc.pos)-Y(a.pos));
    const price=Math.max(1,Math.floor(p.quote[good]*4/5));
    const can=Math.min(amount,Math.max(0,80-p.stock[good]),Math.floor(p.cash/price));
    const choose=btn("",()=>{
      for(const other of row.children)other.classList.toggle("on",other===choose);
      const order=btn(L("建议前往 ","Suggest ")+harborName(port),async()=>{
        if(mentor.task!==t||order.disabled)return;
        order.disabled=true;
        row.inert=true;
        if(await command({action:"ReturnToPort",...identity,port})&&mentor.task===t)t.home=port;
        if(journal.open&&tab===17)draw();
      },"mentorSend primary");
      confirm.replaceChildren(node("b",harborName(port)+" · "+L("当前最多收购 ","Can buy up to ")+can+" × "+price+" = "+(can*price)),
        node("small",L("替换当前路线，心愿不变。所有随身余货按到港时行情结算，沿途仍会消耗体力。","Changes the route only. All spare cargo settles at arrival prices. Travel costs stamina.")),order);
      const panel=confirm.closest("dialog");
      if(panel){
        const overflow=order.getBoundingClientRect().bottom-panel.getBoundingClientRect().bottom+18;
        if(overflow>0)panel.scrollTop+=overflow;
      }
    },"mentorBid");
    choose.append(node("span",harborName(port)+" · "+distance+L(" 格"," tiles")),
      node("span",price+L(" 金/份"," gold each")+L(" · 在库 "," · Stock ")+p.stock[good]));
    row.append(choose);
  }
}
function mentorSummary(){
  const t=mentor.task;
  if(!t)return L("试着给旅人一个目标","Give a traveler a goal");
  const who=travelerName(t.index)+" · ";
  if(t.settled)return who+L("已到港 · 查看结算","In port · View receipt");
  if(t.home!=null&&!t.interrupted)return who+L("返港途中","Returning to port");
  if(t.interrupted)return who+L("心愿已变更","Wish changed");
  if(t.receipt)return who+L("已有收获","Harvest recorded")+" · "+receiptText(t.receipt);
  return who+mentorJobs()[t.job]+" · "+L("等待收获","In progress");
}
function mentorCard(v){
  const card=div("mentorCard");
  const open=btn(mentorSummary()+" ↗",()=>{mentor.returnTo=tab;showDeck(17)},"mentorOpen");
  card.append(open);
  if(tab!==11&&!mentor.task){
    card.append(btn(L("跳过","Skip"),()=>{mentor.dismissed=true;draw();updateMentor(v)},"mentorSkip"));
  }
  return card;
}
function updateMentor(v){
  const strip=$("mentorStrip");
  if(!strip)return;
  const key=v?.id+"."+game.playSession;
  if(key!==mentor.id){
    mentor={id:key,dismissed:false,task:null,actor:0};
    mentorEpoch++;
    strip.replaceChildren();
  }
  const t=mentor.task;
  const had=t?.settled||t?.receipt;
  if(t&&!t.interrupted&&!t.receipt){
    const a=game.agents[t.index];
    if(a.revision!==t.revision)t.interrupted=true;
    else{
      const rows=game.activities?.[t.index]??[];
      const item=[...rows].reverse().find(r=>r.tick>t.tick&&r.kind===mentorKinds[t.job]&&r.change[t.job===2?4:1]>0);
      if(item)t.receipt=item;
    }
  }
  if(t?.receipt&&!t.settled&&!t.interrupted){
    if(game.agents[t.index].revision!==t.revision)t.interrupted=true;
    else t.settled=[...(game.activities?.[t.index]??[])].reverse().find(r=>r.tick>t.receipt.tick&&r.market);
  }
  strip.hidden=!v?.living||v.auto||game.grotto?.active||(!t&&(v.event>6||mentor.dismissed));
  const result=t?.settled||t?.receipt;
  if(!strip.hidden&&result&&had!==result&&result.tick===game.tick&&!game.speed&&!v.waiting&&!surveyWaiting()
      &&!game.saveHold&&!document.querySelector("dialog[open]")){
    mentor.returnTo="";showDeck(17);
  }
  if(strip.hidden)return;
  const text=mentorSummary()+" ↗";
  if(strip.firstChild?.textContent===text)return;
  strip.replaceChildren(btn(text,()=>{mentor.returnTo="";showDeck(17)},"mentorOpen"));
}
function mentorStamp(){
  return JSON.stringify([mentor.id,game.generation,game.speed,game.voyage?.auto,game.voyage?.event,game.voyage?.waiting,
    mentor.task?.receipt?.tick,mentor.task?.settled?.tick,mentor.task?.interrupted,game.agents.map(a=>a.revision),game.onDuty,game.cloud?.active]);
}
function mentorPage(v){
  page.mentorStamp=mentorStamp();
  if(!v.living)return showDeck(11);
  $("caption").textContent=L("第一次带队","First assignment");
  const current=mentor,run=++mentorEpoch;
  const back=btn(L("返回","Back"),()=>current.returnTo===""?closeDeck():showDeck(current.returnTo===11?11:0),"mentorBack");
  const title=node("strong",mentorSummary());
  const group=div("mentorPage",title);
  page.replaceChildren(group);
  const t=current.task;
  const follow=(i,r)=>{
    selected=i;closeDeck();closePort();setFollow(true);
    if(r){
      setFollow(false);cx=X(r.pos);cy=Y(r.pos);scale=Math.max(26,scale);
      recalled={...r,owner:i};
    }
    show();
  };
  if(t){
    const a=game.agents[t.index],r=t.receipt;
    const goal=mentorJobs()[t.job];
    group.append(node("small",L("派出时刻 ","Assigned ")+"#"+t.tick+" · "+goal+" · "+L("预估首站 ","Expected ")+mentorPlace(game.sites[t.site])));
    if(r){
      if(t.settled)mentorMarket(t,v,group,follow);
      const where=game.sites[r.site];
      group.append(div("mentorResult",node("b",L("实际收获 ","Harvest ")+"#"+r.tick+" · "+mentorPlace(where)),
        node("span",receiptText(r)),node("small",r.site===t.site?L("在预估首站完成。","Completed at the expected stop."):L("改道后完成。","Completed at a different site."))),
        btn(L("定位收获地点","Locate harvest"),()=>follow(t.index,r),"mentorLocate"));
      if(!t.settled)mentorMarket(t,v,group,follow);
    }else if(t.interrupted){
      group.append(node("p",L("设定已改变，已停止追踪旧心愿。","The wish changed. Tracking has stopped.")));
    }else{
      const dest=game.sites[a.dest];
      group.append(node("p",L("3　跟随旅人，等实际采集后再查看。休息、缺货和受命都可能使旅人改道。","3  Follow the traveler and check back after the harvest. Rest, shortages or assignments can change the route.")),
        node("small",dest?L("正在前往 ","Heading to ")+mentorPlace(dest):L("暂未确定下一站。","Next stop pending.")));
      if(v.waiting||surveyWaiting())group.append(btn(L("先处理来信，时间才会继续","Resolve the letter to advance time"),()=>showDeck(0),"mentorStory"));
      else if(!game.speed&&!game.grotto?.active)group.append(btn(L("以正常速度继续","Resume at normal speed"),async()=>{
        if(await command({action:"Speed",value:1})&&current===mentor)follow(t.index);
      },"mentorRun"));
      group.append(btn(L("跟随旅人","Follow traveler"),()=>follow(t.index),"mentorFollow"));
    }
    group.append(node("small",L("首次收获或建议返港后抵达会暂停，各限一天。结束追踪、读档或退出会停止回看，心愿保留。","Pauses on the first harvest and on arrival after a suggestion, for up to a day each. Stopping or reloading ends the review. The wish stays.")),
      btn(r?L("完成回看","Finish review"):L("结束追踪","Stop tracking"),async()=>{
        if(game.lesson?.[0]===t.index&&game.lesson[1]===t.revision)await command({action:"EndLesson",index:t.index,revision:t.revision,generation:game.generation});
        current.task=null;current.dismissed=true;updateMentor(v);back.click();
      },"mentorClear"),back);
    return;
  }
  if(v.auto||game.grotto?.active||v.event>6){
    group.append(node("p",L("请在前六幕主动模式下体验，也可从地图的旅人设定修改心愿。","Available in guided play through scene six. You can also edit wishes on the map.")),back);
    return;
  }
  if(game.speed){
    group.append(btn(L("暂停并预览","Pause for a preview"),()=>command({action:"Speed",value:0}),"mentorPause"),back);
    return;
  }
  const index=current.actor,a=game.agents[index];
  const buttons=game.agents.slice(0,3).map((_,i)=>{
    const b=btn(travelerName(i),()=>{current.actor=i;draw()},"mentorWho"+(index===i?" on":""));
    b.setAttribute("aria-pressed",i===index?"true":"false");return b;
  });
  const plan=div("mentorPlan"),jobs=div("mentorChoices");
  const locked=!!game.onDuty?.[index];
  group.append(node("small",L("1　选一位旅人。采集目标会放在原心愿前面，每三次互动换一步。性格与禁令保持不变。","1  Choose a traveler. Add a harvest before their wish. Steps rotate every three actions. Traits and restrictions stay.")),
    div("mentorChoices",...buttons),jobs,plan,back);
  const identity={generation:game.generation,revision:a.revision,index};
  let token=0;
  const valid=()=>current===mentor&&run===mentorEpoch&&journal.open&&tab===17&&identity.generation===game.generation&&!game.speed&&!game.saveHold&&game.agents[index].revision===a.revision;
  plan.setAttribute("aria-live","polite");
  plan.append(node("small",locked?L("此人正在执行任务，换一位试试。","On duty. Choose another traveler."):L("选择采集目标查看预计首站。禁令、重复目标和超长心愿会禁用按钮。","Choose a harvest to preview it. Restrictions, repeated goals and lengthy wishes disable options.")));
  for(const [job,name] of mentorJobs().entries()){
    const prompt=name+L("再"," then ")+a.persona.prompt;
    const persona={...a.persona,prompt};
    const button=btn(name,async()=>{
      if(!valid()||button.disabled)return;
      const id=++token;
      for(const option of jobs.children) {
        option.classList.toggle("on",option===button);
        option.setAttribute("aria-pressed",option===button?"true":"false");
      }
      plan.replaceChildren(node("small",L("正在预览…","Previewing…")));
      try{
        const res=await fetch("/command",{method:"POST",headers:{"Content-Type":"application/json"},
          body:JSON.stringify({action:"PreviewWish",...identity,persona})});
        if(!res.ok)throw Error();
        const p=await res.json();
        if(!valid()||id!==token)return;
        const first=p.first,site=game.sites.findIndex(s=>s.id===first.site);
        if(site<0||p.stages[0]?.state!=="active"||p.stages[0].aim!==["采果","钓鱼","采药"][job])throw Error();
        const action=btn(L("确认，收获时暂停","Save and pause at harvest"),async()=>{
          if(!valid()||id!==token||action.disabled)return;
          action.disabled=true;
          group.inert=true;
          const ok=await command({action:"Edit",...identity,persona,lesson:job});
          group.inert=false;
          if(!ok||current!==mentor||game.agents[index].revision!==identity.revision+1){
            if(current===mentor&&journal.open&&tab===17)draw();
            return;
          }
          current.task={index,revision:identity.revision+1,tick:p.tick,job,site,receipt:null};
          selected=index;setFollow(true);show();
          if(journal.open&&tab===17)draw();
        },"mentorSave primary");
        plan.replaceChildren(node("b",L("2　预计首站　","2  First stop  ")+mentorPlace(game.sites[site])+" · "+first.distance+L(" 格"," tiles")),
          node("span",prompt),node("small",first.kind===mentorKinds[job]?L("首站与目标一致，实际路线可能改变。","The first stop fits your goal. The route may change."):L("旅人有更紧急的事，会先去别处。","The traveler has a more urgent stop first.")),action);
        if(game.cloud?.active)plan.insertBefore(node("small",L("已开启云端。保存可能提前触发付费请求。","Cloud enabled. Saving may trigger a paid request earlier.")),action);
      }catch{
        if(valid()&&token===id)plan.replaceChildren(node("small",L("未能安排，试试别的目标或旅人。","Unavailable. Try another goal or traveler.")));
      }
    },"mentorJob");
    const first=a.persona.prompt.split(/再| then /i)[0].trim().toLowerCase();
    const duplicate=[["采果","pick berries"],["钓鱼","fish"],["采药","gather herbs"]][job].includes(first);
    button.setAttribute("aria-pressed","false");
    button.disabled=locked||!game.harvestAllowed?.[index]?.[job]||[...prompt].length>300||duplicate;
    jobs.append(button);
  }
}

// A linocut postcard for each crossing. Whole pixels, even at low frame rates.
function sunArt(n,seal){
  const art=node("canvas",""),w=352,h=84;
  art.className="sunArt";art.width=w;art.height=h;
  art.setAttribute("role","img");
  art.setAttribute("aria-label",L("绿色太阳下，三位旅人在灯塔对岸等船。","Three travelers wait across from the lighthouse under a green sun."));
  const c=art.getContext("2d"),ink="#142639",foam="#ffdf9d",jade="#89ffc0";
  const box=(x,y,a,b,color)=>{c.fillStyle=color;c.fillRect(Math.floor(x),Math.floor(y),a,b)};
  function circle(x,y,r,col){
    for(let i=-r;i<=r;i++){
      const k=Math.round(Math.sqrt(r*r-i*i));box(x-k,y+i,2*k+1,1,col);
    }
  }
  function pine(x,y,r,col){
    box(x,y-r,1,r,col);
    for(let j=2;j<r-1;j++){
      const k=Math.floor(j*.27+j%4*.46);box(x-k,y-r+j,k*2+1,1,col);
    }
  }
  function sail(x,y,k,col){
    box(x,y-k-3,1,k+3,ink);box(x,y-k-3,5,2,"#fc8058");
    for(let j=1;j<k;j++){
      const a=Math.ceil(j*.62);
      box(x-a,y-k-1+j,a,1,col);
      box(x+2,y-k+j,Math.ceil(j*.36),1,"#d78866");
    }
    box(x-k+2,y,2*k-4,2,ink);box(x-k+4,y+2,2*k-8,1,ink);
    box(x-k+1,y+3,k+1,1,foam);
  }
  function home(x,y,t){
    box(x-5,y-8,10,8,"#a25950");box(x-5,y-8,5,8,"#ffb276");
    box(x-4,y-5,2,3,foam);box(x+1,y-5,2,3,jade);
    box(x+2,y-13,2,6,ink);
    for(let j=0;j<=6;j++)box(x-j,y-14+j,2*j+1,1,j<2?"#f58061":ink);
    box(x-5,y-8,4,1,"#db714f");
    for(let j=0;j<4;j++)box(x+2+j,y-15-j*2-(t%3),2,1,"#ffe1ae99");
  }
  const palette=[
    ["#463871","#ed7371","#ffd48c","#327786"],
    ["#192646","#435880","#93b8bb","#234563"],
    ["#203c70","#9986ac","#ffbe86","#25607c"],
    ["#101936","#26365d","#946ba1","#18314d"],
    ["#14455c","#37a39a","#ffe799","#216877"],
  ][seal==null?n:[0,2,4][seal]];
  const sky=c.createLinearGradient(0,0,0,53);
  sky.addColorStop(0,palette[0]);sky.addColorStop(.64,palette[1]);sky.addColorStop(1,palette[2]);
  const water=c.createLinearGradient(0,52,0,h);
  water.addColorStop(0,palette[3]);water.addColorStop(1,ink);
  const sx=[134,171,208,195,159][n],sy=[30,23,27,18,24][n];
  let last=-1000;
  function paint(t){
    box(0,0,w,54,sky);box(0,54,w,30,water);
    for(let i=0;i<46;i++){
      const x=(i*131+7)%352,y=i*13%32;
      if((i+t)%13===0){box(x-1,y,3,1,foam);box(x,y-1,1,3,foam)}
      else box(x,y,1,1,"#fff9d088");
    }
    for(let i=0;i<12;i++){
      const a=Math.PI*i/6;
      for(let k=16;k<21;k++)box(sx+Math.cos(a)*k,sy+Math.sin(a)*k,2,2,jade);
    }
    circle(sx,sy,13,"#45ca91");circle(sx,sy-1,12,jade);circle(sx-3,sy-4,8,"#c5ffb0");
    for(let i=0;i<12;i++){
      const x=(i*73+Math.floor(t/6))%412-53,y=13+i*19%32;
      box(x,y,27,2,"#ffcd9766");box(x+7,y-2,12,2,"#ffdeb380");box(x+4,y+3,36,1,"#ffda9c88");
    }
    for(let layer=0;layer<2;layer++)for(let x=0;x<w;x++){
      const r=Math.max(0,Math.floor(6+Math.sin(x*.08+layer)*3+Math.cos(x*.142)*2+Math.abs(x-165)*.056-layer*6));
      box(x,54-r,1,r,layer?"#314362":"#655478a8");
    }
    box(0,54,w,1,palette[2]);
    for(let i=0;i<175;i++){
      const x=(i*107+Math.floor(t%12/3)*((i%3)-1))%352,y=i*17%29+55;
      box(x,y,2+i%9,1,Math.abs(x-sx)<8+(y-55)*.75?jade:i%6?"#65d4d456":"#ffc78099");
    }
    // Eastern cliff and lantern room
    for(let i=0;i<11;i++)box(245+i*3,54+i,110,1,i%3?"#153049":"#215069");
    for(let i=0;i<12;i++)pine(299+i*5,56,14+i*7%18,i%3?ink:"#20505a");
    for(let i=0;i<21;i++){
      const a=4+Math.floor(i*.13);
      box(278-a,33+i,2*a,1,i>=7&&i<12?"#dc594c":"#fff1bf");box(279,33+i,a,1,i>=7&&i<12?"#993d4a":"#d58d75");
    }
    box(270,31,17,3,ink);box(273,23,11,8,ink);box(275,25,7,6,foam);
    for(let i=0;i<7;i++)box(278-i,18+i,2*i+1,1,i===6?ink:"#e56758");
    box(278,15,1,4,ink);box(279,15,6,2,jade);box(275,43,2,4,ink);
    for(let i=0;i<75;i++)box(274-i,27-Math.floor(i/9),1,2+Math.floor(i/5),"#ffe89235");
    circle(276,27,t%16<4?3:2,"#ffffcb");
    home(295,55,t);home(260,55,t);if(seal===0)home(315,55,t);
    for(let i=0;i<16;i++)pine(i*6,56,13+Math.floor(22*Math.abs(Math.cos(i/6))),i%3?"#172d43":"#214955");
    for(let j=0;j<23;j++)box(0,54+j,105-Math.floor(j*.95),1,j%5?ink:"#245064");
    home(82,56,t);home(65,54,t);home(97,58,t);
    sail(188+Math.round(Math.sin(t*.05)*5),63+Math.round(Math.sin(t*.3)),17,seal===1?jade:foam);
    if(n>1||seal!=null)sail(224,57+t%8%2,10,jade);
    if(seal===1)sail(144,60,12,foam);
    if(seal===2)for(let i=0;i<21;i++)box(108+i*7,56+Math.round(Math.sin(i*.33+t*.16)),2,2,foam);
    for(let i=0;i<4;i++){
      const x=98+i*12+(t/2)%90,y=11+(i*13)%18;
      box(x,y,3,1,ink);box(x-2,y-1,2,1,ink);box(x+3,y-1,2,1,ink);
    }
    for(let x=6;x<130;x+=16){box(x,73,5,11,ink);box(x,73,1,10,"#a46253")}
    box(0,72,133,5,ink);box(0,72,133,2,"#bc7354");
    for(let x=0;x<132;x+=11)box(x,72,9,1,foam);
    for(const x of [12,48,122]){
      box(x,59,4,16,ink);box(x-1,55,6,7,ink);box(x,56,4,5,foam);box(x-1,55,6,1,"#e3784e");
    }
    [0,1,2].forEach(i=>traveler(c,69+i*18,72,i,1,"idle",Math.floor(t/4)%4,2));
    for(let i=0;i<6;i++)pine(i*7,85,29+i*11%27,ink);
    if(n===1&&seal==null)for(let i=0;i<90;i++)box((i*79+352-t*2%352)%352,(i*23+t*4)%84,1,3,"#91deea77");
  }
  function run(now){
    if(!art.isConnected||!journal.open||reduced)return;
    if(!document.hidden&&now-last>124){last=now;paint(Math.floor(now/125))}
    requestAnimationFrame(run);
  }
  paint(0);
  if(!reduced)requestAnimationFrame(run);
  return art;
}

let sunIndex=0,sunBusy=false;
function sunLink(v){
  const book=game.villageInfo?.sunletters,rev=v.living?.sunletters?.entries.length||0;
  return btn("☀ "+L("绿色太阳","The Green Sun")+" · "+rev+"/5 "+(book?.next?L("新来信","New letter"):L("信册","Album"))+" ↗",()=>{
    sunIndex=Math.min(rev,4);showDeck(19);
  },"sunLink");
}
function sunLetter(n,last){
  return [
    [L("药袋上的画","The picture on the satchel"),
     L("「你们好。我把太阳涂成了绿色。这样药袋落在草丛里，就有一个小小的白天。你们能让谁看见它？」","“Hello. I painted the sun green. If my medicine falls in the grass it will still be daytime there. Who will you show it to?”"),
     [L("印在诊所的门上","Paint the clinic door"),L("绣上送药船的帆","Stitch it on a sail")],
     [L("夜里有人来敲门。孩子说，太阳第一次替人开了门。","Someone knocks at midnight. The child says the sun has opened a door for the first time."),L("一张小帆被摊在桌上。针脚歪歪扭扭，远远看去却比灯还亮。","A sail lies across the table. The stitches wobble, but from the pier they shine brighter than a lamp.")]],
    [L("暴风眼","Eye of the storm"),
     (last?L("那张帆裂了。","The sail has split. "):L("诊所的门被吹倒了。","The clinic door blew down. "))+L("「爸爸的船还没回来。手里这罐绿漆只够再画一次。画在哪儿，他才找得到家？」","“Papa’s boat is still out there. I have enough green paint for one more sun. Where will he see it?”"),
     [L("点亮岸边的旧钟楼","Light the old bell tower"),L("给搜救艇漆上绿顶","Mark the search boat")],
     [L("钟楼下传来三声回应。是父亲的桨敲在木桩上。","Three knocks from beneath the tower. A father taps his oar on the piles."),L("小艇回港时多拖了一条船。孩子认出了船头缺的那颗牙。","The search boat tows a skiff home. The child knows that gap-toothed bow.")]],
    [L("多出来的名字","One name too many"),
     (last?L("拖缆上夹着一张纸。","A scrap is caught in the towline. "):L("钟楼门后贴了一张纸。","A note hangs inside the tower. "))+L("「爸爸带回来的名单上多了一个人。她不记得自己住哪儿，只会哼一首歌。你们会怎么找？」","“Papa brought one more name than we expected. She remembers a song, but no address. Where should we ask?”"),
     [L("挨家挨户唱给人听","Sing it door to door"),L("让商船捎去曲谱","Send the tune by ship")],
     [L("第三户传出下半句。姐妹俩隔着一扇窗，把整首歌唱完了。","The third house answers with the next line. Two sisters finish the song through a window."),L("返航的商船上站着她的姐姐。她一路唱到岸上。","Her sister is aboard the returning trader, singing all the way to the quay.")]],
    [L("没有灯的海峡","The dark strait"),
     (last?L("姐姐把曲谱折成纸船。","Her sister folds the score into a boat. "):L("隔窗的歌传遍了渔市。","The song fills the fish market. "))+L("「原来每一句都告诉船家哪里有暗礁。可最后一段没人记得。谁来补上？」","“Each verse marks a reef. Nobody remembers the last one. Who can finish it?”"),
     [L("向老舵手收集潮音","Record the pilots’ tides"),L("随勘测船去听回声","Sound the channel")],
     [L("舵手用拐杖敲出三短一长。纸船底下，是他年轻时的名字。","Three taps and a long scrape of a cane. The old pilot signs the paper boat with his childhood name."),L("礁壁答了三短一长。孩子说，海也想给自己写一行。","Three short echoes and one long. The child says the sea wanted to write a line of its own.")]],
    [L("第六个白天","The sixth sunrise"),
     (last?L("礁石的回声有了歌词。","The echoes have words now. "):L("老舵手的节拍有了歌词。","The pilot’s rhythm has words now. "))+L("「我把五座岛画齐了。太阳底下还有一小块空白，正好放得下你们三个。最后一幅，要挂在哪里？」","“I’ve drawn all five islands. There’s just enough room under the sun for all three of you. Where shall we hang the last picture?”"),
     [L("留在港口等人回家","Keep it at the quay"),L("送上明早出发的船","Send it with the morning ship")],
     [L("候船的人在画旁添上归期。","People pencil their return dates beside the picture."),L("船长给它留了一个靠窗的座位。","The captain saves it a window seat.")]]
  ][n];
}
function sunVoice(q){
  const phrases=[
    [L("近处出了事，来得及救。","Here we can help in time."),L("先探路，后船才安全。","Scout first. Others follow safely.")],
    [L("最难的是留下。我守着。","Staying is hard. I’ll stand watch."),L("我去船头。给我一根绳。","Give me a line. I’ll take the bow.")],
    [L("我还想听听街坊的说法。","Let’s hear the neighbors out."),L("海图边上还空着呢。","There’s still room on the chart.")],
    [L("别让等船的人独自过夜。","Nobody should wait alone."),L("海上也有人盼着我们。","Someone at sea needs us too.")],
    [L("岸上的人手就够了。","We have the hands ashore."),L("趁顺风，一趟能跑两港。","Fair wind. Two ports in one trip.")]
  ];
  const reason=Math.abs(q.memory)===3?L("上次我没说服你。","You overruled me last time. "):
    q.memory?L("这回也听听另一边。","Let’s hear the other side. "):"";
  return reason+phrases[q.nature][q.vote];
}
function sunPage(v){
  $("caption").textContent=L("绿色太阳 · 来信","The Green Sun · Letters");
  const book=game.villageInfo?.sunletters,box=div("sunAlbum");
  const back=btn("← "+L("航程","Story"),()=>showDeck(0),"sunBack");
  page.replaceChildren(box);
  if(!book){
    box.append(back,btn(L("暂停世界，拆开来信","Pause to open the mail"),()=>command({action:"Speed",value:0}),"sunPause"));
    return;
  }
  const rev=book.revision,rows=v.living.sunletters?.entries||[],n=Math.min(sunIndex,rev,4),past=rows[n],next=!past&&book.next;
  const select=i=>{sunIndex=i;showDeck(19)};
  const [title,letter,labels,replies]=sunLetter(n,rows[n-1]?.result);
  const nav=div("sunNav",back);
  book.after.forEach((gate,i)=>{
    const b=btn((rows[i]?"✓ ":"")+(i+1),()=>select(i),i===n?"on":"");
    b.disabled=i>rev;b.title=L("完成后解锁 · ","Unlocks after ")+code(gate);
    b.setAttribute("aria-label",L("来信 ","Letter ")+(i+1)+" · "+b.title);
    b.setAttribute("aria-pressed",String(i===n));nav.append(b);
  });
  nav.append(node("small",rev+" / 5 "+L("已寄","sent")));
  box.append(nav,sunArt(n,n===4?book.stamp:null));
  if(!past&&!next){
    box.append(node("h3",L("信使还在路上","The courier is at sea")),node("p",L("完成主线并等候船队回报 · ","Finish the episode and wait for the ships · ")+code(book.after[n])),btn(L("继续航程","Continue story"),()=>showDeck(0)));
  }else{
    box.append(div("sunText",node("h3",title),node("p",letter)));
    const tags=[L("谨慎","Cautious"),L("勇敢","Bold"),L("好奇","Curious"),L("仁慈","Kind"),L("精明","Shrewd")];
    const panel=div("sunVoices");
    const votes=past?past.votes:next.voices.map(q=>q.vote);
    votes.forEach((vote,i)=>{
      const face=node("canvas","");face.width=36;face.height=40;
      traveler(face.getContext("2d"),18,37,i,2,"idle",0);
      const q=next?.voices?.[i],nature=past?past.nature[i]:q.nature;
      const who=div("sunWho",face,div("",node("b",travelerName(i)),node("small",tags[nature])));
      const card=div("sunVote side"+vote,who,node("strong",(vote?"B":"A")+" · "+labels[vote]));
      if(!past)card.append(node("small",sunVoice(q)));
      panel.append(card);
    });
    if(past){
      box.append(div("sunReceipt",node("b","✓ "+(past.choice===2?L("多数决定","Crew vote"):L("你的回信","Your reply"))+" · "+labels[past.result]),node("p",replies[past.result])),panel);
      if(n<4)box.append(btn((n+1<rev||book.next?L("拆开下一封","Next letter"):L("下一封 · ","Next · ")+code(book.after[n+1]))+" →",()=>select(n+1),"sunNext"));
    }else{
      const storySign=next.voices[0].story;
      const tie=storySign===0?L("两船同进退","Both ships fared alike"):(
        storySign<0?[L("亲口许诺","Personal promise"),L("药船误期","Late medicine"),L("共同护送","Joint escort"),L("安排归途","Safe passage"),L("守灯人","Lamplighter")]:
        [L("托人相助","Asked for help"),L("灯船误期","Late beacon"),L("各自交易","Separate deals"),L("教授航海","Taught navigation"),L("再出发","Setting out again")]
      )[n];
      box.append(node("small",code(book.after[n])+"  ·  "+(n===4&&storySign===0?L("盟约港","Treaty port"):tie)+(storySign?L(" 影响投票 → "," sways votes → ")+(storySign<0?"A":"B"):"")),panel);
      const generation=game.generation,tick=game.tick,mode=v.living.villages.mode;
      async function send(choice){
        if(sunBusy)return;
        sunBusy=true;
        try{
          const ok=await command({action:"Enterprise",instance:v.id,generation,order:{kind:"sunletter",tick,revision:rev,choice}});
          if(!ok)await poll();
          if(journal.open&&tab===19&&game.voyage?.id===v.id){draw();journal.scrollTop=0}
        }finally{sunBusy=false}
      }
      if(game.grotto?.active)box.append(btn(L("先返回潮窟","Resume cave first"),()=>showDeck(7)));
      else if(mode!==2)box.append(btn(L("切换至管理模式 ↗","Switch to Manage ↗"),()=>openCouncil(v,7),"sunMode"));
      else{
        const actions=div("sunActions"),signed=d=>(d>0?"+":"")+d;
        next.options.forEach(({port,gain,bonds},j)=>{
          const b=btn((j?"B":"A")+" · "+labels[j],()=>send(j),"sunSend side"+j);
          b.append(node("small",harborName(port)+" "+signed(gain)+" · "+L("关系","Bonds")+" "+bonds.map(([,d])=>signed(d)).join(" / ")));
          actions.append(b);
        });
        const tally=votes.filter(x=>x===next.majority).length;
        const explain=node("details","");
        explain.append(node("summary",L("谁会信任谁？","Whose trust changes?")),node("small",next.options[0].bonds.map(([other],i)=>travelerName(i)+" → "+travelerName(other)).join(" · ")));
        if(n===4){
          const far=rows.filter(r=>r.result===1).length;
          [...actions.children].forEach((b,i)=>b.append(node("small",L("另获印记 · ","Seal bonus · ")+(far+i<=1?harborName(1)+" +5":far+i>=4?harborName(0)+" +5":L("全港 +1","All ports +1")))));
        }
        box.append(actions,btn(L("听多数意见","Follow the vote")+"  "+tally+" ∶ "+(3-tally)+"  →  "+(next.majority?"B":"A"),()=>send(2),"sunSend sunVoteBtn"),explain);
      }
    }
  }
  const seals=[L("长明灯","Everlight"),L("追潮者","Tidechaser"),L("摆渡人","Ferryman")];
  const ports=[1,0,3];
  if(n===4&&past)box.append(div("sunFinal",node("b","☀ "+seals[book.stamp]),
    node("p",[L("每当有人晚归，孩子就在画上多点一盏灯。今晚港口亮得像白天。","For every late arrival the child adds a light. Tonight the quay is bright as day."),L("三个月后，海图外的岛寄来一封信。信封上没有地址，只有一轮绿太阳。","Months later a letter comes from beyond the chart. No address. Just a green sun."),L("岸上的孩子和海上的孩子约好，每天日出，隔海各唱半支歌。","At sunrise children ashore sing half a song. Children at sea sing the rest.")][book.stamp])));
  const album=node("details","");album.className="sunSeals";album.open=n===4;
  album.append(node("summary",L("跨季印记 · ","Season seals · ")+seals.filter((_,i)=>book.collection&(1<<i)).length+"/3 · B × "+rows.filter(r=>r.result===1).length),
    node("small",L("五封回信中选 B 的次数决定印记。每种印记在以后每季开局生效一次，港口信赖上限 100。","B replies determine the seal. Each distinct seal applies once per future season. Port trust caps at 100.")));
  seals.forEach((s,i)=>album.append(node("small",((book.collection&(1<<i))?"◆ ":"◇ ")+s+" · B × "+["0–1","4–5","2–3"][i]+" · "+(i===2?L("全港 +1","All ports +1"):harborName(ports[i])+" +5")+L(" · 后续每季 "," · Future seasons ")+harborName(ports[i])+" +2")));
  box.append(album);
}

// The Tidewilds. Each discovered tile is also a real keyboard-accessible button.
let wildLeader=-1,wildTarget=-1,wildBusy=false;
function wildWords(){
  return {
    goods:[L("粮","Food"),L("木","Wood"),L("药","Herbs")],
    skills:[L("采集","Foraging"),L("营造","Building"),L("医护","Healing")],
    hazards:[L("霜潮","Frost"),L("巨浪","Surge"),L("沼热","Fever")],
    works:[L("梯田","Terraces"),L("堤坝","Seawall"),L("药圃","Physic garden")],
    villages:[L("营火","Camp"),L("聚落","Hamlet"),L("市镇","Town"),L("港城","City")],
    places:[L("浅滩","Shoals"),L("松林","Pines"),L("泉谷","Springs"),L("断崖","Cliffs"),L("沉船","Wreck"),L("瘴泽","Marsh")],
    powers:[L("丰收节","Harvest feast"),L("造船会","Shipwrights"),L("行医堂","Frontier clinic")],
    shores:[L("稻穗三角洲","Golden Delta"),L("雾松谷","Pine Hollow"),L("赤岩群峰","Red Crags"),L("沉桅浅海","Mast Shoals"),L("星萤湿地","Firefly Marsh")],
    traits:[L("谨慎","Cautious"),L("勇敢","Bold"),L("好奇","Curious"),L("仁慈","Kind"),L("精明","Shrewd")]
  };
}
function wildLink(v){
  const b=game.villageInfo?.wilds;
  return btn("✦ "+L("潮境远征","Tidewilds")+" · "+(v.history.length<8?L("完成 E08","After E08"):b?.active?
    harborName(b.state.camp.port)+" "+b.state.camp.round+"/12":L("探索五港","Explore"))+" ↗",()=>{
      wildLeader=wildTarget=-1;showDeck(20);
    },"wildLink");
}
function wildArt(port,tier,kind,seen){
  const c=node("canvas","");c.width=160;c.height=62;c.className="wildArt";
  const g=c.getContext("2d");
  const [sky,land,hills,light]=[
    ["#ffb673","#7ba150","#a45454","#ffe28d"],["#8ad5dd","#58966c","#517a89","#fff5c4"],
    ["#ef9f7a","#a34e4f","#883947","#ffd170"],["#d2aad0","#56827c","#504978","#ffcb8d"],
    ["#263563","#3a776b","#322e60","#b1ffb2"]
  ][port];
  const r=(x,y,w,h,col)=>{g.fillStyle=col;g.fillRect(Math.floor(x),Math.floor(y),w,h)};
  const ink="#132b3c";
  const scene=g.createLinearGradient(0,0,0,35);scene.addColorStop(0,sky);scene.addColorStop(1,light);
  r(0,0,160,35,scene);
  for(let y=-7;y<=7;y++){let x=Math.floor(Math.sqrt(52-y*y));r(105-x,16+y,x*2+1,1,light)}
  for(let i=0;i<8;i++){const x=(43*i+port*7)%154,y=4+(i*19)%14;r(x,y,11,1,"#fff4d78c");r(x+4,y-1,5,1,"#fff4d78c")}
  for(let x=0;x<160;x++){
    let h=Math.floor(6+4*Math.sin(x*.11+port)+3*Math.cos(x*.23)+Math.max(0,15-Math.abs(x-35))*(port===2?1.4:.6));
    r(x,35-h,1,h,hills);r(x,31-h,1,4,hills+"66");
  }
  r(0,35,160,27,"#267084");
  for(let i=0;i<88;i++)r(i*47%160,36+i*13%25,2+i%11,1,i%6?"#50afa9":"#ffda89");
  for(let j=0;j<13;j++){
    const a=Math.floor(Math.sqrt(1-(j-6)**2/49)*56);
    r(80-a,40+j,a*2,1,j>10?ink:j>8?hills:land);
  }
  function pine(x,y,h){
    r(x,y-h,1,h,ink);
    for(let a=2;a<h;a++){let b=Math.floor(a/4+a%3/2);r(x-b,y-h+a,2*b,1,a%4?ink:"#254957")}
  }
  for(let i=0;i<6;i++)pine(39+i*5,43,9+(i+port)*7%12);
  function house(x,y,h){
    r(x-5,y-h,11,h,"#ffdfa0");r(x+1,y-h,5,h,"#cd794e");r(x-2,y-5,3,5,ink);r(x+2,y-6,2,3,light);
    for(let j=0;j<7;j++)r(x-j,y-h-6+j,1+j*2,1,j===6?ink:kind===2?"#327c7c":kind===3?"#88396a":"#b64243");
    r(x-1,y-h-10,1,5,ink);r(x,y-h-10,5,3,"#ff974c");
  }
  if(tier===0){
    for(let j=0;j<10;j++){r(73-j,35+j,j*2,1,"#ffcb6c");r(73,35+j,j,1,"#c16143")}
    r(71,40,4,5,ink);
  }
  for(let j=0;j<tier;j++)house([73,94,112][j],44,[9,12,8][j]);
  if(tier>=2){r(109,46,43,2,ink);for(let j=0;j<5;j++)r(110+9*j,48,2,5,ink)}
  if(tier>=3)house(60,44,18);
  if(tier>0){
    if(kind===1)for(let a=0;a<6;a++){
      r(34+4*a,44,2,5,"#f7bd53");r(33+4*a,43-a%2,4,3,"#ffe979");
    }
    if(kind===2){
      r(22,46,34,3,ink);r(26,49,25,2,ink);r(33,33,2,13,ink);
      for(let j=0;j<9;j++)r(35,35+j,j+1,1,light);
    }
    if(kind===3){
      r(48,26,2,21,ink);r(49,26,12,10,"#fcf2c4");r(54,27,2,8,"#df5253");r(51,30,8,2,"#df5253");
    }
  }
  r(85,47,5,1,ink);r(86,44,3,3,"#ed6844");r(87,43,1,3,"#fff493");
  for(let i=0;i<6;i++)r(87+i%3,41-i*2,2,1,"#fff5d5aa");
  if(port===3||seen>4){r(135,36,15,2,ink);r(141,23,1,14,ink);for(let j=0;j<9;j++)r(141-j,26+j,j,1,light)}
  for(let j=0;j<5;j++){pine(5+j*5,63,21+(j*13)%23);pine(144+j*5,64,10+(j*13)%22)}
  if(port===4)for(let j=0;j<27;j++)r(j*61%160,10+j*11%49,1,1,light);
  c.setAttribute("aria-hidden","true");
  return c;
}
function wildTile(kind){
  const c=node("canvas","");c.width=24;c.height=18;
  const g=c.getContext("2d"),ink="#172c40",gold="#ffda7f",teal="#85e9b0";
  const r=(x,y,w,h,color)=>{g.fillStyle=color;g.fillRect(x,y,w,h)};
  r(2,13,20,3,ink);r(4,16,16,1,"#417f81");r(4,10,16,4,"#84a55e");r(6,9,12,1,teal);
  if(kind===0||kind===3){
    if(kind===3)for(let i=0;i<11;i++){r(10-Math.floor(i*.6),3+i,4+i,1,"#a65b48");r(10-Math.floor(i*.6),3+i,4,1,"#ffb872")}
    for(let i=0;i<3;i++){
      const x=7+i*4,y=kind?2+i:4+i%2;
      r(x,y,1,7,"#e79143");r(x-1,y,3,4,gold);r(x-2,y+5,5,1,teal);
    }
  }else if(kind===1){
    for(const x of [7,16,11])for(let j=0;j<10;j++){
      const a=Math.floor(j/4+j%3/2);r(x-a,(x===11?1:4)+j,2*a+1,1,j%3?"#1d6554":teal);
    }
  }else if(kind===4){
    r(4,10,16,3,"#ae5e47");r(6,13,12,2,ink);r(9,1,2,10,ink);r(6,4,11,1,"#ac6843");
    for(let j=0;j<6;j++)r(11,2+j,j+1,1,"#ffe0a1");
    r(1,14,8,2,"#62c7d5");
  }else{
    r(5,11,13,3,kind===2?"#57c9e2":"#77618f");
    for(const x of [8,15]){r(x,6,1,7,teal);r(x-2,8,5,2,teal);r(x-2,4,5,3,"#ff91a7");r(x,3,1,5,gold)}
    if(kind===5){r(3,1,9,1,"#cfbff3");r(11,3,11,1,"#cfbff3")}
  }
  c.setAttribute("aria-hidden","true");return c;
}

function wildPage(v){
  const w=wildWords(),b=game.villageInfo?.wilds,wrap=div("wildBook"),logs=v.living?.tidewilds?.logs||[],last=logs.at(-1);
  $("caption").textContent=L("潮境远征","Tidewilds");
  const back=btn(L("← 航程","← Story"),()=>showDeck(0),"wildBack");
  page.replaceChildren(wrap);
  if(game.speed||!b){
    const countdown=b?.active?b.due-game.tick:0;
    wrap.append(back,node("h3",L("世界正在运行","Time is passing")),
      node("p",L("远征中，每 90 步旅人会自行带队行动一次。暂停后可接手。","During a run, the party acts every 90 ticks. Pause to take over.")),
      btn(L("暂停并查看远征","Pause and inspect"),()=>command({action:"Speed",value:0}),"wildPause"));
    if(last){
      const camp=b?.state.camp;
      wrap.append(node("b",harborName(last.port)+" · "+last.moves.length+"/12"+(countdown>0?L(" · 下次行动约需 "," · Next move in ≈ ")+countdown+L(" 步"," ticks"):"")));
      if(camp){
        const grid=div("wildGrid");
        camp.terrain.forEach((type,i)=>{
          const el=div("wildLiveTile");
          if(type===6)el.append("?");
          else el.append(wildTile(type),node("small",((camp.seen&(1<<i))?"✓ ":"")+w.places[type]));
          grid.append(el);
        });
        const card=div("wildTown",wildArt(last.port,b.tier,b.leading+1,12),
          node("b",w.villages[b.tier]+" · ♥ "+camp.hp),node("small",camp.stock.map((n,i)=>w.goods[i]+" "+n).join(" · ")));
        if(b.active){
          const wave=Math.floor(camp.round/4);
          card.append(node("b",w.hazards[camp.storms[wave]]+" · "+(wave+1)*4+"/12"),
            node("small",b.need[wave].map((n,i)=>n?w.goods[i]+" "+n:"").filter(Boolean).join(" + ")));
        }else card.append(node("b",b.won?L("守住了","Held"):L("营地失守","Camp lost")));
        wrap.append(div("wildTerrain",grid,card));
      }
      const log=last.moves.at(-1);
      if(log)wrap.append(node("small",travelerName(log.leader)+" · "+(log.action<12?L("探索地块 ","Surveyed site ")+(log.action+1):log.action<15?w.works[log.action-12]:log.action===15?L("救治","Treated injuries"):L("应急补给","Emergency stores"))));
    }
    return;
  }
  const s=b.state,c=s.camp,k=c.port,rev=b.revision,tick=game.tick,generation=game.generation;
  const locked=v.living.villages.mode!==2||game.grotto?.active;
  const difficulty=[L("轻松","Relaxed"),L("标准","Standard"),L("艰难","Hard")][s.difficulty];
  const fmt=(a)=>a.map((n,i)=>n?w.goods[i]+" "+n:"").filter(Boolean).join(" + ");
  const name=a=>a<12?(a+1)+" · "+w.places[c.terrain[a]]:a<15?w.works[a-12]:a===15?L("救治","Treat"):L("开储备箱","Open cache");
  const history=last?.moves.at(-1);
  const next=()=>{wildLeader=wildTarget=-1;draw()};
  async function send(action,leader){
    if(locked||wildBusy||tab!==20)return;
    wildBusy=true;
    try{
      const ok=await command({action:"Enterprise",instance:v.id,generation,order:{kind:"tidewild",tick,revision:rev,action,leader}});
      if(!ok)await poll();
      if(journal.open&&tab===20&&game.voyage?.id===v.id){
        next();journal.scrollTop=0;
        page.querySelector(".wildCommit:not([disabled]),.wildStart:not([disabled])")?.focus({preventScroll:true});
      }
    }finally{wildBusy=false}
  }
  const summary=div("wildTop",back,node("b",difficulty+" · "+(b.active?w.shores[k]:L("群岛航线","Island routes"))),
    node("small",L("守住 ","Held ")+s.earned.filter(Boolean).length+"/5"));
  wrap.append(summary);
  if(locked)wrap.append(game.grotto?.active?btn(L("先结束潮窟远征","Resume cave first"),()=>showDeck(7)):
    btn(L("切换到管理模式后可下令 ↗","Switch to Manage to give orders ↗"),()=>openCouncil(v,7),"wildMode"));
  if(v.history.length<8)wrap.append(node("b",L("完成 E08 后解锁潮境远征。","Finish E08 to unlock the Tidewilds.")));
  if(!b.active){
    if(last){
      const amount=2+b.tier;
      const outcome=b.won?L("守住了","Held")+" · "+harborName(k)+L(" 信任 +"," trust +")+amount:L("营地失守 · 信任 −3 · 健康 −3","Camp lost · Trust −3 · Health −3");
      const trail=s.charters[k]?w.powers[s.charters[k]-1]:L("尚未立下传统","No tradition yet");
      const end=div("wildResult",wildArt(k,b.won?b.tier:0,s.charters[k],12),div("",
        node("b",outcome),node("small",c.round+"/12 · "+L("完整防御 ","Perfect defenses ")+c.rescues+"/3 · "+trail),
        node("small",c.hits.map((d,i)=>w.hazards[c.storms[i]]+" "+(c.round<4*(i+1)?"—":d?"−"+(2*d):"✓")).join(" · "))));
      end.setAttribute("role","status");wrap.append(end);
    }else wrap.append(node("p",L("挑一片海岸，探索相邻地块，建造聚落。撑过第 4、8、12 轮的危机，把传统带回家。","Choose a coast, explore adjacent sites and build a settlement. Survive watches 4, 8 and 12 to bring a tradition home.")));
    const routes=div("wildRoutes");
    b.preview.forEach(({port:i,ready,storms,local})=>{
      const tier=s.levels[i],tradition=s.charters[i],meta=v.living.towns[i];
      const label=s.earned[i]?L("已守住","Held"):s.tries[i]===2?L("本季封航","Closed"):s.tries[i]?L("重试 · ","Retry · ")+w.goods[storms[0]]+" +1":L("登陆","Land");
      const start=btn(label,()=>send(20+i,3),"wildStart");
      start.disabled=locked||!ready;
      start.setAttribute("aria-label",harborName(i)+" · "+label);
      const text=div("wildShore",node("b",w.shores[i]+" · "+harborName(i)),
        node("small",storms.map(n=>w.hazards[n]).join(" → ")),
        node("small",L("健康 ","Health ")+meta.health+" · "+w.villages[tier]+(tradition?" · "+w.powers[tradition-1]:L(" · 偏好 "," · Local ")+w.goods[local])));
      routes.append(div("wildRoute",wildArt(i,tier,tradition,tier*3),text,start));
    });
    wrap.append(routes);
  }
  if(b.active){
    const [suggested,defaultLeader]=b.choice;
    const target=b.options.some(p=>p.action===wildTarget)?wildTarget:suggested;
    const recommended=b.options.filter(p=>p.action===target).sort((a,z)=>z.score-a.score)[0];
    const leader=wildLeader===-1?recommended.leader:wildLeader;
    const selected=b.options.find(p=>p.action===target&&p.leader===leader);
    const change=(a,i=-1)=>{
      const old=document.activeElement;
      const selector=old?.classList.contains("wildLead")?".wildLead.selected":old?.classList.contains("wildSuggest")?".wildSuggest":"[data-action='"+a+"']";
      wildTarget=a;wildLeader=i;draw();page.querySelector(selector)?.focus({preventScroll:true});
    };
    const wave=Math.floor(c.round/4),sites=c.seen.toString(2).split("1").length-1;
    const needs=b.need[wave];
    const missing=needs.map((n,i)=>Math.max(0,n-c.stock[i]));
    const left=4-c.round%4;
    const header=div("wildStorm",node("b",L("第 ","Watch ")+(c.round+1)+"/12 · "+w.hazards[c.storms[wave]]),
      node("span",L("含本轮还剩 ","Due in ")+left+L(" 轮"," watches")+" · "+fmt(needs)),
      node("strong",fmt(missing)?L("缺 ","Lack ")+fmt(missing):L("已备齐","Ready")));
    header.classList.toggle("danger",left===1&&missing.some(Boolean));wrap.append(header);
    const band=div("wildStock",node("b","♥ "+c.hp+"/"+(10-2*s.difficulty)),
      ...c.stock.map((x,i)=>node("span",w.goods[i]+" "+x)),
      node("small",w.villages[b.tier]+" · "+sites+"/12"));
    wrap.append(band);
    const map=div("wildGrid");
    function actionButton(a,label,cls){
      const chosen=target===a;
      const el=btn(label,()=>change(a,wildLeader),cls+(chosen?" selected":""));
      el.disabled=!b.options.some(p=>p.action===a);
      el.setAttribute("aria-pressed",String(chosen));
      el.dataset.action=a;
      return el;
    }
    c.terrain.forEach((kind,i)=>{
      const gone=!!(c.seen&(1<<i)),fog=kind===6;
      const tile=actionButton(i,"","wildSite"+(fog?" fog":gone?" visited":""));
      if(fog)tile.append(node("b","·  ?  ·"));
      else tile.append(wildTile(kind),node("span",(gone?"✓ ":kind>=3?"! ":"")+w.places[kind]),node("small",(i+1)+" · "+w.goods[kind%3]));
      tile.setAttribute("aria-label",fog?L("未勘探","Unknown"):name(i)+" · "+w.goods[kind%3]);
      map.append(tile);
    });
    const hot=div("wildJobs");
    w.works.forEach((text,i)=>hot.append(actionButton(12+i,text+" "+c.works[i]+"/2","wildJob")));
    hot.append(actionButton(15,L("救治 · 药 1","Treat · 1 herb"),"wildJob"),actionButton(16,L("储备箱 · 各 +1","Cache · +1 each"),"wildJob"));
    const leading=b.leading;
    const town=div("wildTown",wildArt(k,b.tier,leading+1,sites),hot,
      node("small",(b.tier?w.powers[leading]:L("本地偏好 ","Local ")+w.goods[b.preview[k].local])+" · "+L("地块 / 设施 ","Sites / Works ")+sites+" / "+c.works.reduce((a,x)=>a+x,0)+" → "+(["3 / 1","5 / 2","7 / 3",L("港城","City")][b.tier])));
    wrap.append(div("wildTerrain",map,town));
    const crew=div("wildCrew");
    s.skills.forEach((xp,i)=>{
      const p=b.options.find(o=>o.leader===i&&o.action===target);
      const face=node("canvas","");face.width=33;face.height=40;
      traveler(face.getContext("2d"),16,37,i,2,"idle",0);
      const pick=btn("",()=>change(target,i),"wildLead"+(i===leader?" selected":""));
      pick.setAttribute("aria-pressed",String(i===leader));
      pick.append(face,div("",node("b",travelerName(i)+(c.tired===i?L(" · 疲劳"," · Tired"):"")),
        node("small",w.skills[p.field]+" "+Math.floor(xp[p.field]/3)+" · "+(xp[p.field]===9?"MAX":xp[p.field]%3+"/3")+(p.trained?" ↑":"")),
        node("small",w.traits[s.nature[i]]+(p.action<12?" · +"+p.yield_count+(p.strain?" ♥−"+p.strain:""):""))));
      crew.append(pick);
    });
    wrap.append(crew);
    const p=selected;
    const preview=div("wildPreview",node("b",travelerName(leader)+" → "+name(target)),
      node("small",L("行动后 ","After ")+"♥ "+p.hp+" · "+p.stock.map((x,i)=>w.goods[i]+" "+x).join(" · ")+(p.tier>b.tier?" ↑ "+w.villages[p.tier]:"")));
    const go=btn(p.hp?L("执行 →","Commit →"):L("确认失守","Accept loss"),()=>send(target,leader),"wildCommit");
    go.disabled=locked;
    if(!p.hp)go.classList.add("peril");
    const advice=btn(L("建议 · ","Suggest · ")+travelerName(defaultLeader)+" → "+name(suggested),()=>change(suggested,defaultLeader),"wildSuggest");
    const resume=btn(L("让旅人接手","Let crew act"),()=>command({action:"Speed",value:3}),"wildAuto");
    resume.disabled=locked;
    wrap.append(div("wildSend",preview,go),div("wildHands",advice,resume),
      node("small",L("世界每运行 90 步自动行动一次。手动执行不会推进时间。","One automatic action per 90 world ticks. Manual actions take no world time.")));
    if(history)wrap.append(node("small",(history.auto?L("自主","Autonomous"):L("上轮","Last"))+" · "+travelerName(history.leader)+" → "+name(history.action)));
  }
  const guide=node("details","");guide.className="wildGuide";
  guide.append(node("summary",L("危机预报、专长与传承","Forecast, skills and succession")));
  if(b.active)b.need.forEach((row,i)=>guide.append(node("small",4*(i+1)+" · "+w.hazards[c.storms[i]]+" · "+(c.round>=4*(i+1)?L("已过","Past"):fmt(row)))));
  s.skills.forEach((row,i)=>guide.append(node("small",travelerName(i)+" · "+row.map((n,j)=>w.skills[j]+" "+Math.floor(n/3)+" ("+n+"/9)").join(" · "))));
  for(const text of [
    L("先选地块或设施，再选领队，确认后执行。! 是险地，疲劳或不熟悉地形可能扣血。每 3 次练习升一级，上限 3。","Pick a site or work, then a leader and commit. Hazard sites (!) and fatigue can cost health. Every three practices give one level, up to three."),
    L("先找到对应物资，才能建造。两级分别耗 1、2 份同类物资。设施提高采集量，每级减免对应主灾需求 1 份。每波可开箱一次。","Find a resource before building. Levels cost 1 then 2 matching supplies. Works boost yields and cut matching primary demands by one per level. One cache per wave."),
    L("危机会消耗物资。每缺一份，营地扣 2 点，村庄健康扣 1 点，每波最多扣 4 点村庄健康。失守后本季可重试一次。","Threats consume supplies. Each unit short costs 2 camp health and 1 village health (up to 4 village health per wave). One retry per shore."),
    L("守住并建成聚落后，等级最高的设施决定传统，同级优先本地偏好，再看首波所需。每两日补 1 份，港城补 2 份。市镇以上另加 1 健康。","Hold a settlement to found a tradition. Highest work wins, ties favor local craft, then the first threat. Every two days gain 1 supply (2 in cities). Towns and cities also gain 1 health."),
    L("新一季保留村庄传统和每位旅人最强的一门已升级专长，专长从一级起步。","Traditions persist. Each traveler keeps one level of their strongest trained skill next season.")
  ])guide.append(node("p",text));
  wrap.append(guide);
}
