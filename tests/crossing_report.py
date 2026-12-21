"""Replay the recorded E07 branches without a running service."""
from pathlib import Path
import json,sys,hashlib
from bs4 import BeautifulSoup
if not __debug__:raise RuntimeError('Assertions required')
root=Path(__file__).resolve().parents[1]
folder=root/'knowledge_base/qa/crossing-0100'
read=lambda name:json.loads((folder/name).read_bytes())
data=read("branches.json")
review=read("review.json")
matrix=read("matrix.json")
previous=read("../council-0100/matrix.json")
assert matrix['sha256']==data['testBinary']
assert matrix['rows']==previous['rows'] and len(matrix['rows'])==72
assert review['engine']==data['engine'] and data['staleRejected'] and data['reloaded']
assert data['previous']==read('../council-0100/review.json')['engine']
for k in ['ui','tests']:
    for name,digest in review[k].items():
        assert hashlib.sha256((root/k/name).read_bytes()).hexdigest()==digest
assert [(j['lang'],j['events'],j['apiCalls'],j['dock']['kept']) for j in review['journeys']]==[('zh',24,0,True),('en',24,0,False)]
for j in review['journeys']:
    d=j['dock']
    for i,v in enumerate(j['council']['voices']):
        tags=[r['kind'] for r in v['reasons'] if r['kind'] in ('honored','broken','reconciled')]
        assert tags==(['honored' if d['kept'] else 'broken'] if i in (0,d['courier']) else [])
labels=['药箱先行','灯芯先行','让旅人协商','双船分运']
def impact(row):
    return "守约　+6" if row['kept'] else "失约　−6"
def render(i):
    pair=sorted((x for x in data['routes'] if x['route']==i),key=lambda r:r['courier'])
    assert [x['courier'] for x in pair]==[1,2]
    a,b=pair
    f=a['fleet']
    assert f==b['fleet'] and a['cutoff']==b['cutoff']
    tracks=''
    for n,x in enumerate(pair):
        eta=f['eta'][n]
        left=x['cutoff']-eta
        assert x['kept']==f['on_time'][n]==(left>=0)
        assert x['after']-x['before']==(6 if x['kept'] else -6)
        goods=['药箱','灯芯'][n]
        lead='提前' if left>=0 else '迟到'
        tracks+=f"""<div class="track"><b>{goods}　#{eta}</b>　{lead} {abs(left)} 步
        <div class="bar"><div style="width:{(eta-f['depart'])/1.2:.2f}%"></div></div>
        <small>如果只向这名旅人承诺</small><br><strong>{impact(x)}</strong>　信任 {x['before']} → {x['after']}</div>"""
    memo=['让药箱搭上快船。灯芯走慢船，商队绕航。','灯芯先到，药箱迟到，诊所新增三名病人。',
          '这次协商让药箱先行，送药人欠送灯芯的同伴一次人情。','用掉一艘备用渔船，两件货物都赶在风暴前抵达。'][i]
    if i==2:assert f['winner']==0 and f['yielded']
    assert a['cutoff']-f['depart']==90
    return f"""<section class="s{i}"><h2>{labels[i]}</h2><p>{memo}</p>
    <div class="ruler">出发 #{f['depart']} <span>风暴 #{a['cutoff']}</span></div>{tracks}</section>"""
