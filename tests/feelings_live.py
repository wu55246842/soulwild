"""Replay a naturally generated fork through the shipped engine and real JS handlers."""
from pathlib import Path
from urllib.error import HTTPError
import json,os,sys,subprocess,time,tempfile
from council_live import engine,root,sha,extract
if not __debug__:raise RuntimeError('Enable assertions')

def reject(call,**args):
    try:call('Rest',**args)
    except HTTPError as e:
        assert e.code==400
        e.close()
    else:raise AssertionError('Stale or repeated break accepted')

def run():
    binary=Path(sys.argv[1]).resolve()
    assert binary.parent==root/'target/release/deps' and binary.name.startswith('soulwild-')
    dst=root/'target/feelings'
    dst.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='sw-rest-') as d:
        tmp=Path(d)
        env={k:v for k,v in os.environ.items() if k in ('SYSTEMROOT','WINDIR','PATH')}
        env.update(TEMP=d,TMP=d,LOCALAPPDATA=d,SOULWILD_TEST_DIR=d,TOKIO_WORKER_THREADS='1',
                   RUST_MIN_STACK='33554432',RUST_TEST_THREADS='1',UV_THREADPOOL_SIZE='1')
        subprocess.run([binary,'--exact','feelings::tests::organic_fork_after_damage','--quiet'],
            cwd=d,env=dict(env,SW_FEELINGS_REPORT='1'),check=True,timeout=20)
        fork=json.loads((tmp/'feelings.json').read_bytes())
        initial=json.loads((tmp/'fork.json').read_bytes())
        old,exe=tmp/'Previous.exe',tmp/'Engine.exe'
        extract('0.10.0-preview.2','3c293d2aaad9af69845f3cda3880b4231cfe361ff768453ce034e440c6784eeb',old)
        extract('0.10.0-preview.3','260b892e67d641a777045766a5b0077b9d8f4e5bdef2f5ec62c436cb6a5a9de8',exe)
        with engine(old,tmp,env) as call:
            call('Begin',slot=1,seed=741,auto=False,difficulty=0,expeditions=True)
            call('Speed',value=0)
            original=call()
            assert all('feelings' not in a for a in original['agents'])
        initial['speed']=0
        raw=json.dumps(initial,ensure_ascii=False).encode()
        (tmp/'check.slot2.json').write_bytes(raw)
        (tmp/'check.slot3.json').write_bytes(raw)
        def click(mode):
            subprocess.run(['node','--v8-pool-size=1','tests/feelings.cjs',mode],
                env=env,cwd=root,check=True,timeout=15)
        def advance(call,rested):
            call('Speed',value=1)
            limit=time.monotonic()+7
            expected=fork['rested' if rested else 'straight']
            while time.monotonic()<limit:
                s=call()
                if s['tick']>=expected['tick']:break
                time.sleep(.005)
            call('Speed',value=0)
            a=s['agents'][0]
            f=a['feelings']
            assert a['persona']==originalPersona
            assert s['tick']>=expected['tick'] and f['detour']==expected['state']['detour']
            assert f['rested']==expected['state']['rested'] and not f['remaining']
            assert a['reason']==expected['reason'],(a['reason'],expected['reason'],s['tick'])
            if rested:
                assert f['rested']==initial['tick']+18 and s['wellbeing'][0]['cooldown']>0
                assert len([r for r in f['recent'] if r['cause']=='break'])==1
                reject(call,index=0,generation=s['generation'],revision=a['revision'])
            return dict(tick=s['tick'],rested=f['rested'],detour=f['detour'],reason=a['reason'],
                cooldown=s['wellbeing'][0]['cooldown'],strain=s['wellbeing'][0]['strain'])
        with engine(exe,tmp,env) as call:
            call('Load',slot=1,backup=0)
            loaded=call()
            assert loaded['voyage']==original['voyage'] and loaded['tick']==original['tick']
            for before,after in zip(original['agents'],loaded['agents']):
                assert all(before[k]==after[k] for k in ('persona','hp','energy','bag','path','pos'))
                assert after['feelings']['pressure']==0 and after['feelings']['safety']==55
            call('Load',slot=2,backup=0)
            a=call()
            originalPersona=a['agents'][0]['persona']
            direct=advance(call,False)
            call('Load',slot=3,backup=0)
            b=call()
            assert a['agents']==b['agents'] and b['wellbeing'][0]['wary'] and not b['speed']
            rev=b['agents'][0]['revision']
            reject(call,index=0,generation=a['generation'],revision=rev)
            reject(call,index=0,generation=b['generation'],revision=rev+1)
            click('choose')
            c=call()
            assert c['tick']==b['tick'] and c['agents'][0]['revision']==rev+1
            assert c['agents'][0]['feelings']['remaining']==18 and c['agents'][1:]==b['agents'][1:]
            reject(call,index=0,generation=c['generation'],revision=rev+1)
        with engine(exe,tmp,env) as call:
            call('Load',slot=3,backup=0)
            resumed=call()
            assert resumed['agents']==c['agents'] and resumed['tick']==c['tick'] and not resumed['speed']
            click('reload')
            rested=advance(call,True)
        result=dict(engine=sha(exe.read_bytes()),previous=sha(old.read_bytes()),testBinary=sha(binary.read_bytes()),
            oldSlotMigrated=True,staleRejected=True,reloaded=True,pausedRemaining=18,
            mode='mock-dom-real-engine',checkpoint=sha(raw),direct=direct,rested=rested,fork=fork,
            tests={k:sha((root/'tests'/k).read_bytes()) for k in ['feelings.cjs','feelings_live.py','feelings_matrix.py']})
        (dst/'rest.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n',encoding='utf8')
        print('PASS',direct,rested)
if __name__=='__main__':run()
