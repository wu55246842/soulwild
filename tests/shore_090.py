"""Collect only a fresh temporary campaign and render with Node Canvas."""
import hashlib,json,os,subprocess,tempfile,sys,time
from pathlib import Path
from urllib import request
from zipfile import ZipFile
root=Path(__file__).resolve().parents[1]
origin='http://127.0.0.1:4388'
sha=lambda b:hashlib.sha256(b).hexdigest()
def test(exe, live=None):
    env={k:v for k,v in os.environ.items() if k in ('SYSTEMROOT','WINDIR','TEMP','TMP','PATH','SW_CANVAS')}
    env.update(TOKIO_WORKER_THREADS='1',UV_THREADPOOL_SIZE='1',RAYON_NUM_THREADS='1')
    opener=request.build_opener(request.ProxyHandler({}))
    with tempfile.TemporaryDirectory(prefix='sw-shore-') as folder:
        tmp=Path(folder)
        with subprocess.Popen([exe,'--test-world','--fast'],cwd=tmp,env=dict(env,SOULWILD_TEST_DIR=folder),
                stdout=subprocess.PIPE,creationflags=subprocess.CREATE_NO_WINDOW) as proc:
            try:
                assert any(line.strip()==('Soulwild '+origin+'/').encode() for line in proc.stdout)
                def call(endpoint,**kw):
                    assert proc.poll() is None
                    body=json.dumps(kw).encode() if kw else None
                    req=request.Request(origin+endpoint,body,{'Origin':origin,'Content-Type':'application/json'})
                    with opener.open(req,timeout=5) as res:
                        return res.read()
                assert json.loads(call('/command',action='Begin',seed=741,slot=1,auto=False,difficulty=1,expeditions=True))['saved']
                data=call('/state')
                assert json.loads(data)['tick']==0 and not json.loads(data)['cloud']['active']
                (tmp/'state.json').write_bytes(data)
                (tmp/'map.json').write_bytes(call('/map'))
                assert json.loads(call('/command',action='Begin',seed=741,slot=2,auto=True,difficulty=1,expeditions=True))['saved']
                assert json.loads(call('/command',action='Speed',value=1))['saved']
                for _ in range(150):
                    if json.loads(call('/state'))['tick']>=78: break
                    time.sleep(.025)
                assert json.loads(call('/command',action='Speed',value=0))['saved']
                moving=call('/state')
                assert json.loads(moving)['tick']>=78 and not json.loads(moving)['cloud']['stats']['calls']
                (tmp/'moving.json').write_bytes(moving)
                if live:
                    details=live(call,tmp,env)
                assert json.loads(call('/command',action='Quit'))['saved']
                assert proc.wait(timeout=5)==0
            finally:
                if proc.poll() is None:proc.kill()
        result=json.loads(subprocess.check_output(['node','--v8-pool-size=1','tests/shore_090.cjs',tmp],env=env,cwd=root,timeout=45))
        result['engine']=sha(exe.read_bytes())
        if live:result['activity']=details
        result['ui']={p.name:sha(p.read_bytes()) for p in sorted((root/'ui').glob('*'))}
        result['embedded']=all(p.read_bytes() in exe.read_bytes() for p in (root/'ui').glob('*'))
        dest=root/'target/shore-art/renders'
        dest.mkdir(parents=True,exist_ok=True)
        for name,h in result['renders'].items():
            raw=(tmp/(name+'.png')).read_bytes()
            assert sha(raw)==h
            (dest/(name+'.png')).write_bytes(raw)
        return result

if __name__=='__main__':
    if not __debug__:raise RuntimeError('enable assertions')
    exe=Path(sys.argv[1]).resolve() if len(sys.argv)>1 else root/'target/package/release/soulwild.exe'
    if exe.suffix=='.zip':
        with tempfile.TemporaryDirectory(prefix='sw-verify-') as d, ZipFile(exe) as bundle:
            program=Path(d)/'Engine.exe'
            program.write_bytes(bundle.read(exe.stem+'/Engine.exe'))
            result=test(program)
            assert result['embedded']
            result['bundle']=sha(exe.read_bytes())
    else:
        result=test(exe)
    print(json.dumps(result,indent=2))
