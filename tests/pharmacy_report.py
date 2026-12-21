"""Cross-check the archived experiments, then render the paired trial offline."""
import json,sys,hashlib
from pathlib import Path
from bs4 import BeautifulSoup
if not __debug__:raise RuntimeError('Enable assertions')
root=Path(__file__).resolve().parents[1]
d=root/'knowledge_base/qa/pharmacy-0100'
def read(n):return json.loads((d/(n+'.json')).read_bytes())
m,b,r,s=map(read,['matrix','branches','review','supply'])
assert b['engine']==r['engine'] and b['previous']==read('../care-0100/review')['engine']
assert b['staleRejected'] and b['reloaded'] and r['desktopEngine']
assert [(x['lang'],x['events'],x['apiCalls']) for x in r['journeys']]==[('zh',24,0),('en',24,0)]
for group in ['ui','tests']:
    for n,h in r[group].items():assert hashlib.sha256((root/group/n).read_bytes()).hexdigest()==h,n
off,on=m['rows']
key=lambda x:(x['seed'],x['difficulty'],x['role'])
assert len(off)==len(on)==len(set(map(key,off)))==72 and list(map(key,off))==list(map(key,on))
for label,rows in [('baseline',off),('automatic',on)]:
    for k in ['queueSteps','drySteps','shipped','received','atSea','treated','onTime']:
        assert sum(x[k] for x in rows)==m[label][k]
    for x in rows:assert x['shipped']==x['received']+x['atSea'] and 0<=x['treated']<=x['received']
for x,y in zip(off,on):
    assert [v and v[0] for v in x['consultations']]==[v and v[0] for v in y['consultations']]
    assert x['treatment']==y['treatment'] and x['ending']==y['ending']
assert len(s['receipts'])==2 and sum(x['offer']['qty'] for x in s['receipts'])==s['service']['received']
a,z=b['runs']
assert not a['send'] and z['send'] and a['step']==z['step'] and a['offer']==z['offer']
assert all(x['events']==24 and x['calls']==0 for x in b['runs'])
left,right=[x['rescue'] for x in b['runs']]
c,e=left['consultation'],right['consultation']
for field in ('hp','energy','escort_energy','party','tick','port','doctor','clinic','queue'):assert c[field]==e[field]
assert [c['advice'],e['advice']]==['reserve','rest']
assert (left['treatment'],right['treatment'])==(0,1)
q=z['service']['last']
assert q['offer']==a['offer'] and q['start']==a['step']<q['arrived']<c['tick']
assert e['stock']-c['stock']==q['offer']['qty']-q['treated']
def branch(x):
    r=x['rescue']
    note=r['consultation']
    title='派药船' if x['send'] else '不派船'
    dest='送医休养' if r['treatment'] else '现场包扎'
    why='体力不足，建议送医。' if x['send'] else '给村民留药，建议现场包扎。'
    return f"""<section><small>{title}　/　第 {note['tick']} 步</small><h2>{dest} · 生命 {r['hp_after']}</h2>
    <p>会诊时港口有 {note['stock']} 株药草。{why}</p>
    <div>伤员生命 <b>{note['hp']} → {r['hp_after']}</b></div>
    <div>会诊至完成 <b>{r['finished']-note['tick']} 步</b></div>
    <div>用药来源 <b>{'诊所' if x['send'] else '队伍'} −1</b></div></section>"""
def chart(label,key):
    x,y=m['baseline'][key],m['automatic'][key]
    return f"""<section><h2>{label} · 减少 {100*(x-y)/x:.1f}%</h2>
    <div>关闭 <meter value="{x}" max="{x}"></meter><b>{x:,}</b></div>
    <div>开启 <meter value="{y}" max="{x}"></meter><b>{y:,}</b></div></section>"""
page="""<!doctype html><html lang="zh-CN"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>药船抵达前后 · 灵野</title><style>
body{background:#0c222a;color:#f5f0db;font:16px/1.65 system-ui;font-variant-numeric:tabular-nums}
main{max-width:820px;margin:auto;padding:4vw}small,a{color:#91dec4}h1{font-size:clamp(26px,5vw,40px);margin:.4em 0}h2{font-size:1.2rem;color:#ffda92}p{color:#c6dcd5}
article{display:grid;gap:1em;grid-template-columns:repeat(auto-fit,minmax(min(100%,295px),1fr))}
section,details{padding:1em;background:#193943;border-radius:15px;margin:.4em 0}section h2{margin:.3em 0}section div{display:flex;align-items:center;justify-content:space-between;border-top:1px solid #385762;padding:.4em 0;gap:.8em}meter{width:40%;height:1.6em}b{min-width:4.5em;text-align:right}
summary,label{cursor:pointer}label{display:inline-block;padding:.45em 1em;border:1px solid #8fdac3;border-radius:30px;margin:3px}
input{opacity:0;position:absolute}input:focus-visible+label{outline:3px solid #ffda92}input:checked+label{background:#98dec8;color:#102e33}
main>section{display:none}#wait:checked~section:first-of-type,#send:checked~section:last-of-type{display:block}
a{margin-right:1em}footer{margin-top:1.5em}
</style><main><small>灵野　/　五港药船　/　0.10.0-preview.5</small>
<h1>六株药草，能改变谁的选择？</h1>
"""+f"""<p>种子 {b['seed']} · 季风难度。商人领队花 {b['purchase']} 金买过一株药草。第 {a['step']} 步，琥珀村的药草用完，还有一人候诊。用同一份存档试两条路线。</p>
<input id="wait" type="radio" name="route" checked><label for="wait">不派船</label>
<input id="send" type="radio" name="route"><label for="send">松针湾送 6 株</label>
"""+branch(a)+branch(z)+f"""
<details open><summary>查看第 {q['arrived']} 步的到港回执</summary>
<p>松针湾发出 6 株，库存 60 → 54。航行 {q['arrived']-q['start']} 步后，琥珀村用掉 1 株照护候诊村民，5 株入库。其他来源又补充了 2 株。两组会诊时，伤员体力都是 {c['energy']}，队伍都有 {c['party']} 株药草。两条路线最终都选了守灯人。</p></details>
<h2>自动派船能减少多少等待？</h2><p>另一项试验使用 72 组相同的种子、难度和领队。各跑两次，每次一万步，只改变自动派船开关。断药按库存为零的港口数逐步累加，候诊按各港人数逐步累加。</p>
<article>"""+chart('断药港口步数','drySteps')+chart('候诊人次步数','queueSteps')+"""</article>
<p>自动派船组共运送 783 株，当场照护 31 人。这组试验没有改变会诊建议或结局。上方的手动分支另外使用了集市交易。所有结果来自离线模拟，界面操作使用模拟 DOM。</p>
<footer><a href="branches.json">同档分支</a><a href="matrix.json">逐局数据</a><a href="supply.json">价格记录</a><a href="review.json">双语测试</a></footer></main></html>
"""
dom=BeautifulSoup(page,'html.parser')
assert len(dom.select('main > section'))==2 and len(dom.select('meter'))==4
for link in dom.select('a'):assert (d/link['href']).is_file()
out=d/'ferry.html'
if sys.argv[1:]==['--check']:assert out.read_text(encoding='utf8')==page
else:
    assert not sys.argv[1:]
    out.write_text(page,encoding='utf8')
print('PASS supply, 72 matched pairs, real rescue fork, both languages')
