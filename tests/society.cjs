const assert=require("node:assert/strict");
module.exports=async function society({lang,branch,els,run,commands,errors,ctx,frames}){
  const flat=e=>[e,...(e.children||[]).flatMap(flat)];
  const all=cls=>flat(els.paper).filter(e=>e.className===cls);
  const state="game.voyage.living.villages.society";
  const read=()=>{
    const s=flat(els.paper).map(e=>e.textContent).join(" ");
    assert.doesNotMatch(s,/undefined|NaN|\[object Object\]/);
    if(lang==="en")assert.doesNotMatch(s,/\p{Script=Han}/u);
    assert.deepEqual(errors,[]);
    if(run("!!"+state)&&run("tab===10"))assert.equal(all("socMetric").length,6);
    return s;
  };
  const confirm=async b=>{
    assert.ok(b&&!b.disabled,branch);
    ctx.confirm=()=>false;
    await b.click();
    assert.deepEqual(commands,[]);
    ctx.confirm=()=>true;
    await Promise.all([b.click(),b.click()]);
    assert.deepEqual(commands,["Enterprise"]);
    read();
  };
  await els.book.click();
  if(branch==="news"){
    await els.tabs.children.find(e=>e.className==="guideTab").click();
    assert.match(read(),lang==="zh"?/本航程成就/:/Voyage achievements/);
    assert.equal(all("badgeOpen").length+all("badgeWon").length,40);
    assert.ok(all("badgeWon").length>=5 && all("guideAction").length>0);
    assert.deepEqual(commands,[]);
  }
  await els.tabs.children[9].click();
  read();
  if(branch==="enable"){
    await confirm(all("socEnable")[0]);
    assert.equal(all("socEnable").length,0);
    return;
  }
  assert.equal(all("socPipeline").length,2);
  const section=async n=>{
    await all("socTabs")[0].children[n].click();
    read();
  };
  assert.equal(all("eraQuote").length,4);
  await section(5);
  assert.equal(all("eraDiplomat").length,3);
  await section(6);
  assert.equal(all("eraQuote").length,5);
  assert.equal(all("eraStance").length,3);
  if(branch==="strategy"){
    await confirm(all("eraStance")[1]);
    assert.equal(run(state+".era.quest.stance"),1);
    return;
  }
  if(branch==="news"){
    assert.ok(all("eraFighter").length>=3);
    await all("eraFighter")[0].click();read();
  }
  await section(1);
  if(branch==="wish"){
    const picker=all("lifePickers")[0].children[0].children[0];
    picker.value="7";picker.onchange();
    await confirm(all("socWish")[0]);
    assert.equal(run(state+".heroes[0].purpose"),7);
    return;
  }
  assert.equal(all("socTabs")[1].children.length,9);
  for(let n=0;n<9;n++){await all("socTabs")[1].children[n].click();read();}
  if(all("eraTalk").length){await all("eraTalk")[0].click();read();}
  await all("socLocate")[0].click();
  const before=frames();
  run("ctx.canvas.width=1024;ctx.canvas.height=720;drawIslanders(10,1024,720)");
  assert.ok(frames()>before);
  await els.book.click();
  await els.tabs.children[9].click();
  await section(2);
  if(branch==="mediate"){
    await all("findFeud")[0].click();
    await confirm(all("socMediate")[0]);
    return;
  }
  if(all("eraMemorial").length){await all("eraMemorial")[0].click();read();}
  await all("latestBirth")[0].click();
  assert.match(read(),lang==="zh"?/父母/:/Parents/);
  await all("socRelative")[0].click();
  assert.match(read(),lang==="zh"?/子女/:/Child/);
  await all("socCensus")[0].click();
  await all("seeFamily")[0].click();read();
  await section(3);
  const k=run(state+".offices.findIndex(o=>o.town)");
  assert.ok(k>=0);
  await all("socTabs")[1].children[k].click();
  read();
  if(branch==="mandate"){
    await confirm(all("socMandate").find(b=>!b.disabled));
    assert.ok(all("socMandate").every(b=>b.disabled));
    return;
  }
  await all("socLeader")[0].click();read();
  await section(4);
  if(branch!=="inherit"){
    assert.ok(all("socStory").length>0);
    await all("socStory")[0].click();
    read();
  }
};
