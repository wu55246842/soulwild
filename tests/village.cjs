const assert=require("node:assert/strict");
module.exports=async function village({lang,branch,els,run,commands,errors,ctx,frames}){
  const flat=e=>[e,...(e.children||[]).flatMap(flat)];
  const matches=name=>flat(els.paper).filter(e=>e.className===name);
  const read=()=>{
    const s=flat(els.paper).map(e=>e.textContent).join(" ");
    assert.doesNotMatch(s,/undefined|NaN|\[object Object\]/);
    if(lang==="en")assert.doesNotMatch(s,/\p{Script=Han}/u);
    assert.deepEqual(errors,[]);
    if(run("!!game.voyage.living.villages")){
      assert.match(s,lang==="zh"?/居民名册/:/Resident directory/);
      assert.equal(matches("villagePlan").length,4);
      assert.equal(matches("villagePorts")[0].children.length,5);
      assert.equal(matches("settlerList")[0].children.length,run("game.voyage.living.towns[villageFocus.k].residents"));
      assert.equal(matches("villageEvent").length,run("game.voyage.living.villages.stories.length"));
    }
  };
  const confirm=async b=>{
    assert.ok(b&&!b.disabled);
    ctx.confirm=()=>false;
    await b.click();
    assert.deepEqual(commands,[]);
    ctx.confirm=()=>true;
    await Promise.all([b.click(),b.click()]);
    assert.deepEqual(commands,["Enterprise"]);
    read();
  };
  if(branch==="move"){
    run("inspectPort(1)");
    await els.villageOpen.click();
    assert.equal(run("villageFocus.k"),1);
  }else{
    await els.book.click();
    await els.tabs.children[8].click();
  }
  read();
  if(branch==="enable"){
    await confirm(matches("villageEnable")[0]);
    assert.equal(matches("villageEnable").length,0);
    return;
  }
  const before=frames();
  run("drawVillage(200,200,3,1,false,50)");
  assert.ok(frames()>before);
  if(branch==="build"){
    await confirm(matches("startVillage")[0]);
    assert.ok(matches("startVillage").every(b=>b.disabled));
    assert.equal(matches("villageProject").length,1);
  }else if(branch==="move"){
    const [i,h]=run("game.villageInfo.offers.map((a,i)=>[i,a.indexOf(0)]).find(([i,h])=>h>=0)");
    const k=run("game.voyage.living.villages.residents["+i+"].home");
    await matches("villagePorts")[0].children[k].click();
    const names=matches("settlerList")[0].children;
    const who=names.find(b=>b.textContent.startsWith(run("villagerName("+i+")")+" ·"));
    await who.click();
    assert.equal(run("villageFocus.person"),i);
    await confirm(matches("moveResident")[h>k?h-1:h]);
    assert.equal(run("game.voyage.living.villages.residents["+i+"].home"),h);
  }else{
    const friend=matches("visitFriend")[0];
    assert.ok(friend);
    const dest=run("game.voyage.living.villages.residents[villageFocus.person].friend");
    await friend.click();
    assert.equal(run("villageFocus.person"),dest);
    read();
    if(branch==="news"){
      assert.ok(matches("villageEvent").length);
      await matches("villageEvent")[0].click();
      read();
    }
  }
};
