"""Build a standalone viewer from the verified seasonal run, with no JavaScript."""
import base64,json,sys
from html import escape
from pathlib import Path
from hashlib import sha256
from bs4 import BeautifulSoup
d=Path(__file__).resolve().parents[1]/'knowledge_base/qa/climate-090'
if not __debug__:raise SystemExit('enable assertions')
r=json.loads((d/'review.json').read_bytes())
assert r['bundle']=='23cf6739a117a8c6927a84be5eb3c13a0e1fbf1dbd828fdde95dddcd63c932a9'
c=r['climate']
assert c['engine']==r['engine'] and c['verifiedWindows']==32
names=['春','夏','秋','冬']
colors=['#ffb7c6','#b9e37b','#ffc36b','#b1e4ff']
def url(file):
    b=(d/file).read_bytes()
    assert sha256(b).hexdigest()==c['images'][file]
    return 'data:image/png;base64,'+base64.b64encode(b).decode()
def clock(t):
    return f'{(t//15+7)%24:02}:{(t%15)*4:02}'
def weather(row):
    return ('雪' if row['phase']==3 else '雨') if row['storm'] else '晴'
def action(a):
    role=['谨慎行商','精明行商','采药人'][a['agent']]
    x=a['receipt']
    item={'food':'采果','fish':'捕鱼','ore':'采矿','herb':'采药'}[x['kind']]
    diff='　'.join(k+f'{v:+}' for k,v in zip(['金','口粮','木材','铜矿','药草','遗物','声望','生命','体力'],x['change']) if v)
    return f'<tr><td>#{x["tick"]}</td><td>{role} · {item}</td><td>{diff}</td></tr>'
controls=[];tabs=[];panes=[];rules=[]
for i,q in enumerate(c['cycle']):
    assert i==q['index']
    controls.append(f'<input type="radio" name="time" id="phase{i}" '+('checked' if not i else '')+'>')
    tabs.append(f'<label for="phase{i}">{names[i]}季</label>')
    rules.append(f'#phase{i}:checked~article.p{i}{{display:grid}}#phase{i}:checked~nav label:nth-child({i+1}){{background:{colors[i]};color:#153437}}#phase{i}:focus-visible~nav label:nth-child({i+1}){{outline:3px solid white}}')
    windows=c['windows'][8*i:8*i+8]
    assert len(windows)==8
    wet=sum(row['storm'] for row in windows)
    cells=''.join(f'<div class="{"wet" if row["storm"] else ""}"><b>{weather(row)}</b><small>{clock((i*8+j)*90)}</small></div>' for j,row in enumerate(windows))
    rows=''.join(action(a) for a in sorted(c['receipts'],key=lambda a:a['receipt']['tick']) if a['phase']==i and a['receipt']['tick']<2880)
    plan=next((p['reason'] for p in c['plans'] if i*720<=p['tick']<(i+1)*720),'春季开局，两位行商分别寻找鱼群和铜矿。')
    snap=c['captures'][i]
    panes.append(f"""<article class="p{i}" style="--accent:{colors[i]}">
    <div><h2>{names[i]}季　·　{escape(plan)}</h2>
    <img width="640" height="360" alt="{names[i]}季苇风镇实测地图" src="{url(f'live-{i}.png')}">
    <small>固定镜头　·　第 {snap['tick']} 步　·　{clock(snap['tick'])}　·　{weather(dict(phase=i,storm=snap['storm']))}</small>
    <h3>实测天气　{wet} / 8 个时段有风浪</h3>
    <div class="weather">{cells}</div>
    <small>从第一天 07:00 起，每格六小时。上方为本次运行的结果，和长期概率会有差异。</small></div>
    <div><h3>本季规则</h3>
    <div class="yields"><span>浆果<b>{q['berries']}</b></span><span>鱼<b>{q['fish']}</b></span><span>月光草<b>{q['herbs']}</b></span><span>风浪<b>{q['storm_percent']}%</b></span></div>
    <p>前三项为单次收获。剧情旅程中，苇风镇每日产粮 {q['grain']} 份，另算捕捞、运输与消耗。</p>
    <h3>旅人的行动记录</h3>
    <table><thead><tr><th>步数</th><th>行动</th><th>个人净变化</th></tr></thead><tbody>{rows}</tbody></table>
    <p>每名旅人每种采集活动只列出本季首次采样的一笔。行走、用餐与交易另计。</p></div></article>""")
