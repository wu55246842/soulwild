"""Run a reversible migration on isolated Windows desktop profiles only."""
import json,sys,shutil,tempfile,zipfile,time
from contextlib import contextmanager
from pathlib import Path
from desktop_update import run,digest_saves,root,sha
from package_audit import version as current_version

if not __debug__:raise RuntimeError("Enable assertions")
# Pin each shipped baseline. Only ever launch the archived engine in a disposable profile.
BASELINES={
    23: ("0.12.0-preview1", "d65095938a0ffe1c281c6f5b4fb79a830efc5145ea8a77ff0a0f7c340cd1cd10"),
    24: ("0.13.0-playtest", "49306af854c25f0ead9ae06e382c63aef831669c2d7e9aa075293966ce14a06a"),
    25: ("0.13.1-playtest", "fb2fe3996bcc997e30830b4c45397c1620b2523d63510c36f85e9fd18bc00811"),
    26: ("0.13.2-playtest", "30bb332079a0dee9795c28602044f0fd40ce97d635f584467381685fde48bde2"),
    27: ("0.14.0-playtest", "a14a09fcef84c744f1b6335df5b2cbce150f41e5f54b933f20a510dcce2852db"),
    28: ("0.15.0-playtest", "90dbcfdbc51bf3a829e43ed6e70c77d1604f844bb6f5bb3b96f4fd9bf5117c94"),
    29: ("0.15.1-playtest", "30977044e1cce2935acb29bfaebb2b38783e9c0c42f6ee5aefcbac1a80cf877e"),
}
SCHEMA=52
BASELINES[51]=("0.38.0-playtest","17f1425d372558a4f570c27cc43b2448285a8e51e44f1ae5ea2b4337cbd2cc15")
BASELINES[50]=("0.37.8-playtest","7f6e2417da84e98f3027263d1e8ad23c561a80c90449063f1bd284831fbb5f8f")
BASELINES[49]=("0.36.0-playtest","8ddbd4a9bd3abbba2302d08fcb9e05e60f60f146906f0739caec793c81eb027a")
BASELINES[48]=("0.35.0-playtest","d04f9cd8938f48cfaac07ce6181346d9d43b946b35d75a5026d071cc6f88c1b5")
BASELINES[47]=("0.34.1-playtest","93cbde126bd63ea00a07991df9161230ba25510c226c3ef7016729d1cc4e76e4")
BASELINES[46]=("0.32.0-playtest","63b300b17f0a2ac5573abf88585c9adefbc3b1b537e7fe08ea5b9c1bd71b6736")
BASELINES[45]=("0.31.0-playtest","509de547adbce7fd5be2a2173847aa6ee6d805cd22cf1aa3d222c15d6ee594f0")
BASELINES[44]=("0.30.0-playtest","2f8bddfffdd767703db52a1940c2363cdcdc2396c4e897da3e1197c1957135fd")
BASELINES[43]=("0.29.0-playtest","9f812d2afd807b8f4e15cc82ebf8cc3a8d4c2e2252cea78ddefa440e4e273c25")
BASELINES[42]=("0.28.0-playtest","050d6a2d1533136b11e34ffa73493b89126284476a560ede4f1a500ffce697fc")
BASELINES[41]=("0.27.0-playtest","8bd7e8aef27a72e3d5ce3cfff193bfe6aaed4d0f1642886df220a43f2a015707")
BASELINES[40]=("0.26.2-playtest","246ca07ea1905d0841a8971a8b88043a487e9cbf85d9980de124073cb920bd61")
BASELINES[39]=("0.25.0-playtest","8aabd6966e9ae7c48305a0264608be009ed06019bf6d2dff8cfbad66efe36ec1")
BASELINES[38]=("0.24.1-playtest","aefe3abd16a112e9cf40bbfd1513210e57e259a07c8ecfbc1cf44244f44fbe01")
BASELINES[37]=("0.23.0-playtest","5ce125e3369a12bc6c897f69d918167c62c570121ad2c4ae5f4f464d75182578")
BASELINES[36]=("0.22.0-playtest","dd21aeca46d56d912182b3698737a0ceb76cb11fd2eda696a2d6060fa10bec91")
BASELINES[35]=("0.21.1-playtest","04152d388074403cb082ef15fca2fb524b7bbdeaf3b3ebd831eff601d9009cd1")
BASELINES[34]=("0.20.0-playtest","8b79aab6eec3167bde722740b65463815e1586d2c663c53959247a1dc944584a")
BASELINES[33]=("0.19.0-playtest","180d9634b70c3e5e49e1c1cda9ec7b6de6a9b16bb5bb0155805d7754e33eb528")
BASELINES[32]=("0.18.0-playtest","6b7b1f9143c5f2910246ada55eae402aa4534397e17f52a34d14e13a1e0ec5cf")
BASELINES[31]=("0.17.0-playtest","28e6799b5f3364b5a3bb164ba6985705f25997f50b299176c33208bd4db20578")
BASELINES[30]=("0.16.0-playtest","9f4730fa1b380f2ea66ad558733e5642898862a228d6e980a6d9e1b0dcb3df9e")
PATCH_30=("0.16.1-playtest","6669483090b9683fe695c84b5d6964573753b4ccd16169a4714dbd33afe03f47")
assert set(BASELINES)==set(range(23,SCHEMA))
selected=[arg for arg in sys.argv[1:] if arg.startswith("--v")]
assert len(selected)<=1
prior=int(selected[0][3:]) if selected else 23
version,digest=PATCH_30 if prior==30 else BASELINES[prior]
old=root/f"dist/Soulwild-{version}.zip"
new=Path(sys.argv[1]) if len(sys.argv)>1 and not sys.argv[1].startswith("--") else root/f"dist/Soulwild-{current_version}-playtest.zip"

