"""One short in-game year and a real previous-build save, in a temporary test profile."""
import json,os,sys,subprocess,tempfile,time
from pathlib import Path
from contextlib import contextmanager
from urllib import request
from zipfile import ZipFile
from shore_090 import origin,root,sha

@contextmanager
def engine(exe,folder,env):
    client=request.build_opener(request.ProxyHandler({}))
    with subprocess.Popen([exe,'--test-world','--fast'],cwd=folder,env=env,
        stdout=subprocess.PIPE,creationflags=subprocess.CREATE_NO_WINDOW) as proc:
        try:
            assert any(line.strip()==('Soulwild '+origin+'/').encode() for line in proc.stdout)
            def call(action=None,**kw):
                assert proc.poll() is None
                body=json.dumps(dict(action=action,**kw)).encode() if action else None
                req=request.Request(origin+('/command' if action else '/state'),body,
                    {'Origin':origin,'Content-Type':'application/json'})
                with client.open(req,timeout=5) as res:data=json.loads(res.read())
                assert data['saved']
                if not action:assert not data['cloud']['active'] and data['cloud']['stats']['calls']==0
                return data
            yield call
            call('Quit')
            assert proc.wait(timeout=6)==0
        finally:
            if proc.poll() is None:proc.kill()

def run(exe):
    if not __debug__:raise RuntimeError('Enable assertions')
    dest=root/'target/climate'
    dest.mkdir(parents=True,exist_ok=True)
    old=root/'dist/Soulwild-0.9.0-preview.3.zip'
    assert sha(old.read_bytes())=='640a5cd99771e3180f74eebf5bbb65a2c801990a028cf228f78caf176f1361a4'
    with tempfile.TemporaryDirectory(prefix='sw-calendar-') as d:
        tmp=Path(d)
        env={k:v for k,v in os.environ.items() if k in ('SYSTEMROOT','WINDIR','PATH','SW_CANVAS')}
        env.update(SOULWILD_TEST_DIR=d,LOCALAPPDATA=d,TEMP=d,TMP=d,TOKIO_WORKER_THREADS='1',
                   UV_THREADPOOL_SIZE='1',RAYON_NUM_THREADS='1')
        previous=tmp/'Previous.exe'
        with ZipFile(old) as z:previous.write_bytes(z.read(old.stem+'/Engine.exe'))
        with engine(previous,d,env) as call:
            call('Speed',value=0)
            call('Begin',slot=1,seed=741,auto=True,difficulty=1,expeditions=True)
            call('Speed',value=8)
            for _ in range(180):
                if call()['tick']>=780:break
                time.sleep(.02)
            call('Speed',value=0)
            base=call()
            assert 'climate' not in base and 780<=base['tick']<1440
        with engine(exe,d,env) as call:
            call('Load',slot=1,backup=0)
            loaded=call()
            assert loaded['climate']['index']==1 and loaded['tick']==base['tick']
            assert loaded['voyage']==base['voyage']
            for a,b in zip(base['agents'],loaded['agents']):
                for k in ('persona','pos','path','bag','hp','energy'):assert a[k]==b[k]
            call('Load',slot=0,backup=0)
            for i,(soul,goal) in enumerate([('谨慎','赚钱'),('精明','赚钱'),('仁慈','采药')]):
                s=call()
                call('Edit',index=i,generation=s['generation'],revision=s['agents'][i]['revision'],
                     persona=dict(name=s['agents'][i]['persona']['name'],soul=soul,prompt=goal))
            start=call()
            assert start['tick']<90 and start['seed']==741 and not start['speed']
            snapshots=[];windows=[];forecasts={};actions={};plans=[]
            def sample(s):
                c=s['climate'];t=s['tick'];w=t//90
                assert not c['scripted'] and c['index']==w//8%4
                if w==len(windows):
                    if w:assert forecasts[w]==s['storm']
                    windows.append(dict(tick=t,phase=c['index'],storm=s['storm']))
                    for ahead in c['outlook']:
                        key=ahead['tick']//90
                        assert forecasts.setdefault(key,ahead['storm'])==ahead['storm']
                    if w%8==0:snapshots.append(s)
                for i,rows in enumerate(s['activities']):
                    for r in rows:
                        if r['kind'] not in ('herb','food','fish','ore'):continue
                        phase=r['tick']//720%4
                        item=(phase,i,r['kind'])
                        if r['kind']!='ore':
                            col={'food':'berries','herb':'herbs','fish':'fish'}[r['kind']]
                            assert r['change'][4 if col=='herbs' else 1]==c['cycle'][phase][col]
                        actions.setdefault(item,dict(phase=phase,agent=i,receipt=r))
                for i,a in enumerate(s['agents']):
                    if a['reason'] in ('秋果丰收，采果换钱','冬季鱼少，改采铜矿','夏季鱼群靠岸，捕鱼换钱'):
                        if all(p['reason']!=a['reason'] for p in plans):
                            plans.append(dict(agent=i,tick=t,reason=a['reason'],kind=s['sites'][a['dest']]['kind']))
            sample(start)
            call('Speed',value=3)
            for _ in range(490):
                time.sleep(.03)
                s=call();sample(s)
                if s['tick']>=2880:break
            call('Speed',value=0)
            assert len(windows)==33 and len(snapshots)==5,(s['tick'],len(windows))
            assert len(plans)==3,plans
            assert snapshots[-1]['climate']['year']==2
            assert not any(b'"climate"' in p.read_bytes() for p in tmp.glob('check*.json'))
            client=request.build_opener(request.ProxyHandler({}))
            for route,file in [('/map','map.json'),('/','index.html')]:
                with client.open(origin+route,timeout=5) as res:(tmp/file).write_bytes(res.read())
            (tmp/'samples.json').write_text(json.dumps(snapshots),encoding='utf8')
            rendered=json.loads(subprocess.check_output(['node','--v8-pool-size=1','tests/climate.cjs',tmp,dest],
                cwd=root,env=env,timeout=40))
            assert call()['speed']==0
        for name,h in rendered['images'].items():assert sha((dest/name).read_bytes())==h
        return dict(engine=sha(exe.read_bytes()),previous=sha(previous.read_bytes()),migratedTick=base['tick'],
            seed=start['seed'],verifiedWindows=len(windows)-1,windows=windows,cycle=start['climate']['cycle'],
            receipts=list(actions.values()),plans=plans,apiCalls=0,**rendered)

if __name__=='__main__':
    data=run(root/'target/package/release/soulwild.exe')
    print(json.dumps([data['migratedTick'],data['verifiedWindows'],data['plans'],len(data['receipts'])],ensure_ascii=False))
