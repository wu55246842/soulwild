"""Offline exploration of frozen field notes. No requests or user saves."""
import base64,hashlib,json,subprocess,sys
from pathlib import Path
from html import escape
root=Path(__file__).resolve().parents[1]
base=root/'knowledge_base/qa/actors-090'
raw=(base/'review.json').read_bytes()
data=json.loads(raw)
if not __debug__:raise SystemExit('enable assertions')
assert data['bundle']=='6b1109fa57df024c101f54d31dfe4816146ac7bf7b83581e50c57e388663a713'
for key,digest in dict(data['renders'],actors=data['activity']['fixtureSheet']).items():
    assert hashlib.sha256((base/(key+'.png')).read_bytes()).hexdigest()==digest
sample=data['activity']
names=['阿岚','小满','岩舟']
labels=['金','口粮','木材','铜矿','药草','遗物','声望','生命','体力']
kinds=dict(ruin='探索遗迹',herb='采月光草',wood='伐木',village='回村休整',meal='吃干粮',tower='点亮航灯',
           food='采浆果',camp='扎营',fish='钓鱼',wolf='驱狼',ore='采矿',shortage='缺少材料')
def dot(pos):
    x,y=pos%112,pos//112
    assert 0<=pos<8960
    return (f'{(480+(x-55.5)*7)/9.6:.3f}%',f'{(280+(y-39.5)*7)/5.6:.3f}%')
def line(r):
    return '　'.join(k+f' {v:+}' for k,v in zip(labels,r['change']) if v) or '无个人收支'
def button(r,title,desc=''):
    x,y=dot(r['pos'])
    desc=desc or f"第 {r['tick']} 步 · {kinds[r['kind']]}"
    return f'''<button type="button" data-x="{x}" data-y="{y}" aria-pressed="false"><b>{escape(title)}</b><small>{escape(desc)}</small><span>{escape(line(r))}</span></button>'''