def extract(archive,dest):
    dest.mkdir()
    with zipfile.ZipFile(archive) as z:
        blob=z.read(archive.stem+"/Engine.exe")
        if archive==old:
            assert sha(blob)==digest
        else:
            assert blob==(root/"target/release/soulwild.exe").read_bytes()
        (dest/"Engine.exe").write_bytes(blob)

@contextmanager
def migration_workspace():
    # A just-exited image may remain mapped briefly on Windows. Never retry the test itself.
    scratch=tempfile.TemporaryDirectory(prefix="sw-migrate-")
    try:
        yield scratch.name
    finally:
        for delay in (.05,.1,.2,.4,.8,1.6,None):
            try:
                scratch.cleanup()
                break
            except PermissionError as exc:
                if getattr(exc,"winerror",None)!=32 or delay is None:
                    raise
                time.sleep(delay)

def main():
    with migration_workspace() as tmp:
        base=Path(tmp)
        a,b,data,safe,rollback=[base/k for k in ("old","candidate","live","backup","restored")]
        extract(old,a)
        extract(new,b)
        slots=(1,2,3)
        def begin(call):
            for i in slots:
                call("Begin",slot=i,seed=740+i,roles=[0,1,2],auto=False,difficulty=i-1,
                     expeditions=True,livelihoods=True,villages=True,society=True)
                s=call()
                assert not s["speed"] and not s["steam"]
                call("Trade",instance=s["voyage"]["id"],person=0,port=0,order=0,
                    quote=s["voyage"]["ports"][0]["quote"][0],good=0)
                assert call()["voyage"]["supplies"]==1
        run(a,data,begin)
        shutil.copytree(data,safe)
        before=digest_saves(safe)
        def slot(home,i):
            return json.loads((home/f"Soulwild/saves/world.slot{i}.json").read_bytes())
        def verify(call,version,change=False):
            for i in slots:
                call("Load",slot=i,backup=0)
                s=call()
                ref=slot(safe,i)
                assert s["slot"]==i and s["tick"]==0 and ref["schema"]==prior and s["seed"]==740+i
                v=s["voyage"]
                if version!="original" and ref["schema"]<27:
                    old_chart=ref["voyage"]["frontier"]
                    for column in ("visits","ready","known","rare","made","gathered"):
                        assert len(old_chart[column])==3
                        old_chart[column].extend([0]*4)
                    old_chart["projects"]=[0]*4
                for key in ("id","ledger","ports","frontier","history","supplies","difficulty"):
                    assert v[key]==ref["voyage"][key]
                if version=="original":
                    assert v==ref["voyage"]
                else:
                    c=v["living"]["villages"]
                    assert c["mode"]==2 and c["expansion"]==(version=="changed")
                    assert not c["society"]["requests"]["serial"]
                    assert all(not j["lessons"] for j in v["living"]["journals"])
                    if change:
                        call("Enterprise",instance=v["id"],generation=s["generation"],
                             order=dict(kind="expand",tick=0,active=True))
                        assert call()["voyage"]["living"]["villages"]["expansion"]
        run(b,data,lambda c:verify(c,"new",True))
        run(b,data,lambda c:verify(c,"changed"))
        assert all(slot(data,i)["schema"]==SCHEMA for i in slots)
        after=digest_saves(data)
        shutil.copytree(safe,rollback)
        run(a,rollback,lambda c:verify(c,"original"))
        assert digest_saves(data)==after and digest_saves(safe)==before
        run(b,data,lambda c:verify(c,"changed"))
        assert all(before[f"world.slot{i}.json"]!=after[f"world.slot{i}.json"] for i in slots)
        print("PASS",prior,"to",SCHEMA,"three-slot desktop upgrade, edits, reboot, separate rollback and return")
if __name__=="__main__":main()
