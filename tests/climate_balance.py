"""Capture the campaign matrix in an isolated working directory, without touching historical reports."""
import sys, subprocess, os, json, tempfile, hashlib
from pathlib import Path
from collections import Counter
from statistics import median

if not __debug__:raise SystemExit('Assertions required')
root=Path(__file__).resolve().parents[1]
exe=Path(sys.argv[1]).resolve()
council=sys.argv[2:]==['--council']
assert council or not sys.argv[2:]
assert exe.parent==root/'target/release/deps' and exe.name.startswith('soulwild-')
env={k:v for k,v in os.environ.items() if k in ('SYSTEMROOT','WINDIR','PATH')}
env.update(SOULWILD_BALANCE_REPORT='1',SOULWILD_FIELD_MATRIX='1',RUST_MIN_STACK='33554432',RUST_TEST_THREADS='1')
with tempfile.TemporaryDirectory(prefix='sw-climate-matrix-') as folder:
    work=Path(folder)
    (work/'knowledge_base').mkdir()
    subprocess.run([exe,'--exact','balance::campaign_balance_matrix','--test-threads=1','--quiet'],
        cwd=work,env=dict(env,TEMP=folder,TMP=folder,LOCALAPPDATA=folder),timeout=65,check=True)
    data=json.loads((work/'knowledge_base/preview-expeditions.json').read_bytes())
    assert len(data)==len({(a['seed'],a['role'],a['difficulty']) for a in data})==72
    assert all(len(a['history'])==24 and len(a['surveys'])==6 and len(a['rescues'])==3 and len(a['alerts'])==5 for a in data)
    fields=['seed','role','difficulty','endingStep','ending','actions','noSales','minHp','maxActionGap','averageStock','hunts']
    if council:
        fields.append('council')
        subprocess.run([exe,'--exact','council::tests::split_last_expedition','--test-threads=1','--quiet'],
            cwd=work,env=dict(env,TEMP=folder,TMP=folder,LOCALAPPDATA=folder,SOULWILD_COUNCIL_REPORT='1'),timeout=20,check=True)
        assert all(x['council']['pick']==x['ending'] for x in data)
        assert all(len({x['ending'] for x in data if x['role']==i})>1 for i in range(6))
        assert not any(x['hunts'] for x in data if x['role'] in (1,5))
    rows=[{k:r[k] for k in fields} for r in data]
    report=dict(sha256=hashlib.sha256(exe.read_bytes()).hexdigest(),mode='offline automatic full campaigns',
        stepsPerRun=10000,byEnding=dict(Counter(x['ending'] for x in data)),
        medianEndingStep=median(x['endingStep'] for x in data),
        maxActionGap=max(x['maxActionGap'] for x in data),maxNoSales=max(x['noSales'] for x in data),
        surveysOnTime=sum(s[3] for x in data for s in x['surveys']),rows=rows)
    dest=root/'target/climate/matrix.json'
    if council:
        dest=root/'target/council/matrix.json'
        dest.parent.mkdir(parents=True,exist_ok=True)
        dest.with_name('pair.json').write_bytes((work/'council-pair.json').read_bytes())
        report['split']=sum(x['council']['split'] for x in data)
        report['overruled']=sum(x['council']['voices'][0]['choice']!=x['ending'] for x in data)
    dest.parent.mkdir(parents=True,exist_ok=True)
    dest.write_text(json.dumps(report,indent=2)+'\n',encoding='utf8')
    print({k:v for k,v in report.items() if k!='rows'})
