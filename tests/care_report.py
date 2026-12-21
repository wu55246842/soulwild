"""Validate packaged-engine traces, cross-check fixed seed panels and build the offline comparison."""
from pathlib import Path
from collections import Counter
import hashlib,json,sys
from bs4 import BeautifulSoup
if not __debug__:raise RuntimeError('Enable assertions')
root=Path(__file__).resolve().parents[1]
folder=root/'knowledge_base/qa/care-0100'
def read(name):return json.loads((folder/(name+'.json')).read_bytes())
d,b,m,r=map(read,['decision','branches','matrix','review'])
assert r['engine']==d['engine']==b['engine']==d['previous']
assert b['previous']==read('../feelings-0100/review')['engine']
for k in ['ui','tests']:
    for n,h in r[k].items():assert hashlib.sha256((root/k/n).read_bytes()).hexdigest()==h,n
assert [(j['lang'],j['events'],j['apiCalls']) for j in r['journeys']]==[('zh',24,0),('en',24,0)]
for trace in (d,b):
    assert trace['reloaded'] and trace['duplicateRejected'] and len(trace['runs'])==2
    note=trace['runs'][0]['rescue']['consultation']
    for i,x in enumerate(trace['runs']):
        z=x['rescue']
        assert z['consultation']==note and z['event']==22 and z['treatment']==i and z['herbs']==1
        assert x['events']==24 and x['calls']==0 and z['hp_after']==[88,100][i]
        assert x['council']['pick']==x['ending'] and x['lang']==['zh','en'][i]
        assert x['suggested']==int(trace is b)
        for j,v in enumerate(x['council']['voices']):
            local=[a for a in v['reasons'] if a['kind']=='mobile_care']
            assert bool(local)==(trace is d and not i and j in (z['scout'],z['helper']))
            if local:assert local[0]['id']==22 and local[0]['tick']==z['finished']
assert [x['ending'] for x in d['runs']]==[2,1] and [x['ending'] for x in b['runs']]==[1,1]
rows=m['rows']
def key(x):return (x['seed'],x['role'],x['difficulty'])
old=read('../feelings-0100/matrix')['rows']
assert len(rows)==len(set(map(key,rows)))==144 and list(map(key,rows))==list(map(key,old))
for name,panel in [('original',rows[:72]),('previous',old[:72]),('additional',rows[72:]),('all',rows)]:
    assert m[name]['roles']==[[sum(x['role']==i and x['ending']==e for x in panel) for e in range(3)] for i in range(6)]
    assert m[name]['onTime']==sum(x['onTime'] for x in panel)
    assert m[name]['votes']==dict(Counter(str(x['votes'][0]) for x in panel if x['role']==1))
assert all(sum(n>0 for n in role)>1 for role in m['original']['roles'])
assert m['advice']==dict(Counter(c['advice'] for x in rows for c in x['consultations'] if c))
paths=['守灯人','盟约港','再出发']
def section(trace):
    c=trace['runs'][0]['rescue']['consultation']
    reason='轻伤且体力充足，建议包扎' if c['advice']=='mobile' else '伤员体力偏低，建议护送'
    yield f'<article><small>种子 {trace["seed"]}　/　第 {trace["tick"]} 步　/　第五岛</small><h2>{reason}</h2>'
    yield f'<p>生命 {c["hp"]}　伤员体力 {c["energy"]}　接应者体力 {c["escort_energy"]}<br>队伍药草 {c["party"]}　港口药草 {c["stock"]}　候诊 {c["queue"]}</p><div>'
    for i,x in enumerate(trace['runs']):
        z=x['rescue']
        wait=z['finished']-c['tick']
        who='诊所' if i else '队伍'
        action='护送至诊所' if i else '就地包扎'
        votes='　·　'.join(paths[v['choice']] for v in x['council']['voices'])
        yield f'<section><b>{action}</b><h2>{paths[x["ending"]]}</h2>生命 {z["hp_after"]}　用时 {wait} 步<br>{who}药草 −1<details><summary>看三人投票</summary>{votes}</details></section>'
    yield '</div></article>'
