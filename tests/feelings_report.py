"""Validate the archived runs and render an offline interactive comparison."""
from pathlib import Path
import json,hashlib,sys,html
from bs4 import BeautifulSoup
if not __debug__:raise RuntimeError("Enable assertions")
root=Path(__file__).resolve().parents[1]
d=root/'knowledge_base/qa/feelings-0100'
def read(name):return json.loads((d/(name+'.json')).read_bytes())
r,m,p,c,review=map(read,['rest','matrix','pair','crews','review'])
assert r['engine']==review['engine']==c['engine'] and r['testBinary']==m['testBinary']
assert r['previous']==read('../crossing-0100/review')['engine']
assert r['pausedRemaining']==18 and r['staleRejected'] and r['oldSlotMigrated'] and r['reloaded']
for folder,data in [('ui',review['ui']),('tests',review['tests']),('tests',r['tests'])]:
    for name,h in data.items():assert hashlib.sha256((root/folder/name).read_bytes()).hexdigest()==h,name
assert [(j['lang'],j['events'],j['apiCalls']) for j in review['journeys']]==[('zh',24,0),('en',24,0)]
fork=r['fork']
b,a,z=[fork[k] for k in ('start','straight','rested')]
assert a['person']==z['person']==b['person'] and b['tick']==70 and a['next']=='village' and z['next']=='ruin'
assert a['tick']==r['direct']['detour']==71 and z['state']['rested']==r['rested']['rested']==88
assert r['direct']['reason']==a['reason'] and r['rested']['reason']==z['reason']
assert a['strain']>=b['threshold']>z['strain'] and z['hp']==b['hp']
assert p['direct']['council']['pick']==2 and p['detour']['council']['pick']==0
rows=m['rows']
key=lambda x:(x['role'],x['seed'],x['difficulty'])
old=read('../crossing-0100/matrix')['rows']
assert len(rows)==len(set(map(key,rows)))==144 and set(map(key,old))==set(map(key,rows[:72]))
before={key(x):x['ending'] for x in old}
assert m['changed']==sum(before[key(x)]!=x['ending'] for x in rows[:72])
for name,group in [('baseline',old),('original',rows[:72]),('additional',rows[72:]),('all',rows)]:
    assert m[name]['roles']==[[sum(x['role']==i and x['ending']==n for x in group) for n in range(3)] for i in range(6)]
    if name!='baseline':assert sum(x['onTime'] for x in group)==m[name]['onTime']
medics=[x for x in rows if x['role']==1]
assert len(medics)==24 and all(all(x['available']) and x['votes'][0]==1 for x in medics)
assert m['original']['roles'][1]==[0,12,0] and m['all']['roles'][1]==[1,23,0]
assert sum(x['guideScores']==[0,6,4] for x in medics)==22
assert c['reloaded'] and len(c['runs'])==3
for row in c['runs']:
    assert row['people'][0]==c['runs'][0]['people'][0] and row['apiCalls']==0 and row['events']==24
    assert row['council']['voices'][0]['choice']==1 and all(row['council']['available'])
assert [row['ending'] for row in c['runs']]==[1,2,1]
def cards():
    for i,(s,title) in enumerate([(a,'直接出发'),(z,'短休 18 步')]):
        yield f'<input type="radio" id="r{i}" name="route" {"checked" if not i else ""}><label for="r{i}">{title}</label>'
    for i,s in enumerate([a,z]):
        yield f'<section id="v{i}"><small>第 {s["tick"]} 步 · 下一次规划</small><h2>{html.escape(s["reason"])}</h2>'
        for label,pre,post in [('紧张程度',b['strain'],s['strain']),('压力',b['state']['pressure'],s['state']['pressure']),
                ('安全感',b['state']['safety'],s['state']['safety']),('体力',b['energy'],s['energy']),('生命',b['hp'],s['hp'])]:
            yield f'<div>{label}<meter min="0" max="100" value="{post}"></meter><b>{pre} → {post}</b></div>'
        yield '</section>'
def table():
    for i,role in enumerate(['探险者','医师','工程师','商人','游侠','渔夫']):
        yield '<tr><th>'+role+'</th>'
        for name in ['baseline','original','additional','all']:
            yield '<td>'+' / '.join(map(str,m[name]['roles'][i]))+'</td>'
        yield '</tr>'
