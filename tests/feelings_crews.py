"""Keep the healer, roles and island seed constant. Change the two companions' personal aims."""
from council_live import root,sha,extract,sail,engine
from pathlib import Path
import os,json,tempfile
if not __debug__:raise RuntimeError('Enable assertions')
def test():
    params=dict(seed=741,difficulty=0,roles=[1,1,2],auto=True,expeditions=True,delegate_letters=True)
    healer=('kind healer, never hunt','help villagers')
    engineer=('cautious engineer','build beacons')
    explorer=('curious explorer','explore')
    crews=[(healer,engineer),(explorer,explorer),(engineer,engineer)]
    rows=[]
    with tempfile.TemporaryDirectory(prefix='sw-healer-') as d:
        env={k:v for k,v in os.environ.items() if k in ('SYSTEMROOT','WINDIR','PATH')}
        env.update(TEMP=d,TMP=d,SOULWILD_TEST_DIR=d,LOCALAPPDATA=d,TOKIO_WORKER_THREADS='1',RUST_MIN_STACK='33554432')
        exe=Path(d)/'Engine.exe'
        extract('0.10.0-preview.3','260b892e67d641a777045766a5b0077b9d8f4e5bdef2f5ec62c436cb6a5a9de8',exe)
        with engine(exe,d,env) as call:
            for slot,others in enumerate(crews,1):
                people=[dict(name=n,soul=s,prompt=p) for n,(s,p) in zip(('Ava','Finn','Nora'),(healer,*others))]
                call('Begin',slot=slot,personas=people,**params)
                s=sail(call)
                council=s['council']
                assert s['voyage']['ending']==council['pick'] and s['agents'][0]['bag']['hunts']==0
                assert [a['persona'] for a in s['agents']]==people
                rows.append(dict(slot=slot,people=people,council=council,events=len(s['voyage']['history']),
                    ending=s['voyage']['ending'],apiCalls=s['cloud']['stats']['calls']))
                print(slot,[v['choice'] for v in council['voices']],council['pick'],flush=True)
        with engine(exe,d,env) as call:
            for row in rows:
                call('Load',slot=row['slot'],backup=0)
                s=call()
                assert s['council']==row['council'] and s['voyage']['ending']==row['ending']
        result=dict(engine=sha(exe.read_bytes()),params=params,runs=rows,reloaded=True)
        out=root/'target/feelings/crews.json'
        out.parent.mkdir(parents=True,exist_ok=True)
        out.write_text(json.dumps(result,indent=2,ensure_ascii=False)+'\n',encoding='utf8')
        assert len(set(r['ending'] for r in rows))>1
if __name__=='__main__':test()
