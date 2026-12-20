// Independent planner using only the displayed map, warnings, and clock.
module.exports = function plan(t, wolf) {
  const b=t.board;
  const warn=(p,j)=>wolf ? Math.floor(p/6)===(5*j+2)%6 ||
    p%6===(j+1)%6 && (Math.floor(p/6)+j)%2===0 :
    p%6===(j+3)%6 || Math.floor(p/6)===j%6 && p%2===0;
  const drift=j=>wolf ? 0 : [1,0,-1,0][j%4];
  const phase=Array.from({length:12},(_,i)=>i).find(j=>drift(j)===t.current &&
    drift(j+1)===t.futureCurrent && Array.from({length:36},(_,p)=>p).every(p=>
      warn(p,j)===t.danger.includes(p)&&warn(p,j+1)===t.next.includes(p)));
  if(phase==null) throw Error("Unrecognized wave");
  const q=[[b.pos,b.found,b.guard,b.bonus,[]]], seen=new Set();
  for(let i=0;i<q.length;i++){
    const [p,found,guard,star,moves]=q[i];
    const k=[p,found,guard,star,moves.length].join();
    if(seen.has(k)||moves.length+b.turn>=b.limit)continue;
    seen.add(k);
    const j=phase+moves.length;
    for(let op=0;op<(guard?10:5);op++){
      let d=p+[-6,1,6,-1,0][op%5];
      if(d<0||d>=36||Math.abs(d%6-p%6)>1||b.walls.includes(d))continue;
      if(op<5&&[2,4].includes(Math.floor(d/6))){
        const h=d+drift(j);
        if(Math.floor(d/6)===Math.floor(h/6)&&!b.walls.includes(h))d=h;
      }
      if(op<5&&warn(d,j))continue;
      const target=b.targets.indexOf(d);
      const next=target===-1?found:found|(1<<target),bonus=star||d===b.star;
      const path=moves.concat(op);
      if(next===7&&d===t.exit){if(bonus)return path;continue;}
      q.push([d,next,guard&&op<5,bonus,path]);
    }
  }
  throw Error("No perfect path");
};
