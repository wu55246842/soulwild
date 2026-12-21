"""Upgrade an unedited E22 rescue checkpoint and play both decisions through the UI."""
from council_live import root,sha,extract,engine,sail
from urllib.error import HTTPError
from pathlib import Path
import json,time,os,tempfile,subprocess
if not __debug__:raise RuntimeError('Enable assertions')

def wait(call,ready):
    limit=time.monotonic()+45
    while time.monotonic()<limit:
        s=call()
        if ready(s):return s
        time.sleep(.018)
    raise AssertionError((s['tick'],s['voyage']['event']))

def play(upgrade):
    with tempfile.TemporaryDirectory(prefix='sw-care-fork-') as d:
        tmp=Path(d)
        env={k:v for k,v in os.environ.items() if k in ('SYSTEMROOT','WINDIR','PATH')}
        env.update(TEMP=d,TMP=d,SOULWILD_TEST_DIR=d,LOCALAPPDATA=d,TOKIO_WORKER_THREADS='1',RUST_MIN_STACK='33554432',
                   RUST_TEST_THREADS='1',UV_THREADPOOL_SIZE='1')
        old,exe=tmp/'Previous.exe',tmp/'Engine.exe'
        extract('0.10.0-preview.3','260b892e67d641a777045766a5b0077b9d8f4e5bdef2f5ec62c436cb6a5a9de8',old)
        extract('0.10.0-preview.4','0134c77fe298c632f6b9d34245adc5f323868e31b454bf35b0f53b197cbb026d',exe)
        start=old if upgrade else exe
        seed,difficulty=(741,0) if upgrade else (49283,1)
        crew=[dict(name=n,soul='kind healer, never hunt',prompt='help villagers') for n in ('Ava','Finn','Nora')]
        if not upgrade:
            crew[1]=dict(name='Finn',soul='仁慈的草药师，把村民的健康放在第一位。',prompt='采药送给村里需要帮助的人。')
            crew[2]=dict(name='Nora',soul='谨慎的工匠，喜欢亲手修复旧建筑。',prompt='收集材料，点亮群岛的灯塔。')
        with engine(start,d,env) as call:
            call('Begin',slot=1,seed=seed,difficulty=difficulty,roles=[1,1,2],auto=True,expeditions=True,
                 delegate_letters=True,personas=crew)
            call('Speed',value=8)
            s=wait(call,lambda x:len(x['voyage']['rescues'])==3)
            instance=s['voyage']['id']
            call('Auto',instance=instance,value=False)
            s=wait(call,lambda x:x['rescue'] and x['voyage']['rescues'][-1]['stage'] in ('Signal','Triage'))
            if s['voyage']['rescues'][-1]['stage']=='Signal':
                helper=next(x for x in s['rescue']['offered'] if x['enabled'] and x['agent']==1)
                call('Assist',instance=instance,event=22,stage='Signal',choice=helper['agent'],term=helper['term'])
            base=wait(call,lambda x:not x['speed'] and x['voyage']['rescues'][-1]['stage']=='Triage')
            assert ('consultation' not in base['rescue'])==upgrade and base['rescue']['medicine']
        source=tmp/'check.slot1.json'
        raw=source.read_bytes()
        runs=[]
        for choice,lang in enumerate(('zh','en')):
            source.write_bytes(raw)
            with engine(exe,d,env) as call:
                call('Load',slot=1,backup=0)
                s=call()
                assert s['tick']==base['tick'] and s['voyage']==base['voyage'] and not s['speed']
                info=s['rescue']
                assert info['consultation'] and info['consultation']['party']==s['voyage']['ledger']['herb']
                subprocess.run(['node','--v8-pool-size=1','tests/care.cjs',lang,str(choice)],
                    env=env,cwd=root,check=True,timeout=15)
                try:call('Assist',instance=instance,event=22,stage='Triage',choice=choice)
                except HTTPError as e:
                    assert e.code==400
                    e.close()
                else:raise AssertionError('duplicate treatment')
                done=wait(call,lambda x:x['voyage']['rescues'][-1]['stage']=='Done')
                rescue=done['voyage']['rescues'][-1]
                assert rescue['consultation']==info['consultation'] and rescue['treatment']==choice
                if choice==0:
                    assert rescue['herbs']==1 and rescue['hp_after']==max(rescue['consultation']['hp'],65 if rescue['late'] else 88)
                else:
                    assert rescue['port']==info['port']
                    if rescue['herbs']:assert rescue['hp_after']==100
                call('Auto',instance=instance,value=True)
                end=sail(call)
                assert end['council']['pick']==end['voyage']['ending']
                row=dict(lang=lang,suggested=info['suggested'],rescue=rescue,council=end['council'],ending=end['voyage']['ending'],
                    events=len(end['voyage']['history']),calls=end['cloud']['stats']['calls'])
            with engine(exe,d,env) as call:
                call('Load',slot=1,backup=0)
                again=call()
                assert again['council']==row['council'] and again['voyage']['rescues'][-1]==rescue
            print('PASS',lang,choice,rescue['hp_after'],rescue['finished'],row['ending'],flush=True)
            runs.append(row)
        assert runs[0]['rescue']['consultation']==runs[1]['rescue']['consultation']
        result=dict(previous=sha(start.read_bytes()),engine=sha(exe.read_bytes()),checkpoint=sha(raw),
            seed=seed,difficulty=difficulty,tick=base['tick'],mode='mock-dom-real-engine',duplicateRejected=True,reloaded=True,runs=runs)
        out=root/'target/care'/('branches.json' if upgrade else 'decision.json')
        out.parent.mkdir(parents=True,exist_ok=True)
        out.write_text(json.dumps(result,indent=2,ensure_ascii=False)+'\n',encoding='utf8')
if __name__=='__main__':
    play(False)
    play(True)
