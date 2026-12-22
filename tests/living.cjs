const assert=require("node:assert/strict");

module.exports=async function living({lang,branch,els,run,commands,errors,ctx}){
  const flat=e=>[e,...(e.children||[]).flatMap(flat)];
  const matches=name=>flat(els.paper).filter(e=>e.className===name);
  function read(){
    const s=flat(els.paper).map(e=>e.textContent).join(" ");
    assert.match(s,lang==="zh"?/五港生计/:/Livelihoods/);
    assert.doesNotMatch(s,/undefined|NaN|\[object Object\]/);
    if(lang==="en")assert.doesNotMatch(s,/\p{Script=Han}/u);
    assert.deepEqual(errors,[]);
    if(run("!!game.voyage.living")){
      assert.equal(matches("lifeCard").length,3);
      assert.equal(matches("lifeTown").length,5);
      assert.equal(matches("lifeShip").length,run("game.voyage.living.convoys.length"));
    }
    return s;
  }
  await els.book.click();
  await els.tabs.children[7].click();
  const page=read();
  if(branch==="report"){
    assert.equal(matches("lifePact").length,1);
    assert.equal(matches("lifeShare").length,0);
    return;
  }
  if(branch==="inherit"){
    assert.match(page,lang==="zh"?/上季留下/:/Last season/);
    return;
  }
  if(branch==="atsea"){
    assert.ok(matches("lifeShip").length);
    return;
  }
  if(branch!=="enable"){
    const picker=matches("lifePickers")[0].children[1].children[0];
    picker.value="1";
    picker.onchange();
    assert.ok(matches("lifeShare")[0].disabled&&matches("lifeExclusive")[0].disabled);
    picker.value="0";
    picker.onchange();
  }
  const name={enable:"lifeEnable",shared:"lifeShare",exclusive:"lifeExclusive"}[branch];
  const b=matches(name)[0];
  assert.ok(b&&!b.disabled,name);
  ctx.confirm=()=>false;
  await b.click();
  assert.deepEqual(commands,[]);
  ctx.confirm=()=>true;
  await Promise.all([b.click(),b.click()]);
  assert.deepEqual(commands,["Enterprise"]);
  read();
  assert.equal(matches(name).length,0);
  assert.equal(matches("lifePact").length,branch==="enable"?0:1);
};
