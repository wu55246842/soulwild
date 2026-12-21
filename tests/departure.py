"""Run the actual departure editor against an isolated, offline engine."""
from pathlib import Path
import os,sys,subprocess,json,tempfile
from shore_090 import root,origin,sha

def departure(exe, local=False):
    dest=root/'target/departure'
    dest.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='sw-crew-') as folder:
        env={k:v for k,v in os.environ.items() if k in ('SYSTEMROOT','WINDIR','PATH','SW_CANVAS')}
        env.update(TOKIO_WORKER_THREADS='1',UV_THREADPOOL_SIZE='1',RAYON_NUM_THREADS='1',
            TEMP=folder,TMP=folder,SOULWILD_TEST_DIR=folder,LOCALAPPDATA=folder)
        with subprocess.Popen([exe,'--test-world'],cwd=folder,env=env,
                stdout=subprocess.PIPE,creationflags=subprocess.CREATE_NO_WINDOW) as proc:
            try:
                assert any(line.strip()==('Soulwild '+origin+'/').encode() for line in proc.stdout)
                args=['--local'] if local else []
                out=subprocess.check_output(['node','--v8-pool-size=1','tests/departure.cjs',dest,*args],cwd=root,env=env,timeout=35)
                result=json.loads(out)
                assert proc.wait(timeout=5)==0
            finally:
                if proc.poll() is None:proc.kill()
        assert len(list(Path(folder).glob('*.slot*.json')))==2
        result['engine']=sha(exe.read_bytes())
        for image,digest in result['images'].items():assert sha((dest/image).read_bytes())==digest
        return result

if __name__=='__main__':
    assert __debug__
    print(json.dumps(departure(root/'target/package/release/soulwild.exe',sys.argv[1:]==['--local']),ensure_ascii=False))
