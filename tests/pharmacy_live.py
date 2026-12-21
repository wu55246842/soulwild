"""Compare an unedited previous-build save after one purchase, with and without a ferry."""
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
        time.sleep(.015)
    raise AssertionError((s['tick'],s['voyage']['event']))
def reject(call,**args):
    try:call('Pharmacy',**args)
    except HTTPError as e:
        assert e.code==400
        e.close()
    else:raise AssertionError('bad order accepted')

def main():
    with tempfile.TemporaryDirectory(prefix='sw-pharmacy-') as d:
        tmp=Path(d)
        env={k:v for k,v in os.environ.items() if k in ('SYSTEMROOT','WINDIR','PATH')}
        env.update(TEMP=d,TMP=d,SOULWILD_TEST_DIR=d,LOCALAPPDATA=d,TOKIO_WORKER_THREADS='1',RUST_MIN_STACK='33554432',
                   RUST_TEST_THREADS='1',UV_THREADPOOL_SIZE='1')
        old,exe=tmp/'Previous.exe',tmp/'Engine.exe'
        extract('0.10.0-preview.4','0134c77fe298c632f6b9d34245adc5f323868e31b454bf35b0f53b197cbb026d',old)
        extract('0.10.0-preview.5','c1ab747f4a56dc0654aff43bf84445fb916539fa4e625dd7a2a5b5431681b0b6',exe)
        def click(lang,mode):
            subprocess.run(['node','--v8-pool-size=1','tests/pharmacy.cjs',lang,mode],env=env,cwd=root,check=True,timeout=20)
        with engine(old,d,env) as call:
            crew=[dict(name=n,soul=s,prompt=p) for n,s,p in [('QA','smart trader','trade'),
                ('Finn','仁慈的草药师，把村民的健康放在第一位。','采药送给村里需要帮助的人。'),
                ('Nora','谨慎的工匠，喜欢亲手修复旧建筑。','收集材料，点亮群岛的灯塔。')]]
            call('Begin',slot=1,seed=49283,difficulty=1,roles=[3,1,2],auto=True,expeditions=True,delegate_letters=True,personas=crew)
            call('Speed',value=8)
            wait(call,lambda x:x['tick']>=2910)
            call('Speed',value=0)
            s=call()
            v=s['voyage']
            cost=s['prices'][4][2]+3*int(not v['ports'][4]['route'])
            print('Before purchase',s['tick'],v['event'],v['ports'][4]['stock'][2],cost,v['ledger']['gold'],flush=True)
            call('Trade',instance=v['id'],port=4,good=2,person=s['onDuty'].index(False),order=v['supplies'],quote=cost)
            base=call()
            assert base['voyage']['ports'][4]['stock'][2]==v['ports'][4]['stock'][2]-1
            assert base['voyage']['ledger']['gold']==v['ledger']['gold']-cost
        source=tmp/'check.slot1.json'
        raw=source.read_bytes()
        assert json.loads(raw)['schema']==15
        with engine(exe,d,env) as call:
            call('Load',slot=1,backup=0)
            s=call()
            assert s['tick']==base['tick'] and s['voyage']==base['voyage'] and not s['speed']
            assert json.loads(source.read_bytes())['schema']==16 and not s['pharmacy']['automatic']
            call('Speed',value=8)
            wait(call,lambda x:x['tick']>=3240)
            call('Speed',value=0)
            fork=call()
        checkpoint=source.read_bytes()
        runs=[]
        for send in (False,True):
            source.write_bytes(checkpoint)
            with engine(exe,d,env) as call:
                call('Load',slot=1,backup=0)
                s=call()
                assert s['tick']==fork['tick'] and s['voyage']==fork['voyage'] and not s['speed']
                q=next(x for x in s['pharmacy']['offers'] if x['to']==4)
                print('Offer',s['tick'],q,flush=True)
                if send:
                    args=dict(instance=v['id'],generation=s['generation'],revision=0,day=s['pharmacy']['day'],
                              order=dict(kind='dispatch',offer=q))
                    reject(call,**dict(args,generation=s['generation']+1))
                    reject(call,**dict(args,order=dict(kind='dispatch',offer=dict(q,qty=q['qty']+1))))
                    click('zh','dispatch')
                    at=call()
                    assert at['voyage']['ledger']==s['voyage']['ledger']
                    assert at['voyage']['ports'][q['from']]['stock'][2]==q['source']-q['qty']
                    assert at['voyage']['ports'][4]['stock'][2]==q['stock']
                    reject(call,**dict(args,generation=at['generation']))
                    click('en','auto')
                    saved=call()['voyage']['harbors']['pharmacy']
                    assert saved['boat'] and not saved['automatic']
            with engine(exe,d,env) as call:
                call('Load',slot=1,backup=0)
                if send:assert call()['voyage']['harbors']['pharmacy']==saved
                end=sail(call)
                trip=end['voyage']
                r=trip['rescues'][-1]
                assert r['consultation']
                service=trip['harbors'].get('pharmacy')
                if send:
                    assert service['last']['offer']==q and service['received']==service['shipped']==q['qty']
                    assert service['last']['arrived']<r['consultation']['tick']
                    click('en','receipt')
                else:assert service is None
                runs.append(dict(send=send,step=s['tick'],offer=q,service=service,rescue=r,ending=trip['ending'],
                    events=len(trip['history']),calls=end['cloud']['stats']['calls']))
                print('Result',send,r['consultation'],r['treatment'],r['hp_after'],flush=True)
        result=dict(previous=sha(old.read_bytes()),engine=sha(exe.read_bytes()),checkpoint=sha(checkpoint),previousSave=sha(raw),seed=49283,
            difficulty=1,purchase=cost,tick=base['tick'],mode='mock-dom-real-engine',staleRejected=True,reloaded=True,runs=runs)
        out=root/'target/pharmacy/branches.json'
        out.parent.mkdir(parents=True,exist_ok=True)
        out.write_text(json.dumps(result,indent=2,ensure_ascii=False)+'\n',encoding='utf8')
        assert runs[0]['rescue']['treatment']!=runs[1]['rescue']['treatment']
if __name__=='__main__':main()