def rows_for_table():
    for i,n in enumerate(['探险者','医师','工程师','商人','游侠','渔夫']):
        yield '<tr><th>'+n+'</th>'+''.join('<td>'+' / '.join(map(str,m[key]['roles'][i]))+'</td>' for key in ['previous','original','additional'])+'</tr>'
page="""<!doctype html><html lang="zh-CN"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>岛间会诊 · 灵野</title>
<style>body{background:#0e242a;color:#f4edda;margin:auto;padding:4vw;max-width:780px;font:16px/1.65 system-ui;font-variant-numeric:tabular-nums}
small,summary,a{color:#92dcca}h1{font-size:clamp(28px,5vw,40px);margin:.4em 0}h2{font-size:1.28rem;color:#ffd38d;margin:.6em 0}
section,aside{background:#19373b;border-radius:14px;padding:1em}div{display:grid;gap:.8em;grid-template-columns:repeat(auto-fit,minmax(min(100%,275px),1fr))}
details{margin-top:.8em}summary,label{cursor:pointer}p{color:#cbdcd4}label{display:inline-block;margin:5px 8px 5px 0;padding:.5em 1em;border:1px solid #92dcca;border-radius:26px}
input{position:absolute;opacity:0}input:checked+label{color:#112f30;background:#9be2c9}input:focus-visible+label{outline:3px solid #ffd38d}
article{display:none;margin:1em 0 2em}#new:checked~article:first-of-type,#old:checked~article:last-of-type{display:block}
aside{overflow:auto}table{width:100%;white-space:nowrap}td,th{padding:.4em;text-align:right;border-bottom:1px solid #456062}
th:first-child{text-align:left}tr:nth-child(3){color:#ffd38d}a{margin-right:1em}</style>
<main><small>灵野　/　0.10.0-preview.4　/　第 22 幕</small>
<h1>就地包扎，还是送回诊所？</h1>
<p>每组从同一份会合存档出发，中文界面选包扎，英文界面选护送。随后交由旅人自动完成终章。切换两次会诊，比较伤情、时间和结局。</p>
<input type="radio" name="case" id="new" checked><label for="new">本版旅程</label>
<input type="radio" name="case" id="old"><label for="old">上版存档升级</label>
"""+''.join(section(d))+''.join(section(b))+"""
<h2>医师为什么改了主意？</h2><p>第一组的两名医师亲历了现场包扎，认为可以带着药继续远行。改为送医后，他们更看重同伴互助。第二组伤员体力不足，选择包扎也没有产生远行理由。</p>
<h2>相同队伍的自动旅程</h2><p>每格依次为守灯人 / 盟约港 / 再出发的局数。前两列使用同样的四个种子，补充组另用四个种子。</p>
<aside><table><tr><th>领队</th><th>上版 72</th><th>本版 72</th><th>补充 72</th></tr>
"""+''.join(rows_for_table())+"""
</table></aside><p>144 局中按时调查 684 / 864。当前样本没有自然触发候诊拥挤、队伍断药或只剩最后一株的建议。相关逻辑单独构造条件验证。此页使用离线引擎记录，界面操作经模拟 DOM 执行。</p>
<a href="decision.json">本版分支</a><a href="branches.json">升级分支</a><a href="matrix.json">144 局数据</a><a href="review.json">双语记录</a></main></html>
"""
dom=BeautifulSoup(page,'html.parser')
assert len(dom.select('section'))==4 and len(dom.select('tr'))==7
for a in dom.select('a'):assert (folder/a['href']).is_file()
dest=folder/'care.html'
if sys.argv[1:]==['--check']:assert dest.read_text(encoding='utf8')==page
else:
    assert not sys.argv[1:]
    dest.write_text(page,encoding='utf8')
print('PASS consultations, votes, four branches, bilingual journeys, two panels')
