"""Read only the pinned 0.8.9 ZIPs and local dependency archives. Never launch the game."""
import hashlib
import re
import tarfile
import json
import os
import struct
import zlib
from base64 import b64encode
from collections import Counter
from contextlib import ExitStack
from pathlib import Path
from zipfile import ZipFile

if not __debug__:
    raise RuntimeError("Assertions are required")
root = Path(__file__).resolve().parents[1]
zipfile = root/'dist/Soulwild-0.8.9-preview.zip'
source = zipfile.with_name(zipfile.stem+'-source.zip')
inv = root/'knowledge_base/qa/port-089/preview-inventory.json'
sha = lambda b: hashlib.sha256(b).hexdigest()
assert sha(zipfile.read_bytes()) == 'c048e71e6be4d794aeea5aca60a2615049465b2e903378af8ad338c75ebf2bbd'
assert sha(source.read_bytes()) == '7bfd3bb5a8c48be0511905f806b09280c28a24da0b2aa17fbd921499f252dc02'
meta = json.loads(inv.read_bytes())
with ZipFile(zipfile) as z, ZipFile(source) as s:
    game = lambda key: z.read(zipfile.stem+'/'+key)
    src = lambda key: s.read('soulwild/'+key)
    assert src('LICENSE') == game('LICENSE.txt')
    assert all(sha(src(k)) == h for k,h in meta['sourceFiles'].items())
    assert sha(b''.join(src(k) for k in meta['sourceFiles'])) == meta['source']
    assert meta['source'] == json.loads(game('manifest.json'))['source']
    assert meta['engine'] == sha(game('Engine.exe'))
    b = game('Soulwild.exe')
    third = game('ThirdParty.txt')
    assert meta['noticeFile'] == sha(third)
    cargo = src('Cargo.lock')
    sdk = json.loads(src('desktop/packages.lock.json'))['dependencies']
    ui = {k:src(k) for k in meta['sourceFiles'] if k.startswith('ui/')}
    assert set(ui) == {'ui/'+k for k in ['index.html','locale.js','story.js','voyage.js','voyage.css']}
    assert not any(re.search(rb'@font-face|data:font|data:audio|data:image', value, re.I) for value in ui.values())

def norm(raw):
    return raw.decode('utf-8').replace('\r\n','\n').replace('\r','\n').strip()

text = norm(third)
markers = list(re.finditer(r"(?m)^--- ([^\n]+ / [^/\n]+) ---$",text))
entries = {}
for j,marker in enumerate(markers):
    key = marker.group(1)
    assert key not in entries
    entries[key] = text[marker.end():markers[j+1].start() if j+1 < len(markers) else None].strip()

def check(pkg, fetch):
    for name, expected in pkg['notices'].items():
        body = entries.pop(pkg['name']+' / '+name)
        assert norm(fetch(name)) == body and sha(body.encode()) == expected, (pkg['name'],name)

cache = Path(os.environ.get('CARGO_HOME',Path.home()/'.cargo'))/'registry/cache'
checksums = dict((name+' '+v,h) for name,v,h in re.findall(
    r'name = "([^"]+)"\nversion = "([^"]+)"\nsource = "[^"]+"\nchecksum = "([a-f0-9]+)"', norm(cargo)))
rust = {}
for pkg in meta['rustTargetDependencies']:
    tag = pkg['name'].replace(' ','-')
    crate = next(x for x in cache.glob('*/'+tag+'.crate') if sha(x.read_bytes()) == checksums[pkg['name']])
    with tarfile.open(crate,mode='r:gz') as tar:
        files = {m.name.split('/')[1] for m in tar if m.isfile() and m.name.count('/') == 1
                 and m.name.split('/')[1].lower().startswith(('copying','license','notice'))}
        assert files == set(pkg['notices'])
        check(pkg,lambda k: tar.extractfile(tag+'/'+k).read())
    rust[pkg['name']] = checksums[pkg['name']]

# Only the known v6 single-file format for this exact launcher is accepted.
i=b.rfind(b'Soulwild.deps.json')
a,n=struct.unpack_from('<QQ',b,i-26)
d=json.loads(b[a:a+n])
t=d['targets'][d['runtimeTarget']['name']]
header=a+n
count=struct.unpack_from('<I',b,header+8)[0]
p=header+13+b[header+12]+40
records={}
for j in range(count):
    off,size,compressed,typ,length=struct.unpack_from('<QQQBB',b,p)
    p+=26
    name=b[p:p+length].decode()
    p+=length
    assert name not in records and ".." not in name and off+(compressed or size)<=header
    records[name]=(off,size,compressed,typ)
