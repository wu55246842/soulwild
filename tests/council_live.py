"""Verify a companion majority and a previous-version upgrade with packaged engines."""
import json,os,tempfile,time
from pathlib import Path
from zipfile import ZipFile
from climate import engine,root,sha

if not __debug__:raise SystemExit('Enable assertions')
def extract(name,digest,exe):
    package=root/'dist'/('Soulwild-'+name+'.zip')
    assert sha(package.read_bytes())==digest
    with ZipFile(package) as z:
        exe.write_bytes(z.read(package.stem+'/Engine.exe'))

def sail(call):
    call('Speed',value=8)
    limit=time.monotonic()+40
    while time.monotonic()<limit:
        s=call()
        if s['voyage']['ending'] is not None:
            assert len(s['voyage']['history'])==24
            return s
        time.sleep(.12)
    raise AssertionError('Journey timeout')

def sample():
    with tempfile.TemporaryDirectory(prefix='sw-vote-') as d:
        old,exe=Path(d)/'Old.exe',Path(d)/'Engine.exe'
        env={k:v for k,v in os.environ.items() if k in ('SYSTEMROOT','WINDIR','PATH')}
        env.update(TEMP=d,TMP=d,SOULWILD_TEST_DIR=d,LOCALAPPDATA=d,TOKIO_WORKER_THREADS='1',RUST_MIN_STACK='33554432')
        extract('0.9.0-preview.4','23cf6739a117a8c6927a84be5eb3c13a0e1fbf1dbd828fdde95dddcd63c932a9',old)
        extract('0.10.0-preview.1','eb0fc416bea958061b8d6715f6fe739da67f46f2962a01c85d878023cc58bbd4',exe)
        params=dict(seed=741,difficulty=0,roles=[0,1,2],auto=True,expeditions=True,delegate_letters=True)
        crew=[dict(name=n,soul=s,prompt=p) for n,s,p in [
            ('Finn','curious explorer','explore'),('Ava','kind healer','help villagers'),
            ('Nora','kind herbalist','help villagers')]]
        with engine(old,d,env) as call:
            call('Begin',slot=1,**params,personas=crew)
            call('Speed',value=8)
            limit=time.monotonic()+12
            while time.monotonic()<limit and call()['tick']<440:time.sleep(.05)
            call('Speed',value=0)
            before=call()
            assert 440<=before['tick']<1500 and 'council' not in before
        runs=[]
        with engine(exe,d,env) as call:
            call('Load',slot=1,backup=0)
            after=call()
            assert after['voyage']==before['voyage'] and after['tick']==before['tick']
            assert after['council'] is None
            for slot in (1,2,3):
                if slot==2:
                    call('Begin',slot=2,**params,personas=crew)
                if slot==3:
                    crew[2]=dict(name='Nora',soul='cautious engineer',prompt='build beacons')
                    call('Begin',slot=3,**params,personas=crew)
                s=sail(call)
                council=s['council']
                votes=[v['choice'] for v in council['voices']]
                print(slot,s['tick'],votes,council['pick'],s['voyage']['ending'],flush=True)
                assert s['voyage']['ending']==council['pick']
                runs.append(dict(slot=slot,tick=s['tick'],council=council,ending=s['voyage']['ending'],
                                 calls=s['cloud']['stats']['calls'],personas=[a['persona'] for a in s['agents']]))
        with engine(exe,d,env) as call:
            for row in runs:
                call('Load',slot=row['slot'],backup=0)
                s=call()
                assert s['council']==row['council'] and s['voyage']['ending']==row['ending']
        return dict(engine=sha(exe.read_bytes()),previous=sha(old.read_bytes()),params=params,upgrade=after['tick'],runs=runs,reloaded=True)
if __name__=='__main__':
    report=sample()
    dest=root/'target/council/companions.json'
    dest.parent.mkdir(parents=True,exist_ok=True)
    upgraded,a,b=report['runs']
    assert upgraded['council']==a['council'] and upgraded['ending']==a['ending']
    assert a['personas'][:2]==b['personas'][:2]
    votes=[v['choice'] for v in a['council']['voices']]
    assert votes[0]!=votes[1]==votes[2]==a['ending']
    assert a['ending']!=b['ending']
    dest.write_text(json.dumps(report,indent=2,ensure_ascii=False)+'\n',encoding='utf8')
    print('PASS majority, previous engine upgrade and restart',report['upgrade'])
