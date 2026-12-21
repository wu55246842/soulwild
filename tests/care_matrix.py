"""Fixed seed panels. Check ending diversity on the original 72 before pooling."""
import json,os,sys,hashlib,tempfile,subprocess
from collections import Counter
from pathlib import Path
from statistics import median
if not __debug__:raise SystemExit('Enable assertions')
root=Path(__file__).resolve().parents[1]
out=root/'target/care'
out.mkdir(exist_ok=True,parents=True)
exe=Path(sys.argv[1]).resolve()
assert exe.parent==root/'target/release/deps' and exe.name.startswith('soulwild-')
key=lambda r:(r['seed'],r['difficulty'],r['role'])
prior=json.loads((root/'knowledge_base/qa/feelings-0100/matrix.json').read_bytes())['rows']
def counts(rows):
    return dict(roles=[[sum(r['role']==k and r['ending']==e for r in rows) for e in range(3)] for k in range(6)],
        endings=dict(Counter(r['ending'] for r in rows)),onTime=sum(r['onTime'] for r in rows),
        votes=dict(Counter(r['votes'][0] for r in rows if r['role']==1)),
        medianStep=median(r['endingStep'] for r in rows),maxGap=max(r['maxActionGap'] for r in rows))
rows=[]
with tempfile.TemporaryDirectory(prefix='sw-care-') as d:
    work=Path(d)/'knowledge_base'
    work.mkdir()
    env={k:v for k,v in os.environ.items() if k in ('SYSTEMROOT','WINDIR','PATH')}
    env.update(TEMP=d,TMP=d,LOCALAPPDATA=d,SOULWILD_FIELD_MATRIX='1',SOULWILD_BALANCE_REPORT='1',
        RUST_MIN_STACK='33554432',RUST_TEST_THREADS='1')
    for additional in (False,True):
        if additional:env['SOULWILD_EXTRA_CREWS']='1'
        subprocess.run([exe,'--exact','balance::campaign_balance_matrix','--test-threads=1','--quiet'],
            cwd=d,env=env,check=True,timeout=65)
        panel=json.loads((work/'preview-expeditions.json').read_bytes())
        assert len(panel)==72
        for r in panel:
            assert [len(r[k]) for k in ('history','surveys','rescues','alerts','consultations')]==[24,6,3,5,3]
            c=r['council']
            assert c['pick']==r['ending'] and (not r['hunts'] or r['role'] not in (1,5))
            for note,rescue in zip(r['consultations'],r['rescues']):
                if not note:continue
                assert note['doctor'] in ([0,1] if r['role']==1 else [1])
                assert rescue[1]==int(note['advice'] in ('empty','urgent','last','rest','recover'))
            fields='seed difficulty role ending endingStep maxActionGap minHp hunts averageStock consultations rescues'
            rows.append(dict({k:r[k] for k in fields.split()},votes=[x['choice'] for x in c['voices']],
                reasons=[a['kind'] for a in c['voices'][0]['reasons']],onTime=sum(x[3] for x in r['surveys'])))
assert len(set(map(key,rows)))==144 and list(map(key,rows))==list(map(key,prior))
report=dict(testBinary=hashlib.sha256(exe.read_bytes()).hexdigest(),steps=10000,previous=counts(prior[:72]),
            original=counts(rows[:72]),additional=counts(rows[72:]),all=counts(rows),
            advice=dict(Counter(c['advice'] for x in rows for c in x['consultations'] if c)))
print(report)
(out/'matrix.json').write_text(json.dumps(dict(report,rows=rows),indent=2)+'\n',encoding='utf8')
assert all(sum(n>0 for n in role)>1 for role in report['original']['roles'])
assert len(report['original']['votes'])>1
assert any(len({x['votes'][0] for x in rows[:72] if x['role']==1 and x['difficulty']==d})>1 for d in range(3))
