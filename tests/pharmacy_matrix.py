"""Paired 72-campaign trial. Only the ferry automation switch differs between panels."""
from pathlib import Path
import subprocess,sys,json,tempfile,hashlib,os
from collections import Counter
if not __debug__:raise SystemExit('Enable assertions')
root=Path(__file__).resolve().parents[1]
exe=Path(sys.argv[1]).resolve()
assert exe.parent==root/'target/release/deps' and exe.name.startswith('soulwild-')
dest=root/'target/pharmacy'
dest.mkdir(parents=True,exist_ok=True)
key=lambda x:(x['seed'],x['role'],x['difficulty'])
previous=json.loads((root/'knowledge_base/qa/care-0100/matrix.json').read_bytes())['rows'][:72]
def summary(rows):
    return dict(endings=dict(Counter(x['ending'] for x in rows)),**{n:sum(r[n] for r in rows)
        for n in ('queueSteps','drySteps','onTime','shipped','received','treated','atSea')})
with tempfile.TemporaryDirectory(prefix='sw-herbs-') as d:
    work=Path(d)
    (work/'knowledge_base').mkdir()
    env={k:v for k,v in os.environ.items() if k in ('SYSTEMROOT','WINDIR','PATH')}
    env.update(TEMP=d,TMP=d,LOCALAPPDATA=d,RUST_MIN_STACK='33554432',RUST_TEST_THREADS='1')
    def run(name,**kwargs):
        subprocess.run([exe,'--exact',name,'--test-threads=1','--quiet'],cwd=d,env=dict(env,**kwargs),check=True,timeout=75)
    run('pharmacy::tests::relief_trial',SW_RELAY_REPORT='1')
    (dest/'supply.json').write_bytes((work/'supply.json').read_bytes())
    panels=[]
    for enabled in [False,True]:
        panel=[]
        run('balance::campaign_balance_matrix',SOULWILD_FIELD_MATRIX='1',SOULWILD_BALANCE_REPORT='1',
            **({'SOULWILD_HERB_FERRY':'1'} if enabled else {}))
        rows=json.loads((work/'knowledge_base/preview-expeditions.json').read_bytes())
        assert len(rows)==72 and list(map(key,rows))==list(map(key,previous))
        for r,old in zip(rows,previous):
            assert [len(r[n]) for n in ('history','rescues','surveys','alerts')]==[24,3,6,5]
            assert r['ending']==r['council']['pick']
            assert r['role'] not in (1,5) or not r['hunts']
            service=r['supply'] or {}
            assert bool(service)==enabled
            boat=service.get('boat') or {}
            assert service.get('shipped',0)==service.get('received',0)+boat.get('qty',0)
            if not enabled:
                assert all(r[n]==old[n] for n in ('ending','endingStep','hunts','consultations','rescues'))
            fields='seed role difficulty ending endingStep queueSteps drySteps minHp maxActionGap'
            panel.append(dict({k:r[k] for k in fields.split()},onTime=sum(s[3] for s in r['surveys']),
                consultations=[None if not c else [c['advice'],c['stock'],c['queue'],c['port'],c['tick']] for c in r['consultations']],
                treatment=[s[1] for s in r['rescues']],atSea=boat.get('qty',0),
                **{k:service.get(k,0) for k in ('shipped','received','treated')}))
        panels.append(panel)
    baseline,automatic=panels
    advice=lambda r:[x and x[0] for x in r['consultations']]
    changed=[i for i,(a,b) in enumerate(zip(*panels)) if advice(a)!=advice(b)]
    treatments=[i for i,(a,b) in enumerate(zip(*panels)) if a['treatment']!=b['treatment']]
    result=dict(testBinary=hashlib.sha256(exe.read_bytes()).hexdigest(),steps=10000,
        baseline=summary(baseline),automatic=summary(automatic),adviceChanged=changed,treatmentChanged=treatments)
    print(result)
    (dest/'matrix.json').write_text(json.dumps(dict(result,rows=panels),indent=2)+'\n',encoding='utf8')
    for i in changed[:3]:print(i,key(baseline[i]),baseline[i]['consultations'],automatic[i]['consultations'])
