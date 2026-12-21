"""Replay the same isolated guided checkpoint with and without a promise."""
from pathlib import Path
from urllib.error import HTTPError
import json,os,sys,subprocess,time,tempfile
from council_live import engine,root,sha,extract
if not __debug__:raise RuntimeError('Assertions required')

def await_state(call, ready):
    deadline=time.monotonic()+25
    while time.monotonic()<deadline:
        s=call()
        if ready(s['voyage']):return s
        time.sleep(.015)
    raise RuntimeError('No matching stop at '+str(s['tick']))

def reject(call,**args):
    try:call('GiveWord',**args)
    except HTTPError as e:
        assert e.code==400
        e.close()
    else:raise AssertionError('Unexpected acceptance')

def decide(call,n):
    s=call()
    v=s['voyage']
    key=dict(instance=v['id'],revision=v['revision'],choice=n)
    if not s['options'][n]['enabled']:call('Borrow',**key)
    call('Decide',command='test-'+str(v['event']),**key)

def verify(exe,old,tmp,env):
    env.update(SOULWILD_TEST_DIR=str(tmp),LOCALAPPDATA=str(tmp),TEMP=str(tmp),TMP=str(tmp))
    with engine(old,tmp,env) as call:
        call('Begin',slot=1,seed=741,difficulty=0,auto=True,expeditions=True)
        call('Speed',value=8)
        s=await_state(call,lambda v:v['event']==6)
        call('Auto',instance=s['voyage']['id'],value=False)
        s=await_state(call,lambda v:v['event']==6 and v['waiting'])
        assert not s['speed'] and 'word' not in s['voyage']
    primary=tmp/'check.slot1.json'
    checkpoint=primary.read_bytes()
    results=[]
    for target,route in [(None,1),(1,1),(2,1),(1,3)]:
        primary.write_bytes(checkpoint)
        with engine(exe,tmp,env) as call:
            call('Load',slot=1,backup=0)
            a=call()
            assert a['voyage']==s['voyage'] and a['tick']==s['tick'] and a['crossingTalk']['canSign']
            args=dict(instance=a['voyage']['id'],revision=5,courier=target or 1,generation=a['generation'])
            reject(call,**dict(args,generation=args['generation']+1))
            reject(call,**dict(args,revision=4))
            assert call()['voyage']==a['voyage']
            if target:
                call('GiveWord',**args)
                reject(call,**dict(args,generation=call()['generation'],courier=3-target))
                assert call()['voyage']['word']['courier']==target
            decide(call,1)
            b=await_state(call,lambda v:v['event']==7 and v['waiting'])
            trust=[p['trust'][0] for p in b['voyage']['people']]
            decide(call,route)
            c=await_state(call,lambda v:v['event']==8 and v['waiting'])
            result=dict(courier=target,choice=route,storm=b['voyage']['opened']+90,eta=c['voyage']['fleet']['eta'],
                        onTime=c['voyage']['fleet']['on_time'],before=trust,after=[p['trust'][0] for p in c['voyage']['people']])
            expected=trust.copy()
            if target:expected[target]+=6 if result['onTime'][target-1] else -6
            assert result['after']==expected
            if target==1 and route==1:
                decide(call,1)
                ready=await_state(call,lambda v:v['rescues'] and v['rescues'][0]['stage']=='Signal')
                guide=next(o for o in ready['rescue']['offered'] if o['agent']==0)
                assert guide['term']=='amends' and guide['enabled']
                assist=dict(instance=args['instance'],event=8)
                call('Assist',**assist,stage='Signal',choice=0,term='amends')
                await_state(call,lambda v:v['rescues'][0]['stage']=='Triage')
                call('Assist',**assist,stage='Triage',choice=1)
                c=await_state(call,lambda v:v['event']==9 and v['waiting'])
                r=c['voyage']['rescues'][0]
                assert c['crossingTalk']['mended']==r['finished'] and not r['late']
                assert c['crossingTalk']['kept'] is False and c['voyage']['people'][1]['trust'][0]==expected[1]+8
                result.update(rescue=r,restored=c['voyage']['people'][1]['trust'][0])
        with engine(exe,tmp,env) as call:
            call('Load',slot=1,backup=0)
            loaded=call()
            assert loaded['voyage']==c['voyage'] and loaded['crossingTalk']==c['crossingTalk']
        results.append(result)
        print('PASS',target,route,result['after'],flush=True)
    return dict(engine=sha(exe.read_bytes()),previous=sha(old.read_bytes()),tick=s['tick'],seed=741,
                checkpoint=sha(checkpoint),runs=results,reloaded=True,staleRejected=True)

def main():
    dest=root/'target/crossing'
    dest.mkdir(parents=True,exist_ok=True)
    binary=Path(sys.argv[1]).resolve()
    assert binary.parent==root/'target/release/deps' and binary.name.startswith('soulwild-')
    with tempfile.TemporaryDirectory(prefix='sw-dock-') as d:
        tmp=Path(d)
        env={k:v for k,v in os.environ.items() if k in ('SYSTEMROOT','WINDIR','PATH')}
        env.update(TEMP=d,TMP=d,LOCALAPPDATA=d,TOKIO_WORKER_THREADS='1',RUST_MIN_STACK='33554432',RUST_TEST_THREADS='1')
        subprocess.run([binary,'--exact','crossing::tests::four_sailings_two_promises_settle_once','--quiet'],
            cwd=d,env=dict(env,SW_CROSSING_REPORT='1'),check=True,timeout=20)
        old,exe=tmp/'Previous.exe',tmp/'Engine.exe'
        extract('0.10.0-preview.1','eb0fc416bea958061b8d6715f6fe739da67f46f2962a01c85d878023cc58bbd4',old)
        extract('0.10.0-preview.2','3c293d2aaad9af69845f3cda3880b4231cfe361ff768453ce034e440c6784eeb',exe)
        report=verify(exe,old,tmp,env)
        report['testBinary']=sha(binary.read_bytes())
        report['routes']=json.loads((tmp/'routes.json').read_bytes())
        (dest/'branches.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf8')
if __name__=='__main__':main()
