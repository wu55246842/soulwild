"""Frozen desktop payload and original icon. No Windows Installer transactions."""
from pathlib import Path
import hashlib, json, zipfile, re, struct

ROOT=Path(__file__).resolve().parents[1]
DIST=ROOT/"dist"
CURRENT="0.8.5-preview-r2"
PRIOR="0.8.4-preview"
ARCHIVES={CURRENT:"247f15660fa8bd5b0c5201f26af48e81849378546887b6106bda48352fbc75ab",
          PRIOR:"79fb8be59f55455e71290be7295de72105cac49ad0a8a2e0b2359588e7e61e6b"}
FILES=("Soulwild.exe","Engine.exe","PLAY.txt","LICENSE.txt","ThirdParty.txt","manifest.json")
SHA=lambda data:hashlib.sha256(data).hexdigest()
def require(test,message):
    if not test:raise RuntimeError(message)
def version(tag):
    # Reserve two decimal digits for packaging revisions in the PE file version.
    major,minor,patch,rev=re.fullmatch(r"(\d+)\.(\d+)\.(\d+)-preview(?:-r(\d+))?",tag).groups()
    return f"{major}.{minor}.{int(patch)*100+int(rev or 1)}"
def payload(tag,archive=None):
    path=archive or DIST/("Soulwild-"+tag+".zip")
    raw=path.read_bytes()
    require(SHA(raw)==ARCHIVES[tag],"Unexpected archive digest")
    import io
    with zipfile.ZipFile(io.BytesIO(raw)) as z:
        prefix="Soulwild-"+tag.split("-r")[0]+"/"
        require(sorted(z.namelist())==sorted(prefix+k for k in FILES),"Unexpected game payload")
        result={f:z.read(prefix+f) for f in FILES}
    manifest=json.loads(result["manifest.json"])
    require(manifest["target"]=="windows-x64" and manifest["version"]==tag.split("-r")[0],"Wrong build")
    require(manifest["files"]=={k:SHA(result[k]) for k in FILES[:-1]},"Broken file manifest")
    return result
def island_icon():
    # Original lighthouse on a rocky island, 32-bit BGRA and a 1-bit mask.
    palette={" ":"00000000",".":"143a40ff","o":"286966ff","x":"ef9063ff",
             "w":"f7e9bcff","*":"f9c35dff","-":"65c9acff","=":"2a8c86ff"}
    grid=["    ........    ","  ............  "," .......x...... "," ......xxx..... ",
          "......xxxxx.....","..***.w***w.***.","....*.w***w.*...","......xxxxx.....",
          "......wwwww.....","......ww.ww.....",".....wwwwwww....","...ooooooooooo..",
          ".==---------===."," ..========..=. ","  ..--===---..  ","    ........    "]
    assert all(len(r)==16 for r in grid)
    images=[]
    for n in (16,32,48,64):
        scale=n//16
        pixels=bytearray()
        mask=bytearray()
        for y in reversed(range(n)):
            row=0
            for x in range(n):
                c=grid[y//scale][x//scale]
                r,g,b,a=bytes.fromhex(palette[c])
                pixels.extend([b,g,r,a])
                if not a:row|=1<<(n-1-x)
            mask.extend(row.to_bytes(n//8,"big")+bytes((-n//8)%4))
        images.append((n,struct.pack("<IiiHHIIiiII",40,n,2*n,1,32,0,len(pixels),0,0,0,0)+pixels+mask))
    parts=[struct.pack("<HHH",0,1,len(images))]
    offset=6+16*len(images)
    for n,data in images:
        parts.append(struct.pack("<BBBBHHII",n,n,0,0,1,32,len(data),offset))
        offset+=len(data)
    return b"".join(parts+[data for _,data in images])
