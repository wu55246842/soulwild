"""Two fixed panels of free-running crews, with an explicit comparison to preview.2."""
import os,sys,subprocess,json,tempfile,hashlib
from pathlib import Path
from collections import Counter
from statistics import median

if not __debug__:raise RuntimeError('Enable assertions')
root=Path(__file__).resolve().parents[1]
exe=Path(sys.argv[1]).resolve()
assert exe.parent==root/'target/release/deps' and exe.name.startswith('soulwild-')
out=root/'target/feelings'
out.mkdir(parents=True,exist_ok=True)
old=json.loads((root/'knowledge_base/qa/crossing-0100/matrix.json').read_bytes())['rows']
key=lambda x:(x['role'],x['difficulty'],x['seed'])
def totals(data):
    return dict(byEnding=dict(Counter(x['ending'] for x in data)),
        roles=[[sum(x['role']==i and x['ending']==e for x in data) for e in range(3)] for i in range(6)],
        medianStep=median(x['endingStep'] for x in data),maxGap=max(x['maxActionGap'] for x in data),
        minHp=min(x['minHp'] for x in data),maxNoSales=max(x['noSales'] for x in data))
def stats(data):
    return dict(**totals(data),onTime=sum(x['onTime'] for x in data),
        diverged=sum(any(x['diversions']) for x in data),diversions=sum(sum(x['diversions']) for x in data),
        split=sum(x['split'] for x in data),tense=sum(sum(x['tense']) for x in data))
with tempfile.TemporaryDirectory(prefix='sw-moods-') as d:
    work=Path(d)
    (work/'knowledge_base').mkdir()
    env={k:v for k,v in os.environ.items() if k in ('SYSTEMROOT','WINDIR','PATH')}
    env.update(TEMP=d,TMP=d,LOCALAPPDATA=d,SOULWILD_BALANCE_REPORT='1',SOULWILD_FIELD_MATRIX='1',
        RUST_MIN_STACK='33554432',RUST_TEST_THREADS='1')
    def run(name,**kw):
        subprocess.run([exe,'--exact',name,'--test-threads=1','--quiet'],env=dict(env,**kw),
            cwd=d,check=True,timeout=75)
    rows=[]
    for extra in [False,True]:
        run('balance::campaign_balance_matrix',**({'SOULWILD_EXTRA_CREWS':'1'} if extra else {}))
        data=json.loads((work/'knowledge_base/preview-expeditions.json').read_bytes())
        assert len(data)==len({key(x) for x in data})==72
        if not extra:assert set(map(key,data))==set(map(key,old))
        for x in data:
            assert len(x['history'])==24 and len(x['surveys'])==6 and len(x['rescues'])==3 and len(x['alerts'])==5
            assert x['council']['pick']==x['ending']
            if x['role'] in (1,5):assert not x['hunts']
            fields='seed role difficulty endingStep ending actions minHp hunts maxActionGap noSales averageStock diversions tense'
            c=x['council']
            rows.append(dict({k:x[k] for k in fields.split()},split=c['split'],onTime=sum(s[3] for s in x['surveys']),
                available=c['available'],votes=[v['choice'] for v in c['voices']],guideScores=c['voices'][0]['scores'],
                grounds=[r['kind'] for r in c['voices'][0]['reasons']]))
    assert len(set(map(key,rows)))==144
    run('council::tests::split_last_expedition',SOULWILD_COUNCIL_REPORT='1')
    (out/'pair.json').write_bytes((work/'council-pair.json').read_bytes())
    oldEnd={key(x):x['ending'] for x in old}
    report=dict(testBinary=hashlib.sha256(exe.read_bytes()).hexdigest(),stepsPerRun=10000,
        baseline=totals(old),original=stats(rows[:72]),additional=stats(rows[72:]),all=stats(rows),
        changed=sum(oldEnd[key(x)]!=x['ending'] for x in rows[:72]))
    print(report)
    (out/'matrix.json').write_text(json.dumps(dict(report,rows=rows),indent=2)+'\n',encoding='utf8')
    assert all(sum(v>0 for v in role)>1 for role in report['all']['roles'])

