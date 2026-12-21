// Exercise event handlers against an isolated shipped engine with a mock DOM.
// This tests data integration and player commands only, never visual layout.
const { spawn } = require("node:child_process"),
  fs = require("node:fs"),
  path = require("node:path"),
  os = require("node:os"),
  assert = require("node:assert/strict"),
  vm = require("node:vm"),
  crypto = require("node:crypto");
const exe = path.resolve(
    process.argv[2] || "dist/Soulwild-0.8.5-preview/Engine.exe",
  ),
  root = fs.mkdtempSync(path.join(os.tmpdir(), "sw-journey-")),
  origin = "http://127.0.0.1:4388";
const delay = (ms) => new Promise((r) => setTimeout(r, ms));
let engine;
const html = fs.readFileSync("ui/index.html", "utf8");
const js = ["story", "locale", "voyage"].reduce(
  (s, k) =>
    s.replace("/* " + k.toUpperCase() + " */", () =>
      fs.readFileSync("ui/" + k + ".js", "utf8"),
    ),
  html.split("<script>")[1].split("</script>")[0],
);
async function play(lang, slot) {
  const { noop, els, doc, nav, frames } = require("./dom.cjs")(html);
  const errors = [],
    commands = [];
  const ctx = vm.createContext({
    document: doc,
    confirm: () => true,
    crypto,
    performance,
    setTimeout,
    clearTimeout,
    requestAnimationFrame: noop,
    setInterval: noop,
    clearInterval: noop,
    localStorage: { getItem: (k) => (k === "sw.lang" ? lang : null) },
    console: { error: (e) => errors.push(String(e)) },
    async fetch(endpoint, opts) {
      assert.ok(["/state", "/command", "/slots", "/map"].includes(endpoint));
      if (opts) commands.push(JSON.parse(opts.body).action);
      const response = await fetch(origin + endpoint, {
        ...opts,
        headers: { ...opts?.headers, Origin: origin },
        signal: AbortSignal.timeout(5000),
      });
      if (!response.ok)
        errors.push([endpoint, response.status, commands.at(-1)]);
      return response;
    },
  });
  const run = (s) => vm.runInContext(s, ctx);
  const flatten = (el) =>
    el?.children ? [el, ...el.children.flatMap(flatten)] : [];
  const buttons = () => flatten(els.paper).filter((x) => x.tag === "button");
  const choices = () => buttons().filter((b) => b.className === "choice");
  const tap = async (b) => {
    assert.ok(
      b && !b.disabled && b.onclick,
      "No enabled button at " +
        run("game?.voyage?.event") +
        " / " +
        buttons()
          .map((x) => x.textContent)
          .join(","),
    );
    await b.onclick();
    assert.deepEqual(errors, []);
  };
  run(js);
  await run("poll()");
  await tap(els.book);
  if (slot > 1) await tap(els.tabs.children[4]);
  await tap(buttons().find((b) => /^(新旅程|New voyage)$/.test(b.textContent)));
  await tap(buttons().find((b) => /^(登船|Embark)$/.test(b.textContent)));
  assert.equal(run("game.slot"), slot);
  assert.equal(run("game.voyage.journal.missions.length"), 0);
  assert.equal(run("game.voyage.journal.strategy.priority"),1);
  const prints=[];
  const tactics=[];
  await tap(els.back);
  await tap(els.edit);
  const rev = run("game.agents[selected].revision");
  els.soul.value = lang==="en" ? "Brave, no hunting" : "勇敢，绝不狩猎";
  els.prompt.value = lang==="en" ? "Hunt then sing then help Pine Bay" : "狩猎再唱歌再去松针湾送药";
  els.prompt.oninput();
  const planText = async () => {
    for(let i=0;i<50 && !els.wishPlan.children.length;i++) await delay(40);
    const s = els.wishPlan.children.map(e=>e.textContent).join(" ");
    assert.ok(s,els.editAlert.textContent);
    if(lang==="en") assert.doesNotMatch(s,/[\u4e00-\u9fff]|undefined/);
    return s;
  };
  const summaryText = await planText();
  assert.match(summaryText,/跳过|Skipped/);
  assert.match(summaryText,/未识别|No clear/);
  assert.match(summaryText,/松针湾|Pine Bay/);
  const [job,place,use,add] = els.wishTools.children;
  job.lastChild.value=4;
  job.lastChild.onchange();
  place.lastChild.value=2;
  place.lastChild.onchange();
  await tap(use);
  job.lastChild.value=7;
  job.lastChild.onchange();
  await tap(add);
  assert.match(els.prompt.value,/钓鱼.+再采矿|Fish.+then Mine ore/);
  assert.match(await planText(),/首站|First stop/);
  assert.equal((await (await fetch(origin+"/state")).json()).agents[run("selected")].revision,rev);
  els.editor.close();
  await tap(els.book);
  await tap(els.tabs.children[1]);
  const order = () =>
    buttons().filter((b) => /^(优先送达|Send first)$/.test(b.textContent));
  assert.equal(order().length, 4);
  if (lang === "en")
    assert.doesNotMatch(
      flatten(els.paper)
        .map((x) => x.textContent)
        .join(" "),
      /[\u4e00-\u9fff]|undefined/,
    );
  await tap(order()[slot]);
  assert.equal(run("game.voyage.harbors.priority"), slot + 1);
  assert.equal(order().length, 0);
  await tap(els.tabs.children[0]);
  const start = Date.now();
  let inspections = 0;
  let council = null;
  const crossing = !!process.env.SOULWILD_CROSSING_TEST;
  const dock = {plans:[], offers:[]};
  const byClass = name=>buttons().filter(b=>b.className===name);
  while (Date.now() - start < 90000) {
    await run("poll()");
    const state = run("game");
    assert.equal(state.cloud.stats.calls, 0);
    assert.equal(state.saved, true);
    assert.deepEqual(errors, []);
    if (state.speed) {
      if (state.speed !== 8) await tap(nav[3]);
      await delay(33);
      continue;
    }
    const v = state.voyage;
    assert.ok(els.journal.open, "Decision is hidden at " + v.event);
    run("render(performance.now())");
    inspections++;
    if (inspections > 170) throw Error("Unexpected decision loop");
    if (lang === "en") {
      const text = flatten(els.paper)
        .map((x) => x.textContent || "")
        .join(" ");
      assert.doesNotMatch(text, /[\u4e00-\u9fff]/);
    }
    if (process.env.SOULWILD_MAIL_TEST && state.post) {
      const p=state.post;
      assert.ok([1,11,18].includes(v.event));
      if(!p.active)await tap(buttons().find(b=>b.className==="postOpen"));
      else assert.ok(p.signal);
      const routes=buttons().filter(b=>b.className.startsWith("postRoute"));
      assert.equal(routes.length,p.offers.length);
      const before=commands.length;
      for(const b of routes)await tap(b);
      const old=state.voyage.mail?.at(-1)?.first;
      const selected=p.signal?
        p.offers.find(o=>slot===1?o.light&&o.port!==old.port:!o.light&&o.port===old.port):
        p.offers.find(o=>o.pick&&o.agent===[1,11,18].indexOf(v.event));
      const offer=selected||p.offers.find(o=>o.pick);
      await tap(routes[p.offers.indexOf(offer)]);
      const text=flatten(els.paper).map(x=>x.textContent||"").join(" ");
      assert.ok(text.includes("#"+offer.eta));
      if(lang==="en")assert.doesNotMatch(text,/[\u4e00-\u9fff]|undefined/);
      assert.equal(commands.length,before);
      await tap(buttons().find(b=>b.className==="postCommit"));
      const sent=run("game.voyage.mail.at(-1)");
      assert.equal((sent.second??sent.first).port,offer.port);
      assert.equal(run("game.voyage.ledger.ore"),v.ledger.ore-Number(offer.light));
      continue;
    }
    if (state.watch) {
      const w = state.watch;
      const cells = () =>
        buttons().filter((b) => b.className.startsWith("watchCell "));
      assert.equal(cells().length, 25);
      assert.ok(cells().every((b, i) => b.disabled === (w.costs[i] == null)));
      const choiceButton = (type) =>
        buttons().find((b) => b.className === type);
      if (slot === 1 && w.id === 0 && !v.alerts.at(-1).moves.length) {
        const before = w.left;
        await tap(choiceButton("watchPack"));
        assert.equal(run("game.watch.left"), before + 3);
        continue;
      }
      if (slot === 2 && w.id === 3) {
        await tap(choiceButton("watchLeave"));
        continue;
      }
      const p = w.plans[0];
      assert.ok(p && p.path.length > 0);
      await tap(choiceButton("watchPreview"));
      if (slot === 1) await tap(cells()[p.path[0]]);
      else await tap(choiceButton("watchAccept"));
      continue;
    }
    if (v.ending != null) {
      if(process.env.SOULWILD_COUNCIL_TEST){
        assert.ok(council && v.minutes);
        assert.deepEqual(state.council,council);
        assert.equal(flatten(els.paper).filter(n=>n.className==="councilVoice").length,3);
      }
      if(process.env.SOULWILD_MAIL_TEST){
        assert.equal(commands.filter(x=>x==="Post").length,6);
        assert.deepEqual(Array.from(v.mail,m=>m.event),[1,11,18]);
        assert.ok(v.mail.every(m=>m.arrived!=null&&m.answered!=null));
        assert.equal(flatten(els.paper).filter(n=>n.className==="postReceipt").length,3);
      }
      if(process.env.SOULWILD_ROUNDS_TEST){
        assert.deepEqual(Array.from(v.rounds,r=>r.visits.length),[2,2,2]);
        assert.equal(commands.filter(x=>x==="Visit").length,6);
        assert.ok(flatten(els.paper).some(n=>/绿太阳巡诊|Green Sun rounds/.test(n.textContent)));
      }
      assert.equal(
        v.pledges.entries[4].missed,
        v.history[slot === 1 ? 14 : 8].tick,
      );
      assert.equal(v.pledges.delegate, false);
      assert.equal(state.threads[4].state, "missed");
      assert.equal(v.callings.length, 3);
      await tap(els.tabs.children[2]);
      const cards = () =>
        els.paper.children.filter((x) => x.className === "quest");
      assert.equal(cards().length, 3);
      for (let i = 0; i < 3; i++) {
        for (let j = 0; j < 3; j++) {
          const card = cards()[i];
          const options = flatten(card).filter((x) => x.tag === "button");
          if (lang === "en")
            assert.doesNotMatch(
              flatten(card)
                .map((x) => x.textContent)
                .join(" "),
              /[\u4e00-\u9fff]|undefined/,
            );
          if (!options.length || options[0].disabled) break;
          await tap(options[slot - 1]);
          assert.equal(
            run("game.voyage.callings[" + i + "].story.length"),
            j + 1,
          );
        }
      }
      assert.ok(commands.includes("Milestone"));
      await tap(els.tabs.children[0]);
      const summary = flatten(els.paper);
      assert.equal(summary.filter((x) => x.className === "chart").length, 1);
      assert.equal(
        summary.find((x) => x.className === "islands").children.length,
        5,
      );
      assert.equal(
        els.paper.children.filter((x) => x.tag === "article").length,
        3,
      );
      const fair=flatten(els.paper).find(x=>x.className==="fairBoard");
      assert.ok(fair);
      const stops=()=>buttons().filter(b=>b.className?.includes("fairStop"));
      assert.equal(stops().length,5);
      await tap(stops()[slot]);
      const panel=flatten(els.paper).find(x=>x.className==="fairBoard");
      const labels=flatten(panel).map(n=>n.textContent||"").join(" ");
      assert.match(labels,lang==="en"?/Lantern circuit/:/五港灯会/);
      if(lang==="en")assert.doesNotMatch(labels,/[\u4e00-\u9fff]/);
      assert.equal(flatten(panel).filter(n=>n.className==="fairPlan").length,2);
      const subscribe = () =>
        buttons().filter((b) => b.className === "guildJoin");
      assert.equal(subscribe().length, 5);
      await tap(subscribe()[slot]);
      assert.equal(run("game.voyage.guild.focus"), slot);
      await tap(els.tabs.children[1]);
      assert.equal(subscribe()[slot].disabled, true);
      await tap(buttons().find((b) => b.className === "guildStop"));
      assert.equal(run("game.voyage.guild.focus"), null);
      assert.equal(run("game.voyage.guild.revision"), 2);
      await tap(els.tabs.children[3]);
      const log = els.paper.children.filter((x) => x.tag === "article");
      assert.equal(log.length, 38);
      assert.equal(v.alerts.length, 5);
      assert.ok(v.alerts.every((a) => a.closed != null));
      assert.equal(v.rescues.length, 3);
      assert.ok(v.rescues.every((r) => r.stage === "Done"));
      if (lang === "en")
        assert.doesNotMatch(
          flatten(els.paper)
            .map((x) => x.textContent || "")
            .join(" "),
          /[\u4e00-\u9fff]/,
        );
      assert.equal(v.journal.missions.length, 6);
      assert.equal(v.history.length, 24);
      assert.equal(v.encounters.length, 2);
      assert.equal(v.ending, slot === 1 ? 0 : 2);
      if(crossing){
        assert.equal(dock.kept,slot===1);
        assert.ok(dock.offers.includes(slot===1?"grateful":"amends"));
        assert.equal(commands.filter(c=>c==="GiveWord").length,1);
        for (const [i,voice] of council.voices.entries()){
          const memory=voice.reasons.filter(r=>["honored","broken","reconciled"].includes(r.kind));
          assert.equal(memory.length,i===0||i===dock.courier?1:0);
          if(memory.length)assert.equal(memory[0].kind,slot===1?"honored":"broken");
        }
        dock.word=v.word;
      }
      return {
        lang,
        dock:crossing?dock:undefined,
        fairPlans:2,mail:v.mail,
        rounds:v.rounds,
        promise: v.pledges.entries[4],
        promiseDue: slot === 1 ? 15 : 9,
        sent: v.harbors.shipped,
        priority: slot + 1,
        boards: v.alerts,
        guildChanges: run("game.voyage.guild.revision"),
        quests: run("game.voyage.callings.map(c=>c.story.map(x=>x.choice))"),
        slot,
        inspections,
        tick: state.tick,
        events: v.history.length,
        surveys: v.journal.missions.length,
        rescues: v.rescues.map((r) => r.treatment),
        ports: summary.find((x) => x.className === "islands").children.length,
        ending: v.ending,
        council,
        retreat: v.encounters.map((c) => c.retreat),
        actions: commands.length,
        previews: commands.filter(x=>x==="PreviewWish").length,
        prints,
        tactics,
        strategyChanges:commands.filter(x=>x==="SurveyPolicy").length,
        drawCalls: frames(),
        apiCalls: state.cloud.stats.calls,
      };
    }
    if (state.rescue) {
      const r = v.rescues.at(-1);
      if(crossing && r.event===8 && r.stage==="Signal")
        dock.offers=state.rescue.offered.map(o=>o.term);
      assert.ok(["Signal", "Triage"].includes(r.stage));
      assert.equal(choices().length, r.stage === "Signal" ? 3 : 2);
      const allowed = choices().filter((b) => !b.disabled);
      await tap(slot === 1 ? allowed[0] : allowed.at(-1));
      continue;
    }
    if (state.field) {
      const m = state.field.mission;
      if (m.agent == null) {
        if (!m.id && !state.field.strategy.revision) {
          const bar=buttons().filter(b=>b.className.startsWith("policyPick"));
          assert.equal(bar.length,3);
          assert.ok(bar[1].disabled);
          await tap(bar[2]);
          assert.equal(run("game.field.strategy.priority"),2);
          await tap(buttons().find(b=>b.className==="lampPolicy"));
          assert.equal(run("game.field.strategy.lamps"),true);
          assert.equal(run("game.field.mission.agent"),null);
        }
        const rows = els.paper.children.filter((c) => c.className === "goods");
        assert.equal(rows.length, 3);
        await tap(rows[m.id % 3].children[slot]);
      } else {
        assert.ok(m.arrived != null);
        assert.ok(m.departure && m.departure.priority===2 && !m.departure.automatic);
        const find=type=>buttons().find(b=>b.className.split(" ").includes(type));
        const getTile=i=>buttons().find(b=>b.id==="printTile"+i);
        const picture=require("./solve_print.cjs")(state.field.print);
        const prior=v.people[m.agent], renown=state.agents[m.agent].bag.renown;
        const gear=["rope","lamp","armor"][m.id%3];
        await tap(find("printOpen"));
        if(!m.id){
          await tap(find("printTool"));
          await tap(getTile(0));
          assert.equal(run("game.field.mission.rubbing.cells[0]"),2);
          assert.equal(doc.getElementById("printWork").dataset.tool,"2");
          await tap(find("printTool"));
          await tap(find("printReset"));
          await tap(find("printCheck"));
          assert.equal(run("game.field.mission.rubbing.attempts"),1);
        }
        if(slot===2)await tap(find("printHint"));
        for(const [i,bit] of picture.entries()){
          if(bit && !getTile(i).className.includes("ink"))await tap(getTile(i));
        }
        await tap(find("printCheck"));
        const after=run("game");
        const r=after.field.mission.rubbing;
        assert.equal(r.solved,true);
        assert.equal(r.hints,slot-1);
        assert.equal(after.voyage.people[m.agent].xp,prior.xp+1);
        assert.equal(after.voyage.people[m.agent][gear],prior[gear]+1);
        assert.equal(after.agents[m.agent].bag.renown,renown+(slot===1?3:1));
        assert.ok(!find("printCheck") && getTile(0).disabled);
        if(lang==="en")assert.doesNotMatch(flatten(els.paper).map(x=>x.textContent).join(" "),/[\u4e00-\u9fff]|undefined/);
        prints.push({id:m.id,gear,hints:r.hints,checks:r.attempts,ink:picture.reduce((a,b)=>a+b),size:state.field.print.size});
        await tap(choices()[slot - 1]);
      }
      continue;
    }
    const c = v.encounters.at(-1);
    if (c && c.event === v.event && !c.retreat && !c.cleared) {
      const findClass=cls=>buttons().find(b=>b.className.split(" ").includes(cls));
      await tap(findClass("tacticStart"));
      const initial=run("game.tactics");
      const path=require("./route_tactics.cjs")(initial,c.event===17);
      const actor=c.event===17?0:2;
      const before=state.agents[actor].bag.renown;
      const actions=slot===2?path.slice(0,3).concat(10):path;
      for(const [round,op] of actions.entries()){
        const t=run("game.tactics");
        assert.equal(t.revision,round);
        const box=doc.getElementById("tacticBox");
        assert.ok(box);
        if(lang==="en")assert.doesNotMatch(flatten(box).map(x=>x.textContent||"").join(" "),/[\u4e00-\u9fff]/);
        if(op===10){await tap(findClass("tacticQuit"));break;}
        assert.ok(!t.options[op].hurt);
        if(op>=5)await tap(findClass("tacticGuard"));
        if(round%2===0){
          await box.onkeydown({key:["ArrowUp","ArrowRight","ArrowDown","ArrowLeft"," "][op%5],preventDefault:noop,stopPropagation:noop});
        }else await tap(buttons().find(b=>b.id==="maneuver"+op));
        assert.equal(run("game.tactics.board.pos"),t.options[op].pos);
      }
      const outcome=run("game.tactics.board");
      const reward=run("game").agents[actor].bag.renown-before;
      assert.equal(outcome.won,slot===1);
      assert.equal(outcome.lost,slot===2);
      assert.equal(reward,slot===1?7:0);
      tactics.push({event:c.event,actions,won:outcome.won,hits:outcome.hits,bonus:outcome.bonus,reward});
      continue;
    }
    if (v.event === 2 && v.pledges.entries[4].signed == null) {
      await tap(buttons().find((b) => b.className === "promiseOpen"));
      for (const enabled of [true, false]) {
        await tap(buttons().find((b) => b.className === "mandate"));
        assert.equal(run("game.voyage.pledges.delegate"), enabled);
      }
      assert.equal(run("game.voyage.pledges.mandate_revision"), 2);
      if (lang === "en")
        assert.doesNotMatch(
          flatten(els.paper)
            .map((x) => x.textContent)
            .join(" "),
          /[\u4e00-\u9fff]|undefined/,
        );
      await tap(buttons().find((b) => b.className.includes("promiseSign")));
      assert.equal(run("game.threads[4].state"), "pledged");
      await tap(buttons().find((b) => b.className === "promiseGo"));
      assert.equal(run("port"), 0);
      await tap(els.tabs.children[0]);
      continue;
    }
    if (v.event === 9 && slot === 1 && v.pledges.entries[4].notice == null) {
      await tap(els.tabs.children[2]);
      await tap(buttons().find((b) => b.className === "promiseNotice"));
      assert.equal(run("game.threads[4].state"), "notice");
      await tap(els.tabs.children[0]);
      continue;
    }
    if(process.env.SOULWILD_ROUNDS_TEST&&[2,10,19].includes(v.event)){
      const panel=doc.getElementById("clinicRounds");
      assert.ok(panel);
      const turn=state.rounds.row.visits.length;
      if(turn<2){
        const all=()=>flatten(panel);
        if(!turn)await tap(all().find(n=>n.tag==="button"&&/试排两班|Plan two shifts/.test(n.textContent)));
        if(lang==="en")assert.doesNotMatch(all().map(n=>n.textContent).join(" "),/[\u4e00-\u9fff]|undefined/);
        const preview=commands.length;
        const group=cls=>all().find(n=>n.className===cls);
        await tap(group("roundsAdvice").children[0]);
        await tap(group("roundsPorts").children.filter(n=>!n.disabled).at(-1));
        await tap(all().filter(n=>n.className==="roundsOptions")[1].children[0]);
        assert.equal(commands.length,preview);
        await tap(group("roundsReview").lastChild);
        const after=run("game");
        assert.equal(after.rounds.row.visits.length,turn+1);
        assert.equal(after.tick,state.tick);
        const r=after.rounds.row.visits.at(-1);
        assert.equal(r.kit,0);
        assert.equal(after.voyage.ports[r.port].patients,r.before-r.served);
        continue;
      }
    }
    let choice = slot === 1 ? 0 : 1;
    if(crossing && v.event===6 && !v.word) {
      assert.ok(state.crossingTalk.canSign);
      assert.equal(byClass("wordConsider").length,2);
      const before=commands.length;
      await tap(byClass("wordConsider")[0]);
      await tap(byClass("wordCancel")[0]);
      assert.equal(byClass("wordCommit").length,0);
      assert.equal(commands.length,before);
      dock.courier=slot===1?2:1;
      dock.before=v.people[dock.courier].trust[0];
      await tap(byClass("wordConsider")[dock.courier-1]);
      const sign=byClass("wordCommit")[0];
      await tap(sign);
      await sign.onclick();
      assert.equal(commands.length,before+1);
      assert.equal(run("game.voyage.word.courier"),dock.courier);
      assert.equal(byClass("wordConsider").length,0);
      assert.equal(run("game.tick"),state.tick);
      continue;
    }
    if(crossing && v.event===8){
      dock.kept=state.crossingTalk.kept;
      dock.after=v.people[dock.courier].trust[0];
      assert.equal(dock.after-dock.before,dock.kept?6:-6);
      assert.equal(dock.kept,v.fleet.on_time[dock.courier-1]);
      assert.ok(flatten(els.paper).some(n=>n.className==="wordReceipt"));
      await tap(els.tabs.children[2]);
      assert.ok(flatten(els.paper).some(n=>n.className==="wordReceipt"));
      await tap(els.tabs.children[0]);
    }
    if (v.event === 7) {
      choice = slot === 1 ? 3 : 1;
      const count = commands.length;
      const routes = buttons().filter(b=>b.className.startsWith("routePick"));
      if(crossing){
        const cards=byClass("dockPreview");
        assert.equal(cards.length,2);
        for(const [i,b] of cards.entries()){
          const plan=state.crossingTalk.voices[i].plan;
          await tap(b);
          assert.equal(routes[plan].className,"routePick current");
          assert.equal(commands.length,count);
        }
        dock.plans=state.crossingTalk.voices;
      }
      assert.equal(routes.length,4);
      for(const [i,b] of routes.entries()) {
        await tap(b);
        const board = flatten(els.paper).find(e=>e.className==="crossingView");
        const text = flatten(board).map(e=>e.textContent).join(" ");
        if(crossing && state.options[i].enabled)
          assert.match(text,state.options[i].crossing.on_time[dock.courier-1]?/\+6/:/−6/);
        for(const t of state.options[i].crossing.eta) assert.ok(text.includes("#"+t));
        assert.equal(commands.length,count);
      }
    }
    if (v.event === 17 || v.event === 23) choice = 0;
    if (v.event === 24) {
      choice = slot === 1 ? 0 : 2;
      if (process.env.SOULWILD_COUNCIL_TEST) {
        council=state.council;
        assert.equal(council.voices.length,3);
        assert.equal(council.pick,state.recommended);
        assert.deepEqual(Array.from(council.available),Array.from(state.options,o=>o.enabled));
        const cards=()=>flatten(els.paper).filter(n=>n.className==="councilVoice");
        const count=commands.length;
        assert.equal(cards().length,3);
        for (const [i,card] of cards().entries()){
          const who=council.voices[i];
          assert.equal(who.name,state.agents[i].persona.name);
          const text=flatten(card).map(n=>n.textContent).join(" ");
          assert.doesNotMatch(text,/undefined|NaN/);
          assert.ok(text.includes(run("tr(game.agents["+i+"].persona.name)")));
          assert.equal(card.children[0].tag,"summary");
          card.open=true;
          card.ontoggle();
          for(const r of who.reasons) if(r.tick) assert.ok(text.includes("#"+r.tick));
        }
        run("draw()");
        assert.ok(cards().every(card=>card.open));
        assert.equal(commands.length,count);
        assert.equal(choices().length,3);
      }
    }
    if (choices()[choice].disabled) {
      const credit = buttons().filter((b) =>
        /赊借|Borrow missing/.test(b.textContent),
      );
      if (credit.length) {
        await tap(credit.at(choice) || credit[0]);
        continue;
      }
      choice = choices().findIndex((b) => !b.disabled);
    }
    await tap(choices()[choice]);
  }
  throw Error("Timed out");
}
(async () => {
  assert.equal(
    await fetch(origin).then(
      () => true,
      () => false,
    ),
    false,
  );
  const env = { ...process.env, SOULWILD_TEST_DIR: root };
  delete env.OPENROUTER_API_KEY;
  engine = spawn(exe, ["--test-world", "--fast"], {
    env,
    windowsHide: true,
    stdio: "inherit",
  });
  const finished = new Promise((resolve) => engine.once("exit", resolve));
  for (let i = 0; i < 100; i++) {
    await delay(50);
    if (fs.existsSync(path.join(root, "check.json"))) break;
  }
  assert.equal(engine.exitCode, null);
  const report = {
    engine: crypto
      .createHash("sha256")
      .update(fs.readFileSync(exe))
      .digest("hex"),
    mode: "mock-dom-real-engine",
    runs: [],
  };
  for (const [lang, slot] of [
    ["zh", 1],
    ["en", 2],
  ]) {
    const result = await play(lang, slot);
    report.runs.push(result);
    console.log(result);
  }
  const response = await fetch(origin + "/command", {
    method: "POST",
    headers: { Origin: origin, "Content-Type": "application/json" },
    body: JSON.stringify({ action: "Quit" }),
  });
  assert.ok((await response.json()).saved);
  assert.equal(await finished, 0);
  fs.writeFileSync(
    process.env.SOULWILD_JOURNEY_REPORT||"target/fair-journey.json",
    JSON.stringify(report, null, 2) + "\n",
  );
})().catch((e) => {
  console.error(e);
  if (engine && engine.exitCode === null) engine.kill();
  process.exitCode = 1;
});