assert len(data['routes'])==8
none,broken,wick,both=data['runs']
assert none['courier'] is None and none['before']==none['after']
assert none['eta']==broken['eta']==wick['eta'] and both['onTime']==[True,True]
r=broken['rescue']
assert r['helper']==0 and r['scout']==1 and not r['late'] and r['finished']>=r['reached']
assert broken['restored']==broken['after'][1]+8
controls=''.join(f'<input type="radio" id="b{i}" name="plan" {"checked" if i==1 else ""}><label for="b{i}">{title}</label>' for i,title in enumerate(labels))
body="""<!doctype html><html lang="zh-CN"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>码头之约 · 灵野</title>
<style>
*{box-sizing:border-box}body{background:#112a2e;color:#f1efe0;font:16px/1.7 system-ui,sans-serif;margin:auto;max-width:840px;padding:40px 18px 70px}
h1{font-size:clamp(28px,5vw,48px);margin:8px 0;line-height:1.28}p{color:#c4d8d3}small{color:#9bdad0}h2{font-size:1.27em;margin:0}
a,strong{color:#fbd596}a{margin-right:14px}label{cursor:pointer;display:inline-block;border:1px solid #729e94;padding:7px 14px;margin:5px 5px 5px 0;border-radius:7px}
input{opacity:0;position:absolute}input:checked+label{background:#ffdc99;color:#163537}input:focus-visible+label{outline:3px solid white}
section,article{padding:20px;margin:16px 0;border:1px solid #426360;background:#183837;border-radius:13px}section{display:none}
#b0:checked~.s0,#b1:checked~.s1,#b2:checked~.s2,#b3:checked~.s3{display:block}
.track{margin:16px 0 0}.ruler{position:relative;color:#f6dca7;font-size:.88em}.ruler span{position:absolute;left:75%;transform:translateX(-50%);white-space:nowrap}
.bar{background:#0e2429;height:14px;border-radius:5px;position:relative;margin:10px 0}.bar div{height:100%;background:#76cfc2;border-radius:5px}.track:last-child .bar div{background:#efb169}
.bar:before{content:"";position:absolute;top:-5px;bottom:-5px;left:75%;width:2px;background:white}
li{padding:5px 0}footer{font-size:.9em;color:#aed1c9}
</style><main><small>SOULWILD　/　E06 — E08　/　0.10.0-preview.2</small>
<h1>一艘快船，两份托付</h1>
<p>选一种分船方案，看看哪件货能准时到。白线标出风暴抵达的时间。两条信任记录来自分开的测试，每次只能向一人承诺。</p>"""
body+=controls+''.join(render(i) for i in range(4))
body+=f"""<article><small>WINDOWS　/　旧档第 {data['tick']} 步　/　种子 741</small>
<h2>答应送药，却把快船给了灯芯</h2>
<p>同样让灯芯先行，没有承诺时，送药人对领队的信任维持在 {none['after'][1]}。有了承诺，这段经历会改变两人的关系。</p>
<ol><li>第 {broken['storm']} 步，风暴到达。药箱仍在途中，信任 <strong>{broken['before'][1]} → {broken['after'][1]}</strong>。</li>
<li>第 {r['signal']} 步，送药人受伤求救。领队不要求额外口粮，第 {r['reached']} 步会合，比期限早 {r['deadline']-r['reached']} 步。</li>
<li>第 {r['finished']} 步，治疗结束，信任恢复到 <strong>{broken['restored']}</strong>。失约仍有记录。</li></ol>
<p>如果当时用备用船分运，送药人信任会升至 {both['after'][1]}。如果只答应送灯芯且让灯芯先行，送灯芯的旅人信任会升至 {wick['after'][2]}。</p></article>
<footer>上方八条航线记录来自 Rust 测试。下方四个分支来自游戏包内引擎。此页只读，不连接游戏或模型。<p>
<a href="branches.json">分支记录</a><a href="review.json">双语旅程</a><a href="matrix.json">72 局回归</a></p></footer></main></html>"""
doc=BeautifulSoup(body,'html.parser')
assert len(doc.select("section"))==4 and len(doc.select(".track"))==8 and not doc.select("script")
path=folder/"pier.html"
if sys.argv[1:]==['--check']:assert path.read_bytes()==body.encode()
elif not sys.argv[1:]:path.write_bytes(body.encode())
else:raise SystemExit("Use --check or no arguments")
print('PASS 8 crossings, 4 engine branches, 2 bilingual runs, 72 unchanged automatic runs')
