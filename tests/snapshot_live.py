"""Run the native snapshot code against three real slots in a disposable profile."""
import os,sys,subprocess,tempfile,shutil,hashlib
from pathlib import Path
from desktop_update import run,digest_saves
if not __debug__:raise RuntimeError("Enable assertions")
root=Path(__file__).resolve().parents[1]

TEST=r"""
using Soulwild;
static void Require(bool b){if(!b)throw new Exception("Snapshot assertion");}
static void Reject(Action act){
    try{act();}catch(Exception e) when(e is IOException or InvalidDataException or UnauthorizedAccessException){return;}
    throw new Exception("Unexpected acceptance");
}
var local=Path.GetFullPath("profile");
var home=Path.Combine(local,"Soulwild");
var saves=Path.Combine(home,"saves");
var live=Path.Combine(saves,"world.slot1.json");
var vault=new SaveVault(local,0);
var id=vault.Capture(true);
var archive=Path.Combine(home,"Snapshots",id);
var source=Path.Combine(archive,"saves","world.slot1.json");
int count=Directory.GetFiles(saves).Length;
Require(count>=4&&vault.Verify(id)==count&&vault.Capture(true)=="");
Require(vault.List().Single()==id&&File.ReadAllBytes(live).SequenceEqual(File.ReadAllBytes(source)));
Reject(()=>vault.Verify("../saves"));
Reject(()=>vault.Restore(".."));
var bytes=File.ReadAllBytes(live);
var manual=vault.Capture();
Require(manual!=id&&vault.Verify(manual)==count);
var copy=Path.Combine(home,"Snapshots",manual,"saves","world.slot1.json");
File.AppendAllText(copy,"x");
Reject(()=>vault.Verify(manual));
Reject(()=>vault.Restore(manual));
Require(File.ReadAllBytes(live).SequenceEqual(bytes)&&!vault.Interrupted);
var unexpected=Path.Combine(saves,"private.env");
File.WriteAllText(unexpected,"unrelated");
Reject(()=>vault.Capture());
Reject(()=>vault.Restore(id));
Require(File.ReadAllText(unexpected)=="unrelated");
File.Delete(unexpected);
var bad=Path.Combine(saves,"world.slot2.json.pending");
Directory.CreateDirectory(bad);
Reject(()=>vault.Capture());
Directory.Delete(bad);
using(var locked=File.Open(live,FileMode.Open,FileAccess.Read,FileShare.None)){
    Reject(()=>vault.Capture());
}
File.WriteAllText(Path.Combine(home,"restore.pending"),"legacy");
Reject(()=>new SaveVault(local,0));
File.Delete(Path.Combine(home,"restore.pending"));
var steam=Path.Combine(home,"steam","75");
var other=Path.Combine(steam,"saves");
Directory.CreateDirectory(other);
File.WriteAllText(Path.Combine(other,"world.json"),"isolated");
var account=new SaveVault(local,75);
string sid=account.Capture();
Require(account.Verify(sid)==1&&!vault.List().Contains(sid));
Reject(()=>account.Restore(id));
var cross=Path.Combine(steam,"Snapshots",id);
Directory.CreateDirectory(cross);
Directory.CreateDirectory(Path.Combine(cross,"saves"));
File.Copy(Path.Combine(archive,"sha256.txt"),Path.Combine(cross,"sha256.txt"));
foreach(var f in Directory.GetFiles(Path.Combine(archive,"saves")))File.Copy(f,Path.Combine(cross,"saves",Path.GetFileName(f)));
Reject(()=>account.Verify(id));
Require(File.ReadAllText(Path.Combine(other,"world.json"))=="isolated");
foreach(int stop in new[]{1,2,3}){
    var changed="modified "+stop;
    File.WriteAllText(live,changed);
    File.WriteAllText(Path.Combine(saves,"world.slot1.preserved-123"),"preserved");
    File.WriteAllText(Path.Combine(saves,"world.slot1.season-456.json"),"season");
    File.WriteAllText(Path.Combine(saves,"world.slot1.json.pending"),"pending");
    File.WriteAllText(Path.Combine(saves,"world.slot1.trial.json"),"trial");
    var was=vault.List().ToHashSet();
    Reject(()=>vault.Restore(id,phase=>{if(phase==stop)throw new IOException();}));
    vault=new SaveVault(local,0);
    Require(vault.Interrupted&&Directory.Exists(saves)==(stop!=2));
    Reject(()=>vault.Capture());
    Reject(()=>vault.Restore(id));
    if(stop==2){
        var staged=Directory.GetDirectories(home,"incoming-*").Single();
        string payload=Path.Combine(staged,"world.slot1.json");
        File.AppendAllText(payload,"x");
        Reject(()=>vault.Resume());
        Require(!Directory.Exists(saves)&&vault.Interrupted);
        File.WriteAllBytes(payload,bytes);
    }
    vault.Resume();
    Require(!vault.Interrupted&&File.ReadAllBytes(live).SequenceEqual(bytes));
    string prior=vault.List().Single(n=>!was.Contains(n));
    Require(vault.Verify(prior)==count+4);
    Require(File.ReadAllText(Path.Combine(home,"Snapshots",prior,"saves","world.slot1.json"))==changed);
    Reject(()=>vault.Resume());
}
int retained=vault.List().Count();
vault.Restore(id);
Require(vault.List().Count()==retained);
Directory.Move(saves,saves+".moved");
vault.Restore(id);
Require(File.ReadAllBytes(live).SequenceEqual(bytes));
File.WriteAllText(live,"different");
vault.Restore(id);
Require(File.ReadAllBytes(live).SequenceEqual(bytes));
File.AppendAllText(source,"x");
Reject(()=>vault.Verify(id));
Require(vault.Capture(true)!=""&&vault.Capture(true)=="");
Require(!vault.Interrupted);
Console.WriteLine("PASS verified snapshots, accounts, three restore interruptions and tamper rejection");
"""