assert p==len(b)
packages=Path(os.environ.get('NUGET_PACKAGES',Path.home()/'.nuget/packages'))

assert struct.unpack_from('<II',b,header) == (6,0) and len(records) == 452
assert not t['Microsoft.NET.ILLink.Tasks/8.0.21']
declared = {k for row in t.values() for group in ('native','runtime') for k in row.get(group,{})}
assert declared <= set(records)
assert {k for k in set(records)-declared if not k.endswith('resources.dll')} == {
    'WebView2Loader.dll','Soulwild.runtimeconfig.json','Soulwild.deps.json'}
def read_entry(n):
    off,size,c,kind=records[n]
    data=zlib.decompress(b[off:off+c],-15) if c else b[off:off+size]
    assert len(data)==size
    return data

assert read_entry('WebView2Loader.dll') == read_entry('runtimes/win-x64/native/WebView2Loader.dll')
assert all(item['version']=='8.0.21' for item in json.loads(read_entry('Soulwild.runtimeconfig.json'))['runtimeOptions']['includedFrameworks'])
project = {'Soulwild.dll','Soulwild.runtimeconfig.json','Soulwild.deps.json'}
counts = Counter()
matches = {}
nupkg = {}
with ExitStack() as stack:
    archives = {}
    for pkg in meta['desktopPackages']:
        label = pkg['name']
        path = packages/label/(label.replace('/','.')+'.nupkg')
        raw = path.read_bytes()
        checksum = b64encode(hashlib.sha512(raw).digest()).decode()
        assert checksum == Path(str(path)+'.sha512').read_text().strip()
        if 'webview2' in label:
            cached = json.loads((path.parent/'.nupkg.metadata').read_bytes())['contentHash']
            assert all(cached == group['Microsoft.Web.WebView2']['contentHash'] for group in sdk.values())
        nupkg[label] = sha(raw)
        archives[label] = nu = stack.enter_context(ZipFile(path))
        assert {k for k in nu.namelist() if '/' not in k and k.lower().startswith(
            ('license','notice','copying','third-party'))} == set(pkg['notices'])
        check(pkg,nu.read)
    for name in sorted(records):
        data = read_entry(name)
        if name in project:
            matches[name] = ['project',sha(data)]
            continue
        found = []
        for label,nu in archives.items():
            for prefix in ('runtimes/win-x64/lib/net8.0/','runtimes/win-x64/native/','lib_manual/netcoreapp3.0/','lib/net462/'):
                key = prefix+(Path(name).name if prefix.endswith('native/') else name)
                if key in nu.NameToInfo and nu.read(key) == data:
                    found.append((label,key))
        assert len({label for label,key in found})==1,name
        label = found[0][0]
        counts[label]+=1
        matches[name] = [label,sorted(key for _,key in found),sha(data)]
def executable_sections(image):
    start = struct.unpack_from('<I',image,60)[0]
    assert image[start:start+4] == b'PE\0\0'
    size = struct.unpack_from('<H',image,start+20)[0]
    sections = struct.unpack_from('<H',image,start+6)[0]
    result = {}
    for idx in range(sections):
        at = start+24+size+idx*40
        if struct.unpack_from('<I',image,at+36)[0] & 0x20000000:
            name = image[at:at+8].rstrip(b'\0').decode()
            n,offset = struct.unpack_from('<II',image,at+16)
            assert offset+n<=len(image) and name not in result
            result[name] = sha(image[offset:offset+n])
    return result

host = Path(os.environ['ProgramFiles'])/'dotnet/packs/Microsoft.NETCore.App.Host.win-x64/8.0.21/runtimes/win-x64/native/singlefilehost.exe'
sections = executable_sections(b)
assert sections and sections == executable_sections(host.read_bytes())

assert not entries and len(markers)==133 and len(rust)==70 and sum(counts.values())==449
print(json.dumps(dict(script=sha(Path(__file__).read_bytes()),bundle=sha(zipfile.read_bytes()),
    launcher=sha(b),inventory=sha(inv.read_bytes()),engine=meta['engine'],source=meta['source'],
    notices=len(markers),rustArchiveSha256=rust,nugetArchiveSha256=nupkg,
    mapped=counts,projectEntries=sorted(project),duplicateLoaderCopies=2,
    payloadMapSha256=sha(json.dumps(matches,sort_keys=True).encode()),
    bundledUI={k:sha(v) for k,v in ui.items()},hostExecutableSections=sections,hostSDK=sha(host.read_bytes()),
    sdkLockMatchesCacheMetadata=True,runtimeSignatureReview=False,
    manualRightsReview=False,releaseApproved=False),indent=2))
