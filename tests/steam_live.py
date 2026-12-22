"""No platform login. Exercise the standalone archive, simulated profiles and preview scripts."""
from pathlib import Path
import csv,json,hashlib,os,sys,subprocess,tempfile,zipfile
from urllib import request
root=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(root/"desktop"))
from steam_package import scripts,ids,version,save_format


def test():
    if not __debug__:raise RuntimeError("Enable assertions")
    archive=Path(sys.argv[1]) if len(sys.argv)>1 else root/f"dist/Soulwild-{version}-playtest.zip"
    stage=archive.parent/archive.stem
    manifest=json.loads((stage/"review.json").read_text())
    assert manifest["version"]==version and manifest["saveFormat"]==save_format and manifest["previewOnly"] is True
    guide=(stage/"content/PLAY.txt").read_text(encoding="utf8")
    assert f'格式 {manifest["saveFormat"]}。' in guide
    assert "--backups" in guide and "snapshot.pending" in guide
    assert f'Save format {manifest["saveFormat"]}.' in guide
    assert manifest["root"]=="WinAppDataLocal" and not manifest["recursive"]
    assert manifest["subdirectory"]=="Soulwild/steam/{Steam3AccountID}/saves"
    assert manifest["patterns"]==["world.json","world.slot1.json","world.slot2.json","world.slot3.json"]
    assert set(manifest["sha256"])=={"Soulwild.exe","Engine.exe","steam_api64.dll","PLAY.txt","LICENSE.txt","ThirdParty.txt"}
    assert {"desktop/Program.cs","desktop/SteamBridge.cs","desktop/SaveVault.cs","desktop/BackupWindow.cs","desktop/achievements/catalog.csv","src/server.rs","ui/voyage.js"}<=manifest["sources"].keys()
    for path,digest in manifest["sources"].items():
        file=(root/path).resolve()
        assert file.is_relative_to(root) and hashlib.sha256(file.read_bytes()).hexdigest()==digest
    assert hashlib.sha256(archive.read_bytes()).hexdigest()==manifest["zipSha256"]
    assert set(p.name for p in (stage/"content").iterdir())==set(manifest["sha256"])
    for name,digest in manifest["sha256"].items():
        assert hashlib.sha256((stage/"content"/name).read_bytes()).hexdigest()==digest
    assert (stage/"scripts/app_build.vdf.in").read_text()==scripts()
    assert '"Preview" "1"' in scripts(123456,123457) and "@" not in scripts(123456,123457)
    assert len(set(ids))==40
    awards=root/"desktop/achievements"
    with (awards/"catalog.csv").open(encoding="utf8",newline="") as f:
        catalog=list(csv.DictReader(f))
    assert [r["api_name"] for r in catalog]==ids==manifest["achievements"]
    hashes=set()
    for code in ("src/society.rs","ui/voyage.js","desktop/SteamBridge.cs"):
        text=(root/code).read_text(encoding="utf8")
        assert all('"'+a+'"' in text for a in ids),code
    for award in ids:
        for suffix in (".png","_locked.png"):
            data=(awards/(award+suffix)).read_bytes()
            hashes.add(hashlib.sha256(data).digest())
            assert data[:8]==b"\x89PNG\r\n\x1a\n" and data[16:24]==(64).to_bytes(4,"big")*2
    assert len(hashes)==80
    for pair in [(None,123),(480,481),(0,123),(1,2**32)]:
        try:scripts(*pair)
        except ValueError:continue
        raise AssertionError(pair)
    client=request.build_opener(request.ProxyHandler({}))
    origin="http://127.0.0.1:4390"
    with tempfile.TemporaryDirectory(prefix="sw-platform-") as folder:
        base=Path(folder)
        with zipfile.ZipFile(archive) as z:
            expected={"LICENSE.txt","ThirdParty.txt","PLAY.txt","Engine.exe","Soulwild.exe"}
            assert set(z.namelist())=={archive.stem+"/"+n for n in expected}
            assert len(z.namelist())==len(expected)
            for name in expected:
                assert hashlib.sha256(z.read(archive.stem+"/"+name)).hexdigest()==manifest["sha256"][name]
            z.extractall(base)
        game=base/archive.stem
        env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
        env.update(TEMP=folder,TMP=folder,LOCALAPPDATA=folder,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
        subprocess.run([game/"Soulwild.exe","--platform-check"],cwd=game,env=env,timeout=30,check=True)
        for account,seed in [("",741),("101",19),("202",49283),("101",19),("../999",741)]:
            home=base/"Soulwild"
            if account.isdecimal():home=home/"steam"/account
            path=home/"saves/world.json"
            fresh=not path.exists()
            env["SOULWILD_STEAM_ACCOUNT"]=account
            with subprocess.Popen([game/"Engine.exe","--desktop"],cwd=game,env=env,stdin=subprocess.PIPE,
                stdout=subprocess.PIPE,creationflags=subprocess.CREATE_NO_WINDOW) as proc:
                try:
                    assert any(line.strip()==("Soulwild "+origin+"/").encode() for line in proc.stdout)
                    def call(action=None,**args):
                        req=request.Request(origin+("/command" if action else "/state"),
                            json.dumps(dict(action=action,**args)).encode() if action else None,
                            {"Origin":origin,"Content-Type":"application/json"})
                        with client.open(req,timeout=6) as response:return json.load(response)
                    if fresh:assert call("New",seed=seed)["saved"]
                    s=call()
                    assert s["seed"]==seed and s["steam"]==account.isdecimal() and not s["cloud"]["active"]
                    assert call("Quit")["saved"]
                    proc.stdin.close()  # The desktop host closes its lifeline after save.
                    assert proc.wait(timeout=10)==0 and path.exists()
                finally:
                    if proc.poll() is None:proc.kill()
        assert not (base/"999").exists()
    print("PASS archive, offline queue, preview scripts, account isolation, restart, malformed account")


if __name__=="__main__":test()
