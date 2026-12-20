"""Archive only the reviewed supplement. No save data, network captures or field submissions."""
from pathlib import Path
import hashlib
import json
import re
import io
import zipfile
import subprocess
import sys
import os
import tempfile

if not __debug__:
    raise RuntimeError('Assertions required')

root = Path(__file__).resolve().parents[1]
qa = root/'knowledge_base/qa'
dest = root/'dist/Soulwild-0.8.9-preview-field-checks.zip'
sha = lambda b:hashlib.sha256(b).hexdigest()
info = json.loads((qa/'handbook-089.json').read_bytes())
inputs = dict(info['pins'])
inputs['Soulwild-0.8.9-preview-knowledge.zip'] = info['digest']
assert len(inputs)==6 and all(sha((root/'dist'/n).read_bytes())==v for n,v in inputs.items())
entries = {}

for file in ['field_checks_089.py','av_089.py','materials_089.py','offline_089.py','audio.cjs','scenes.cjs']:
    entries['tests/'+file]=(root/'tests'/file).read_bytes()
for file in ['av-089.json','materials-089.json','materials-089.md','offline-089.md','offline-089.json',
             'field-checks-089.md','frames_089.py','test_frames_089.py','port-089/preview-inventory.json',
             'handbook-089.json','review-089.json']:
    entries['knowledge_base/qa/'+file]=(qa/file).read_bytes()
for file in ['field-089/START.md','field-089/devices.csv','music-sampler.wav','scene-sheet.png']:
    entries['knowledge_base/'+file]=(qa.parent/file).read_bytes()
with zipfile.ZipFile(root/'dist/Soulwild-0.8.9-preview-field-kit.zip') as kit:
    for name in ['devices.csv','START.md']:
        assert kit.read(name)==entries['knowledge_base/field-089/'+name]
for key,value in entries.items():
    assert not re.search(rb'sk-(?:or-)?[a-zA-Z0-9_-]{24,}',value),key
    for local in [root,Path.home()]:
        assert all(str(local).encode(enc) not in value for enc in ('utf8','utf-16-le')),key
docs = {}
for k in ['av','materials','offline']:
    docs[k] = row = json.loads(entries['knowledge_base/qa/'+k+'-089.json'])
    assert row['script']==sha(entries['tests/'+k+'_089.py'])
    assert not row['releaseApproved'] and row['bundle' if k!='offline' else 'archive']==inputs['Soulwild-0.8.9-preview.zip']
    assert row['engine']==json.loads(entries['knowledge_base/qa/review-089.json'])['engine']
assert all(sha(entries[k])==v for k,v in docs['av']['scripts'].items())
assert all(sha(entries['knowledge_base/'+n])==docs['av'][n] for n in ['scene-sheet.png','music-sampler.wav'])
assert sha(entries['knowledge_base/qa/port-089/preview-inventory.json'])==docs['materials']['inventory']
runs=docs['offline']['runs']
assert len(runs)==4 and sum(r['samples'] for r in runs)==47
assert all(r['rows']=={'LISTEN':r['samples'],'ESTABLISHED':r['samples']} and
           r['otherObservedEndpoints']==r['cloudCalls']==0 for r in runs)
buf=io.BytesIO()
with zipfile.ZipFile(buf,'w') as archive:
    for k,v in sorted(entries.items()):
        archive.writestr(zipfile.ZipInfo(k,(2026,12,20,0,0,0)),v,compress_type=zipfile.ZIP_DEFLATED)
raw=buf.getvalue()
if dest.exists():
    assert dest.read_bytes()==raw
with tempfile.TemporaryDirectory(prefix='sw-supplement-') as tmp:
    test=Path(tmp)
    with zipfile.ZipFile(io.BytesIO(raw)) as z:
        assert z.namelist()==sorted(entries)
        for k,v in entries.items():
            assert z.read(k)==v
            (test/k).parent.mkdir(parents=True,exist_ok=True)
            (test/k).write_bytes(v)
    env={k:os.environ[k] for k in ('SYSTEMROOT','WINDIR','TEMP','TMP','PATH') if k in os.environ}
    out=subprocess.run([sys.executable,'-B','knowledge_base/qa/test_frames_089.py'],
                       cwd=test,env=env,check=True,capture_output=True)
    assert b'Ran 5 tests' in out.stderr
if not dest.exists():
    with dest.open('xb') as f:
        f.write(raw)
assert sha(dest.read_bytes())==sha(raw)
print(json.dumps(dict(archive=sha(raw),files=len(entries),inputs=inputs,
    displaySamples=0,syntheticFrameTests=5,releaseApproved=False),indent=2))
