"""Offline, script-free comparison, derived only from the recorded runs."""
from pathlib import Path
from html import escape
import json, hashlib,sys
if not __debug__:raise SystemExit("Enable assertions")
root=Path(__file__).resolve().parents[1]
folder=root/'knowledge_base/qa/council-0100'
def read(n):return json.loads((folder/(n+'.json')).read_bytes())
a,m,p,r=map(read,['companions','matrix','pair','review'])
assert a['engine']==r['engine'] and a['reloaded']
for group in ('tests','ui'):
    for f,h in r[group].items():assert hashlib.sha256((root/group/f).read_bytes()).hexdigest()==h
assert not r['desktopWindow'] and not r['webview']
assert all(j['events']==24 and j['apiCalls']==0 for j in r['journeys'])
assert len(m['rows'])==72
labels=['守灯人','盟约港','再出发']
roles=['好奇探险家','仁慈医师','谨慎工匠','精明行商','勇敢守林人','谨慎渔夫']
for row in m['rows']+a['runs']+r['journeys']:
    c=row['council']
    for v in c['voices']:
        assert v['scores']==[sum(x['weight'] for x in v['reasons'] if x['path']==k) for k in range(3)]
        if v['choice'] is not None:assert c['available'][v['choice']] and v['willing'][v['choice']]
    votes=[v['choice'] for v in c['voices'] if v['choice'] is not None]
    assert c['pick']==(max(votes,key=votes.count) if votes else 2)
    if 'lang' not in row:assert c['pick']==row['ending']

def branch(key):
    d=p[key]
    c=d['council']
    q=d['mission']
    left=q['deadline']-q['arrived']
    assert all(c['available']) and (key=='direct')==(left>0)
    crew=''
    for v in c['voices']:
        marks=''.join(f'<div><span>{labels[k]}</span><meter min="0" max="10" value="{score}"></meter>{score}</div>' for k,score in enumerate(v['scores']))
        crew+=f"""<article><strong>{escape(v['name'])}</strong>　{labels[v['choice']]}{marks}</article>"""
    timing='提前' if left>=0 else '迟到'
    why='如期抵达，阿岚想继续远航。' if left>=0 else '错过潮窗，阿岚想先守好航路。'
    return f"""<section class="{key}"><h2>第 {q['arrived']} 步抵达　{timing} {abs(left)} 步</h2>
    <p>{why}小满和岩舟的意见没变。三种结局都已开放。</p><div class="cards">{crew}</div>
    <p class="result">两票通过　<strong>{labels[c['pick']]}</strong></p></section>"""
def distribution():
    html=''
    for role in range(6):
        rows=[x for x in m['rows'] if x['role']==role]
        values=[sum(x['ending']==i for x in rows) for i in range(3)]
        assert len(rows)==12 and sum(n>0 for n in values)>=2
        html+=f'<tr><th>{roles[role]}</th>'+''.join(f'<td>{n}</td>' for n in values)+'</tr>'
    return html
def friends():
    out=''
    assert len(a['runs'])==3 and a['runs'][0]['council']==a['runs'][1]['council']
    for i,s in enumerate(a['runs'][1:]):
        team=['两位仁慈同伴','换一位谨慎工匠'][i]
        votes='　·　'.join(escape(v['name'])+' / '+labels[v['choice']] for v in s['council']['voices'])
        out+=f'<article><strong>{team}</strong><p>{votes}</p>最终选择　{labels[s["ending"]]}</article>'
    return out
body="""<!doctype html><html lang="zh-CN"><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1"><title>灯下议事 · 灵野</title>
<style>
*{box-sizing:border-box}body{margin:auto;max-width:930px;padding:4vw 20px 80px;background:#0d2529;color:#e7f0df;font:16px/1.75 system-ui,sans-serif}
h1{font:700 clamp(30px,5vw,52px)/1.3 Georgia,serif;margin:.35em 0}h2{font-size:1.24em}p{color:#c0d6cb}
strong,a,h1{color:#ffda93}small{color:#8cd6cf;letter-spacing:2px}label{display:inline-block;padding:8px 18px;background:#214245;cursor:pointer;border-radius:8px}
input{position:absolute;opacity:0}input:focus-visible+label{outline:3px solid white}input:checked+label{background:#ffda93;color:#123033}
section{display:none}#a:checked~.direct,#b:checked~.detour{display:block}
.cards{display:grid;gap:10px;grid-template-columns:repeat(auto-fit,minmax(min(230px,100%),1fr))}
article{background:#1a383b;border:1px solid #315556;border-radius:10px;padding:16px}
article div{display:grid;grid-template-columns:4em 1fr 2ch;align-items:center;gap:8px}meter{width:100%}
.result{font-size:1.23em}table{width:100%;border-collapse:collapse}th,td{padding:6px 2px;border-bottom:1px solid #355254;text-align:left}
hr{border:0;border-top:1px solid #416165;margin:32px 0}a{margin-right:12px}
</style><main><small>SOULWILD　 /　 0.10.0-preview.1　 /　 S06</small>
<h1>同一趟调查，两种结局</h1>"""
body+=f"""<p>第 {p['fork']} 步，从同一份临时存档派阿岚出发。第 {p['direct']['mission']['deadline']} 步潮窗关闭。切换路线，比较三人的倾向分和自动决定。</p>
<input type="radio" name="trip" id="a" checked><label for="a">直达</label>
<input type="radio" name="trip" id="b"><label for="b">绕行取证</label>
{branch('direct')}{branch('detour')}
<p>Rust 模拟，种子 {p['seed']}，难度编号 {p['difficulty']}。调查按时给再出发加 4 分，迟到给守灯人加 4 分。个人同分先看性格，再按结局顺序。</p>
<hr><h2>换一位同伴，会改变结果吗？</h2>
<p>Windows 包内引擎，种子 741。这两局均从新档开始，Finn 都建议再出发。另用四季版第 {a['upgrade']} 步存档升级，议事结果与第一组完全一致。三份记录均已重启重读。</p>
<div class="cards">{friends()}</div>
<hr><h2>72 局自动旅程</h2><p>每种领队各跑四个种子、三档难度。另两名队员固定。{m['split']} 局三人意见各异，最终有 {m['overruled']} 局与领队意见不同。这组数据只统计离线模拟。</p>
<table><thead><tr><th>领队</th><th>守灯人</th><th>盟约港</th><th>再出发</th></tr></thead><tbody>{distribution()}</tbody></table>
<p>真人样本 0。界面回归使用模拟页面。以上为实测数据回放，未连接游戏或模型。</p>
<a href="pair.json">路线</a><a href="companions.json">同伴</a><a href="matrix.json">72 局</a><a href="review.json">双语旅程</a>
</main></html>"""
page=folder/'council.html'
if sys.argv[1:]==['--check']:assert page.read_bytes()==body.encode()
elif not sys.argv[1:]:page.write_bytes(body.encode())
else:raise SystemExit("Use --check or no arguments")
print('PASS votes, reason totals, two routes, two crews, 72 automatic and two guided journeys')