def crews():
    paths=['守灯人','盟约港','再出发']
    for label,x in zip(['仁慈医师与谨慎工程师','两位好奇的探险者','两位谨慎的工程师'],c['runs']):
        votes=[paths[v['choice']] for v in x['council']['voices']]
        yield f'<details><summary>{label}　·　{paths[x["ending"]]}</summary>领队与两位同伴依次投给{"、".join(votes)}。</details>'
page="""<!doctype html><html lang="zh-CN"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>阿岚要先回村吗？ · 灵野</title><style>
body{margin:0;background:#0d2530;color:#edf7ef;font:16px/1.7 system-ui;font-variant-numeric:tabular-nums}
main{margin:auto;max-width:800px;padding:5vw}small,a,summary{color:#8ce0ca}h1{font-size:clamp(27px,6vw,44px);margin:.35em 0}
h2{font-size:1.24rem;margin:1.5em 0 .55em}p{color:#c5d8db}label,summary{cursor:pointer}
section,details,article{background:#163845;border-radius:14px;padding:1em;margin:.65em 0}
section{display:none}section h2{margin-top:.4em;color:#f6cf8b}section div{display:grid;grid-template-columns:5em 1fr 5em;align-items:center;gap:.5em}
meter{width:100%;height:1.55em}b{text-align:right}input{position:absolute;opacity:0}
label{display:inline-block;padding:.5em 1em;border:1px solid #79c7bd;border-radius:20px;margin-right:.45em}
input:checked+label{background:#97ead5;color:#092834}input:focus-visible+label{outline:3px solid #ffe6a3}
#r0:checked~#v0,#r1:checked~#v1{display:block}article{overflow:auto;padding:.55em}
table{width:100%;border-collapse:collapse;white-space:nowrap;text-align:right}td,th{padding:.45em;border-bottom:1px solid #38606a}
th:first-child{text-align:left}tr:nth-child(3){color:#ffcf8c}footer{margin-top:2em}a{margin-right:1em}
</style><main><small>灵野　/　0.10.0-preview.3　/　种子 741</small>
<h1>阿岚要先回村吗？</h1><p>第 11 步和第 66 步，阿岚两次受伤。第 70 步，她的紧张程度达到 75，超过个人阈值 65。她仍想去遗迹寻宝。切换选择，比较同一存档在下次规划时的变化。</p>
"""+''.join(cards())+"""
<p>短休在第 88 步结束。第 89 步动身会消耗 1 点体力。生命没有恢复，世界时间照常流逝。此处展示逐步模拟记录，打包引擎的轮询采样可能晚几步。</p>
<h2>六种领队走向了哪些结局？</h2><p>每格依次为守灯人 / 盟约港 / 再出发的局数。前两列使用相同种子。补充组另选四个种子。最后一列只合计本版。</p>
<article><table><tr><th>领队</th><th>上版 72</th><th>本版 72</th><th>补充 72</th><th>合计 144</th></tr>
"""+''.join(table())+"""
</table></article><p>原组医师的结局从两种减至一种。两组共 24 局医师都投给盟约港，只有一次被同伴多数票改变。固定队伍的选择仍然过于集中。</p>
<h2>让同一名医师换队友</h2><p>另用打包引擎跑三局，固定种子、难度、职业栏与领队，改变两位同伴的性格和心愿。展开查看投票。</p>
"""+''.join(crews())+"""
<footer><a href="rest.json">短休记录</a><a href="matrix.json">逐局数据</a><a href="crews.json">队伍记录</a><a href="review.json">双语回归</a></footer></main></html>
"""
dom=BeautifulSoup(page,'html.parser')
assert len(dom.select('tr'))==7 and len(dom.select('meter'))==10 and len(dom.select('details'))==3
for link in dom.select('a'):assert (d/link['href']).is_file()
dest=d/'mood.html'
if sys.argv[1:]==['--check']:assert dest.read_text(encoding='utf8')==page
else:
    assert not sys.argv[1:]
    dest.write_text(page,encoding='utf8')
print('PASS two paths, 144 campaigns, three party compositions and two languages')