css="""
*{box-sizing:border-box}body{background:#0c2226;color:#f3eed8;font:16px/1.6 system-ui,"Microsoft YaHei",sans-serif;margin:0}
main{width:min(1240px,94vw);margin:auto;padding:28px 0}header,footer{display:flex;justify-content:space-between;flex-wrap:wrap;gap:12px;color:#a4c7bd;font-size:14px}
header{border-bottom:1px solid #416660;padding-bottom:12px;letter-spacing:.08em}h1{font-size:clamp(24px,4vw,39px);margin:22px 0 0}
h2,h3{font-size:18px;margin:0 0 12px;color:var(--accent)}h3{margin-top:14px}
p,small{color:#bad1c9;margin:6px 0 18px}a{color:#b6ebd6}input{position:absolute;opacity:0;width:1px;height:1px}
nav,.yields,.weather{display:grid;grid-template-columns:repeat(4,1fr);gap:8px}
nav{margin-bottom:18px}label,.weather div,.yields span{text-align:center;background:#214644;padding:10px 4px;border-radius:7px}
label{cursor:pointer;font-weight:700}label:hover{background:#305853}
article{display:none;grid-template-columns:1.1fr 1fr;align-items:start;gap:26px;padding:20px;background:#143136;border-radius:12px}
article>div{min-width:0}img{width:100%;height:auto;image-rendering:pixelated;border-radius:6px;display:block}
.weather{grid-template-columns:repeat(8,1fr);margin-bottom:6px}.weather .wet{background:#375579;color:#ecf2ff}.wet small{color:#dfebff}
.weather b,.yields b{display:block}.yields b{font-size:24px;color:var(--accent)}.yields{margin-bottom:14px}
table{border-collapse:collapse;width:100%;font-size:14px}td,th{text-align:left;border-bottom:1px solid #355650;padding:10px 6px}td:first-child{color:#9dc9bc}td:last-child{color:#f2d393}
footer{margin-top:18px}
@media(max-width:930px){article{grid-template-columns:1fr;gap:6px;padding:14px}}
@media(max-width:560px){.weather{grid-template-columns:repeat(4,1fr)}td,th{padding:8px 2px;font-size:13px}}
"""
doc=f"""<!doctype html><html lang="zh-CN"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src data:; style-src 'unsafe-inline'; base-uri 'none'">
<title>风栖群岛的一年 · 四季观测</title><style>{css}{''.join(rules)}</style>
<main><header><b>SOULWILD　/　风栖群岛</b><span>0.9.0-preview.4　 ·　种子 741　 ·　离线沙盒</span></header>
<h1>风栖群岛的一年</h1><p>点选季节，看看两名想赚钱的旅人和一名采药人做了什么。观察期共八个游戏日。</p>
{''.join(controls)}<nav>{''.join(tabs)}</nav>{''.join(panes)}
<footer><span>实际引擎快照　·　模拟界面绘图　·　模型调用 0 次</span><span><a href="year.png">同一场景四季对照</a>　<a href="review.json">原始结果</a></span></footer></main></html>"""
soup=BeautifulSoup(doc,'html.parser')
assert not soup.select('script') and len(soup.select('input:checked'))==1
for i in range(4):
    assert soup.select_one(f'label[for=phase{i}]') and len(soup.select(f'.p{i} .weather div'))==8
    assert soup.select(f'.p{i} tbody tr')
out=d/'calendar.html'
if sys.argv[1:]==['--check']:assert out.read_text(encoding='utf8')==doc
else:
    assert not sys.argv[1:]
    out.write_text(doc,encoding='utf8')
print('PASS four seasons, 32 windows,',len(soup.select('tbody tr')),'sampled receipts')
