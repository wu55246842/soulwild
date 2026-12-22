// Use the same embedded journal and HTTP harness as the market tests.
const assert=require("node:assert/strict");
module.exports=async function cave({lang,branch,els,run,commands,errors,ctx}){
  const flat=e=>[e,...(e.children||[]).flatMap(flat)];
  const matches=name=>flat(els.paper).filter(e=>e.className===name);
  const content=()=>flat(els.paper).map(e=>e.textContent).join(" ");
  const read=()=>{
    const s=content();
    if(branch==="study" && matches("study").length)assert.match(s,lang==="zh"?/潮窟纪事/:/Cave log/);
    else assert.match(s,lang==="zh"?/潮窟远征/:/Tide caves/);
    assert.doesNotMatch(s,/undefined|NaN|\[object Object\]/);
    if(lang==="en")assert.doesNotMatch(s,/\p{Script=Han}/u);
    assert.deepEqual(errors,[]);
    if(run("game.grotto.active")){
      const art=matches("caveArt")[0];
      assert.ok(art&&art.width===320&&art.height===92);
    }
  };
  const play=async(button)=>{
    assert.ok(button&&!button.disabled);
    const n=commands.length;
    await Promise.all([button.click(),button.click()]);
    assert.deepEqual(commands.slice(n),["Dive"]);
    read();
  };
  const move=i=>play(matches("caveMove").find(b=>b.dataset.move===String(i)));
  await els.book.click();
  await els.tabs.children[6].click();
  read();
  const click=async name=>{
    const button=matches(name)[0];
    assert.ok(button&&!button.disabled,name);
    await button.click();
    read();
  };
  if(branch==="medals"){
    assert.equal(matches("bellHonors").length,1);
    assert.match(content(),/9\/9/);
    assert.match(content(),lang==="zh"?/九星领航员/:/Nine-star navigator/);
    await els.tabs.children[3].click();
    assert.equal(matches("bellScore").length,3);
    assert.equal(matches("openReplay").length,3);
  }else if(branch==="elite"){
    await play(matches("equipTool")[0]);
    for(let i=0;i<3;i++)await play(matches("bellToggle")[0]);
    assert.ok(run("game.grotto.board.bell"));
    for(const choice of [1,1,0])await move(choice);
    assert.equal(matches("bellToggle").length,0);
    const n=commands.length;
    await click("askTactics");
    assert.equal(commands.length,n);
    assert.equal(matches("askTactics").length,0);
    await move(9);
    assert.ok(run("game.grotto.board.offered"));
    await move(8);
    assert.ok(run("game.grotto.board.invoked"));
    for(const choice of [5,6,7])await move(choice);
    assert.ok(run("game.grotto.board.linked"));
  }else if(branch==="finish"){
    for(let i=0;i<12 && run("game.grotto.active");i++){
      await move(run("game.grotto.advice"));
    }
    assert.equal(run("game.grotto.runs.at(-1).outcome"),"won");
    assert.equal(matches("bellScore").length,1);
    assert.equal(matches("bellHonors").length,1);
    assert.match(content(),lang==="zh"?/深潮勋章/:/Deep tide medals/);
    await play(matches("caveClaim")[0]);
  }else if(branch==="study"){
    await els.tabs.children[3].click();
    assert.equal(matches("openReplay").length,2);
    await click("openReplay");
    await click("nextReplay");
    await click("prevReplay");
    await click("lastReplay");
    assert.match(content(),lang==="zh"?/守卫已压制/:/Guardian subdued/);
    await click("prevReplay");
    await click("enterPractice");
    const practice=async id=>{
      const b=matches("practiceMove").find(e=>e.dataset.move===String(id));
      assert.ok(b);
      await b.click();
      read();
    };
    await click("exitPractice");
    await click("closeReplay");
    await click("openReplay");
    await click("enterPractice");
    await practice(0);
    await click("undoPractice");
    for(const m of [0,0,0])await practice(m);
    await click("autoPractice");
    assert.equal(matches("autoPractice").length,0);
    assert.match(content(),lang==="zh"?/试演 · 不存档/:/Practice · no saves/);
    assert.match(content(),lang==="zh"?/守卫已压制/:/Guardian subdued/);
    await click("undoPractice");
    assert.ok(matches("practiceMove").length>0);
    await click("exitPractice");
    assert.equal(matches("practiceMove").length,0);
    await click("closeReplay");
    assert.deepEqual(commands,[]);
  }else if(branch==="forge"){
    assert.equal(matches("forgeTool").length,3);
    for(const name of lang==="zh"?["护甲","救援索","探灯"]:["Armor","Rope","Lamp"]){
      assert.ok(content().includes(name));
    }
    const picker=matches("forgeOwner")[0].children[0];
    picker.value="1";
    picker.onchange();
    const button=matches("forgeTool").find(b=>b.dataset.tool==="line");
    assert.ok(button&&!button.disabled);
    ctx.confirm=()=>false;
    await button.click();
    assert.deepEqual(commands,[]);
    ctx.confirm=()=>true;
    await play(button);
    assert.equal(matches("forgeTool").length,0);
    assert.match(content(),lang==="zh"?/浮鲸索/:/Whale line/);
    await els.tabs.children[2].click();
    assert.match(content(),lang==="zh"?/潮窟装备/:/Cave gear/);
  }else if(branch==="equip"){
    assert.equal(matches("equipTool").length,1);
    await play(matches("equipTool")[0]);
    await play(matches("unequipTool")[0]);
    await play(matches("equipTool")[0]);
    assert.match(content(),/0\/2/);
    await move(1);
    assert.match(content(),/1\/2/);
    assert.equal(matches("equipTool").length,0);
    assert.match(content(),lang==="zh"?/已生效/:/Applied/);
  }else if(branch==="ridge"){
    await move(0);
    await move(0);
    assert.match(content(),lang==="zh"?/本次已无法强化/:/Too few forks left/);
    assert.doesNotMatch(content(),/潜入潮池两次可强化|Dive twice to upgrade/);
  }else if(branch==="start"){
    assert.equal(matches("caveLocate").length,1);
    await play(matches("caveEnter")[0]);
    for(const m of [1,0,0])await move(m);
    assert.equal(matches("caveMove").length,4);
  }else if(branch==="withdraw"){
    ctx.confirm=()=>false;
    await matches("caveLeave")[0].click();
    assert.equal(commands.length,0);
    ctx.confirm=()=>true;
    await play(matches("caveLeave")[0]);
  }else{
    for(const m of [5,6,3,3,4,2]){
      if(!run("game.grotto.active"))break;
      await move(m);
    }
    assert.equal(matches("caveClaim").length,3);
    await play(matches("caveClaim")[branch==="gift"?2:0]);
    assert.equal(matches("caveClaim").length,0);
    await els.tabs.children[3].click();
    assert.match(content(),lang==="zh"?/潮窟纪事/:/Cave log/);
    assert.match(content(),lang==="zh"?/双方信任 \+3/:/Trust \+3/);
  }
  assert.deepEqual(errors,[]);
  console.log("PASS caves",lang,branch);
};