pairs=''.join(button(p['actual'],p['trait']+' · '+p['reason'],f"{p['projected']['distance']} 格 · 第 {p['actual']['tick']} 步结算") for p in sample['paired'])
crew=''.join('<section><h3>'+n+'</h3>'+''.join(button(r,n+' · '+kinds[r['kind']],f"第 {r['tick']} 步") for r in rows)+'</section>' for n,rows in zip(names,sample['records']))
style="""
*{box-sizing:border-box}body{margin:0;background:#10272b;color:#f8edd3;font:16px/1.65 system-ui,"Microsoft YaHei",sans-serif}
main{width:min(1320px,95%);margin:auto;padding:32px 0}header,footer{display:flex;flex-wrap:wrap;justify-content:space-between;gap:16px}
header{color:#99cfb8;border-bottom:1px solid #48716c;padding-bottom:14px;font-weight:700;letter-spacing:.09em;font-size:13px}
h1,h2,h3,p{margin:0 0 12px}h1{font-size:clamp(22px,3vw,36px);color:#ffda88;line-height:1.4}h2{font-size:20px}h3{font-size:17px}
p,small,footer{color:#bcd3c8}small{display:block;font-size:13px}a{color:#8fe0ca}.grid{display:grid;grid-template-columns:1.16fr 1fr;gap:26px;margin:28px 0}
aside{position:sticky;align-self:start;top:16px}figure{position:relative;margin:0;background:#205872}img{width:100%;display:block}
i{position:absolute;transform:translate(-50%,-50%);width:22px;height:22px;border:3px solid #fff8bf;box-shadow:0 0 0 2px #17302f,0 0 0 6px #ffad5355;border-radius:50%;background:#d74437a6}
output{display:block;padding:14px;background:#19383b;color:#ffda88}button{display:block;background:#1d4042;border:1px solid #39615b;border-radius:5px;padding:11px;text-align:left;font:inherit;width:100%;cursor:pointer;color:inherit;margin:0 0 8px}
button:hover{background:#285454}button:focus-visible{outline:3px solid white}button[aria-pressed=true]{background:#31524c;border-color:#ffc767}button span{display:block;font-size:14px;color:#ffe3a4}
.pair,.notes{display:grid;gap:9px;grid-template-columns:repeat(2,1fr)}.notes{grid-template-columns:repeat(3,1fr)}.notes button{font-size:14px}
hr{border:0;border-top:1px solid #48716c;margin:22px 0}footer{font-size:14px}aside p{margin:10px 0;font-size:14px}
@media(max-width:960px){.grid{display:block}aside{z-index:1;top:0;background:#10272b;max-width:520px;margin:0 auto 16px}aside p{display:none}output{padding:7px;font-size:14px}}
@media(max-width:560px){.notes{display:block}.notes section{margin-bottom:16px}.notes button{display:grid;grid-template-columns:1fr auto}.notes span{grid-column:1/-1}header{gap:4px}.grid{margin-top:12px}}
@media(max-height:630px) and (max-width:960px){aside{position:static}}
"""
script="""
const pin=document.querySelector("i"),caption=document.querySelector("output"),buttons=[...document.querySelectorAll("button")];
for(const b of buttons)b.onclick=()=>{
  for(const other of buttons)other.setAttribute("aria-pressed",String(other===b));
  pin.style.left=b.dataset.x;
  pin.style.top=b.dataset.y;
  pin.hidden=false;
  caption.textContent=[...b.children].map(el=>el.textContent).join("　");
};
buttons[0].onclick();
"""
atlas=base64.b64encode((base/'islands.png').read_bytes()).decode()
doc=f'''<!DOCTYPE html><html lang="zh-CN"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src 'self' data:; style-src 'unsafe-inline'; script-src 'unsafe-inline'; base-uri 'none'">
<title>同样想赚钱，阿岚会去哪儿？ · 旅人手记</title><style>{style}</style>
<main><header><span>SOULWILD　/　风栖群岛　 旅人手记</span><span>实测记录　·　种子 741　·　0.9.0-preview.2</span></header>
<div class="grid"><aside><figure><img src="data:image/png;base64,{atlas}" width="960" alt="五座岛屿的出发全景"><i hidden></i></figure>
<output aria-live="polite"></output><p>点击记录，圆圈会标出行动地点。底图固定在出发时，人物方块只表示出发位置。下方数字是当次个人变化。</p></aside>
<div><h1>同样想赚钱，阿岚会去哪儿？</h1>
<p>从苇风镇出发。两次使用相同的队伍、背包和目标，只改变阿岚的性格。看他第一笔生意赚了什么，又付出了什么。</p>
<div class="pair">{pairs}</div>
<p>鱼可以留作口粮，也能带到港口出售。驱狼能立刻拿到赏金，但会受伤。两次实际抵达的地点都与出发前的预览一致。</p>
<hr><h2>另一段旅程　·　第 {sample['tick']} 步</h2>
<p>这次用默认性格和心愿。每列从最近一笔往回读。试着找到岩舟交出木材和铜矿的地方，再看小满把草药带去了哪里。</p>
<div class="notes">{crew}</div></div></div>
<footer><span>离线规则运行　·　API 调用 0　·　仅展示单次实验，不代表平均收益</span>
<span><a href="actors.png">动作示例</a>　<a href="review.json">核对原始记录</a></span></footer></main>
<script>{script}</script></html>'''
assert doc.count('<button ')==17
from bs4 import BeautifulSoup
items=BeautifulSoup(doc,'html.parser').select('button')
nodes=[dict(dataset=dict(x=b['data-x'],y=b['data-y']),children=[dict(textContent=c.get_text()) for c in b.find_all()]) for b in items]
test='const mock='+json.dumps(nodes)+""";
for(const n of mock)n.setAttribute=(k,v)=>n[k]=v;
const dot={style:{}},out={};
const document={querySelector:k=>k==='i'?dot:out,querySelectorAll:()=>mock};
"""+script+"""
const assert=require('node:assert/strict');
for(const b of mock){
  b.onclick();
  assert.deepEqual(mock.filter(n=>n['aria-pressed']==='true'),[b]);
  assert.equal(dot.hidden,false);
  assert.equal(dot.style.left,b.dataset.x);
  assert.equal(dot.style.top,b.dataset.y);
  assert.ok(out.textContent.includes(b.children[2].textContent));
}
"""
subprocess.run(['node','--v8-pool-size=1'],input=test.encode(),check=True)
path=base/'notes.html'
if sys.argv[1:]==['--check']:assert path.read_text(encoding='utf8')==doc
else:
    assert not sys.argv[1:]
    path.write_text(doc,encoding='utf8')
print('PASS offline field notes: 2 decisions, 15 locations')
