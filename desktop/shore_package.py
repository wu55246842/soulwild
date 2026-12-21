"""Build the portable 0.9 map preview without changing previous artifacts."""
from pathlib import Path
import json,os,subprocess,tempfile,sys,shutil,zipfile,hashlib
from versioned_launcher import publish,inspect
from port_package import root,scan,source,engine
from inventory import sections

if not __debug__:raise RuntimeError('Assertions are required')
os.chdir(root)
os.environ.pop('OPENROUTER_API_KEY',None)
os.environ.update(CARGO_BUILD_JOBS='1',RUST_MIN_STACK='33554432',DOTNET_PROCESSOR_COUNT='1',
                  TOKIO_WORKER_THREADS='1',RUST_TEST_THREADS='1',DOTNET_CLI_TELEMETRY_OPTOUT='1')
pharmacy='--pharmacy' in sys.argv[1:]
care=pharmacy or '--care' in sys.argv[1:]
feelings=care or '--feelings' in sys.argv[1:]
crossing=feelings or '--crossing' in sys.argv[1:]
council=crossing or '--council' in sys.argv[1:]
climate=council or '--climate' in sys.argv[1:]
departure=climate or '--departure' in sys.argv[1:]
actors=departure or '--actors' in sys.argv[1:]
version='0.9.0-preview.3' if departure else '0.9.0-preview.2' if actors else '0.9.0-preview.1'
if climate:version='0.9.0-preview.4'
if council:version='0.10.0-preview.1'
if crossing:version='0.10.0-preview.2'
if feelings:version='0.10.0-preview.3'
if care:version='0.10.0-preview.4'
if pharmacy:version='0.10.0-preview.5'
title='Soulwild-'+version
dest=root/'dist'/(title+'.zip')
old=root/'dist/Soulwild-0.8.9-preview.zip'
sha=lambda data:hashlib.sha256(data).hexdigest()

def check(bundle):
    with zipfile.ZipFile(bundle) as z:
        assert z.testzip() is None and len(z.namelist())==6
        manifest=json.loads(z.read(title+'/manifest.json'))
        assert manifest['source']==source() and manifest['version']==version
        assert set(manifest['files'])=={'Engine.exe','Soulwild.exe','LICENSE.txt','ThirdParty.txt','PLAY.txt'}
        for file,digest in manifest['files'].items():
            data=z.read(title+'/'+file)
            assert sha(data)==digest
            scan(data)
            if file=='Engine.exe':
                assert all(p.read_bytes() in data for p in (root/'ui').glob('*'))
            if file=='ThirdParty.txt':
                assert len(sections(data.decode().replace('\r\n','\n').replace('\r','\n')))==133
    print('PASS',sha(bundle.read_bytes()),manifest['files']['Engine.exe'])

def build():
    assert not dest.exists()
    assert sha(old.read_bytes())=='c048e71e6be4d794aeea5aca60a2615049465b2e903378af8ad338c75ebf2bbd'
    before=source()
    with zipfile.ZipFile(old) as z:
        notice=z.read(old.stem+'/ThirdParty.txt')
        play=z.read(old.stem+'/PLAY.txt').decode().splitlines()
    inv=json.loads((root/'knowledge_base/qa/port-089/preview-inventory.json').read_bytes())
    assert sha(notice)==inv['noticeFile']
    changed={'src/main.rs','src/sim.rs','src/server.rs','src/voyage.rs'} if actors else set()
    if climate:changed.update({'src/mail.rs','src/field.rs','src/rescue.rs'})
    if council:changed.add('tests/internal/balance.rs')
    if pharmacy:changed.add('src/harbors.rs')
    if feelings:changed.update({'src/agents.rs','src/storage.rs','tests/internal/surplus.rs','tests/internal/council.rs'})
    assert all(sha((root/k).read_bytes())==v for k,v in inv['sourceFiles'].items() if not k.startswith('ui/') and k not in changed)
    env=dict(os.environ,RUSTFLAGS=f'--remap-path-prefix={root}=game --remap-path-prefix={Path.home()}=user -C strip=symbols')
    subprocess.run(['cargo','build','--release','--target-dir','target/package','--locked','--offline','-j','1'],env=env,check=True)
    with tempfile.TemporaryDirectory(dir=root/'target',prefix='shore-') as d:
        temp=Path(d)
        publish(root,version,temp/'publish')
        launcher=temp/'publish/Soulwild.exe'
        assert inspect(launcher)==[version,version.split('-')[0]+'.0']
        play[1]=play[1].replace('0.8.9',version)
        guide='PLAY-090-3.txt' if departure else 'PLAY-090-2.txt' if actors else 'PLAY-090.txt'
        if climate:guide='PLAY-090-4.txt'
        play.insert(6,(root/'knowledge_base'/guide).read_text(encoding='utf8'))
        if council:play.insert(6,(root/'knowledge_base/PLAY-0100.txt').read_text(encoding='utf8'))
        if crossing:play.insert(6,(root/'knowledge_base/PLAY-0100-2.txt').read_text(encoding='utf8'))
        if feelings:play.insert(6,(root/'knowledge_base/PLAY-0100-3.txt').read_text(encoding='utf8'))
        if care:play.insert(6,(root/'knowledge_base/PLAY-0100-4.txt').read_text(encoding='utf8'))
        if pharmacy:play.insert(6,(root/'knowledge_base/PLAY-0100-5.txt').read_text(encoding='utf8'))
        files={'Soulwild.exe':launcher.read_bytes(),'Engine.exe':engine.read_bytes(),
               'PLAY.txt':('\n'.join(play)+'\n').encode(),'ThirdParty.txt':notice,'LICENSE.txt':(root/'LICENSE').read_bytes()}
        assert before==source()
        files['manifest.json']=json.dumps(dict(version=version,target='windows-x64',source=before,
            files={k:sha(v) for k,v in files.items()}),indent=2).encode()
        staged=temp/dest.name
        with zipfile.ZipFile(staged,'x',zipfile.ZIP_DEFLATED) as z:
            for k,v in files.items():z.writestr(title+'/'+k,v)
        check(staged)
        with dest.open('xb') as dst, staged.open('rb') as src:shutil.copyfileobj(src,dst)
        check(dest)

if __name__=='__main__':
    if actors:sys.argv.remove('--pharmacy' if pharmacy else '--care' if care else '--feelings' if feelings else '--crossing' if crossing else '--council' if council else '--climate' if climate else '--departure' if departure else '--actors')
    if sys.argv[1:]==['--verify']:check(dest)
    elif not sys.argv[1:]:build()
    else:raise SystemExit('Use --verify or no arguments')
