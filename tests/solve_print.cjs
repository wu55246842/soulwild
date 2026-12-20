// Independent nonogram solver. Only public row/column clues go in.
const assert=require("node:assert/strict");
module.exports=({rows,columns,size:n})=>{
  const allowed=new Map();
  const runs=s=>Array.from(s.matchAll(/1+/g),m=>m[0].length).join(",");
  for(let mask=0;mask<2**n;mask++){
    const bits=mask.toString(2).padStart(n,"0");
    const key=runs(bits);
    if(!allowed.has(key))allowed.set(key,[]);
    allowed.get(key).push(bits);
  }
  const matches=lines=>lines.map(line=>allowed.get(line.join(",")));
  const prefixes=matches(columns).map(group=>new Set(group.flatMap(bits=>
    Array.from({length:n+1},(_,i)=>bits.slice(0,i)))));
  const candidates=matches(rows), solutions=[];
  function extend(grid,cols){
    if(grid.length===n){solutions.push(grid.join(""));return;}
    for(const row of candidates[grid.length]){
      const next=cols.map((s,i)=>s+row[i]);
      if(next.every((s,i)=>prefixes[i].has(s)))extend([...grid,row],next);
    }
  }
  extend([],Array(n).fill(""));
  assert.equal(solutions.length,1,"clues must give a unique picture");
  return solutions[0].split("").map(Number);
};