def test(exe):
    env={k:v for k,v in os.environ.items() if not any(p in k.upper() for p in
         ("TOKEN","SECRET","KEY","PASSWORD","SOULWILD","OPENROUTER","STEAM"))}
    env.update(DOTNET_PROCESSOR_COUNT="1",DOTNET_CLI_TELEMETRY_OPTOUT="1")
    with tempfile.TemporaryDirectory(prefix="sw-snapshot-") as tmp:
        work=Path(tmp)
        profile=work/"profile"
        engine=work/"game"
        engine.mkdir()
        shutil.copy2(exe,engine/"Engine.exe")
        def start(call):
            for i in range(1,4):
                call("Begin",slot=i,seed=740+i,difficulty=i-1,roles=[0,1,2],auto=False,
                     expeditions=True,livelihoods=True,villages=True,society=True)
                assert call()["seed"]==740+i
        run(engine,profile,start)
        # Both free play and a campaign can own local, keyless metering logs.
        for stem in ("world","world.slot3"):
            (profile/"Soulwild/saves"/(stem+".metrics.jsonl")).write_bytes(b'{"stats":{"calls":1}}\n')
        before=digest_saves(profile)
        for name,acct in [("restore.pending",""),("snapshot.pending",""),("snapshot.pending","75")]:
            shadow=work/(name+acct)
            home=shadow/"Soulwild"
            if acct:home=home/"steam"/acct
            home.mkdir(parents=True)
            journal=home/name
            journal.write_bytes(b"interrupted")
            check=subprocess.run([engine/"Engine.exe","--desktop"],cwd=engine,env=dict(env,LOCALAPPDATA=str(shadow),SOULWILD_STEAM_ACCOUNT=acct),
                input=b"",capture_output=True,timeout=8)
            assert check.returncode==2 and b"resume recovery" in check.stderr and not (home/"saves").exists()
            assert journal.read_bytes()==b"interrupted"
        shutil.copy2(root/"desktop/SaveVault.cs",work/"SaveVault.cs")
        (work/"Program.cs").write_text(TEST)
        (work/"NuGet.Config").write_text("<configuration><packageSources><clear /></packageSources></configuration>")
        (work/"test.csproj").write_text('<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup><TargetFramework>net8.0</TargetFramework><OutputType>Exe</OutputType><ImplicitUsings>enable</ImplicitUsings><Nullable>enable</Nullable><NuGetAudit>false</NuGetAudit></PropertyGroup></Project>')
        subprocess.run(["dotnet","run","-p:UseSharedCompilation=false","--configuration","Release"],env=env,cwd=work,timeout=80,check=True)
        assert digest_saves(profile)==before
        def load(call):
            for i in range(1,4):
                call("Load",slot=i,backup=0)
                state=call()
                assert state["slot"]==i and state["seed"]==740+i and state["voyage"]["difficulty"]==i-1
        run(engine,profile,load)
        assert all(digest_saves(profile)[name]==digest for name,digest in before.items() if name.endswith(".metrics.jsonl"))
        print("PASS engine restored three slots with identical files",hashlib.sha256(exe.read_bytes()).hexdigest())
if __name__=="__main__":test(Path(sys.argv[1]) if len(sys.argv)>1 else root/"target/release/soulwild.exe")
