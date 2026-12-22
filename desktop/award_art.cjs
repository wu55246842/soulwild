// Original 16-grid emblems. Render at 64 px for the platform review kit.
const fs=require("node:fs"),path=require("node:path");
const {createCanvas}=require(process.env.SW_CANVAS||"../target/shore-art/node_modules/@napi-rs/canvas");
const dir=path.resolve(process.argv[2]||"target/award-art");
fs.mkdirSync(dir,{recursive:true});
const sprites={
  FIRST_CHOICE:[".....y.....","....yyy....","..yy.wwwy..",".ywwwrwwwy.","ywwwrrwwwby","ywwrrrrrwby","ywwwggwwbby",".ywwgwbbby.","..yybbbyy..","....yyy....",".....y....."],
  LANDFALL:[".....rrr...",".....s.....","....wsw....","...wwsww...","..wwwswww..",".wwwwswwwb.","....ys.....","ryyyyyyyyyr",".rsssssssr.","..bbbbbbb..","ggggg.ggggg"],
  TWELVE:["....yyy....",".rr.ywy.gg.",".wr.www.gw.","www..w..www",".w..rrr..w.","rrryrrryggg","yryyrrryygy",".r.yrrry.g.","...bbybb...","...ss.ss...","..bbb.bbb.."],
  NEW_LIFE:["...........","..gg.......",".gwwg..ggg.",".ggggg.gwwg","..ggggggggg",".....gggg..",".....g.....","....yyy....","...ywwwy...","...ywwry...","....yyy...."],
  TRADE_WINDS:[".....gggg..","...gg....g.","........gg.",".yyyyyyyyy.","ywwyywyywwy","rsssyyssssr","ryyyyyyyyyr","rssywwysssr","rssyyyysssr","rsssssssssr","ryyyyyyyyyr"],
  FIVE_TOWNS:[".....rrr...",".....y.....","....ryr....","...ryyyr...","..ryyyyyr..",".g.wwwsw.g.","gggwswswggg","wwwwwwwwwww","wswwssswwsw","wwwrsssrwww","yyyyyyyyyyy"],
  DELVER:[".....ww..yy","....www.ywy","...wwwwyyy.","..wwwwryy..","....wryyr..","....ryyrww.","...ryyr..ww","..ryyr....w",".ryyr......","ryyr.......","yr........."],
  FIVE_CROWNS:[".....w.....","..w..y..w..","w.y.ywy.y.w","y.wyywyyw.y","yywyyyyywyy","yyyyrwryyyy",".yyyrwryyy.",".yyyyyyyyy.",".rsssssssr.",".ywywywywy.","..rrrrrrr.."],
  LONG_TIDE:["yyyyyyyyyyy",".rsssssssr.",".bwwwwwwwb.","..bryyyrb..","...bryrb...","....bwb....","...bwywb...","..bwwywwb..",".bwwyyywwb.",".ryyyyyyyr.","yyyyyyyyyyy"]
};
const canvas=createCanvas(9*80,160),sheet=canvas.getContext("2d");
const pal={y:"#ffc85e",s:"#98583d",b:"#437393",w:"#fff6ca",r:"#e9614d",g:"#43cda1"};
function color(hex,off){
  if(!off)return hex;
  const [r,g,b]=hex.slice(1).match(/../g).map(s=>parseInt(s,16));
  const l=Math.round((r*.26+g*.62+b*.12)*.65);
  return "rgb("+[l,l+10,l+16].join(",")+")";
}
sheet.fillStyle="#0c212b";sheet.fillRect(0,0,720,160);
for(const [n,[id,rows]] of Object.entries(sprites).entries())for(const off of [0,1]){
  const pic=createCanvas(64,64),c=pic.getContext("2d");
  function box(x,y,w,h,col){c.fillStyle=color(col,off);c.fillRect(x,y,w,h)}
  box(0,0,64,64,"#0a1927");
  for(const [pad,col] of [[2,"#874c3d"],[3,"#ffce76"],[5,"#142638"],[7,"#245263"]]){
    box(pad+4,pad,56-2*pad,64-2*pad,col);
    box(pad,pad+4,64-2*pad,56-2*pad,col);
  }
  box(7,32,50,21,"#143a4d");
  for(const x of [4,56])for(const y of [4,56])box(x,y,4,4,"#fff6ca");
  for(const shade of [true,false])rows.forEach((line,j)=>[...line].forEach((ch,i)=>{
    if(ch===".")return;
    if(!pal[ch]||line.length!==11)throw new Error(id);
    if(shade)box(9+i*4,10+j*4,6,7,"#091e2d");
    else box(10+i*4,9+j*4,4,4,pal[ch]);
  }));
  sheet.drawImage(pic,8+80*n,8+80*off);
  fs.writeFileSync(path.join(dir,id+(off?"_locked":"")+".png"),pic.toBuffer("image/png"));
}
fs.writeFileSync(path.join(dir,"catalog.png"),canvas.toBuffer("image/png"));
