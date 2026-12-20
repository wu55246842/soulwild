"""Render the pinned bundle's audio and banner routines offline in a temporary directory."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import zipfile

if not __debug__:
    raise RuntimeError('Assertions required')

root = Path(__file__).resolve().parents[1]
kb = root/'knowledge_base'
game = root/'dist/Soulwild-0.8.9-preview.zip'
src = game.with_name(game.stem+'-source.zip')
digest = lambda data: hashlib.sha256(data).hexdigest()
assert digest(game.read_bytes()) == 'c048e71e6be4d794aeea5aca60a2615049465b2e903378af8ad338c75ebf2bbd'
assert digest(src.read_bytes()) == '7bfd3bb5a8c48be0511905f806b09280c28a24da0b2aa17fbd921499f252dc02'
with zipfile.ZipFile(game) as z:
    engine = z.read(game.stem+'/Engine.exe')
report = dict(engine=digest(engine), bundle=digest(game.read_bytes()), script=digest(Path(__file__).read_bytes()),
              scripts={}, embedded={}, hardware=False, webView=False, releaseApproved=False)
node = shutil.which('node')
assert node
env = {k:os.environ[k] for k in ('SYSTEMROOT','WINDIR','TEMP','TMP') if k in os.environ}
env['UV_THREADPOOL_SIZE']='1'
inv = (kb/'qa/port-089/preview-inventory.json').read_bytes()
info = json.loads(inv)
assert report['engine'] == info['engine']
with tempfile.TemporaryDirectory(prefix='sw-av-') as tmp, zipfile.ZipFile(src) as archive:
    work = Path(tmp)
    for name in ['ui','tests','knowledge_base']:
        (work/name).mkdir()
    (work/'knowledge_base/preview-inventory.json').write_bytes(inv)
    for n in ['index.html','locale.js','story.js','voyage.js','voyage.css']:
        path = 'ui/'+n
        data = archive.read('soulwild/'+path)
        assert digest(data) == info['sourceFiles'][path] and data in engine
        report['embedded'][path]=digest(data)
        (work/path).write_bytes(data)
    for name,flag in [('scenes','--sheet'),('audio','--sampler')]:
        tool = 'tests/'+name+'.cjs'
        data = (root/tool).read_bytes()
        report['scripts'][tool] = digest(data)
        (work/tool).write_bytes(data)
        subprocess.run([node,'--v8-pool-size=1',tool,'--record',flag],cwd=work,
                       env=env,check=True,timeout=60,stdout=subprocess.PIPE)
        output = json.loads((work/('knowledge_base/preview-'+name+'.json')).read_bytes())
        if name=='scenes':
            report['frames'] = output['frames']
            assert len(set(report['frames']))==27
        else:
            assert output['engine']==report['engine'] and len(output['runs'])==15
            report['audio']=output
    for path,ref in [('scenes.png','scene-sheet.png'),('music-sampler.wav','music-sampler.wav')]:
        actual = (work/'target'/path).read_bytes()
        expected = (kb/ref).read_bytes()
        assert actual==expected,(ref,digest(actual),digest(expected))
        report[ref] = digest(actual)
print(json.dumps(report,indent=2))
