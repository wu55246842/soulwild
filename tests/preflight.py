"""Compile only the desktop save guard in an isolated console fixture. No launcher or WebView."""
from pathlib import Path
import tempfile,subprocess,os,hashlib,json
root=Path(__file__).resolve().parents[1]
src=root/"desktop/Program.cs"
digest=lambda b:hashlib.sha256(b).hexdigest()
def run():
    content=src.read_text(encoding="utf8")
    guard=content[content.index("internal static class SavePreflight"):content.index("internal sealed class GameWindow")]
    entry=content[content.index("static void Main()"):content.index("public GameWindow()")]
    assert entry.index("new Mutex")<entry.index("SavePreflight.Check")<entry.index("if(warning!=null)")<entry.index("new GameWindow")
    program="""using System;
using System.IO;
static class Test {
    static void Expect(bool value){if(!value) throw new Exception("Guard mismatch");}
    static void Main(){
        var local=Path.GetFullPath("testProfile");
        var home=Path.Combine(local,"Soulwild");
        var saves=Path.Combine(home,"saves");
        var journal=Path.Combine(home,"restore.pending");
        Expect(SavePreflight.Check(null)!=null);
        Expect(SavePreflight.Check("relative")!=null);
        Expect(SavePreflight.Check(local)!=null);
        Directory.CreateDirectory(local);
        Expect(SavePreflight.Check(local)==null&&!Directory.Exists(home));
        Directory.CreateDirectory(home);
        Expect(SavePreflight.Check(local)==null&&!Directory.Exists(saves));
        File.WriteAllText(journal,"unfinished");
        Expect(SavePreflight.Check(local)!.Contains("Resume recovery")&&!Directory.Exists(saves));
        Directory.CreateDirectory(saves);
        File.WriteAllText(Path.Combine(saves,"world.json"),"original");
        Expect(SavePreflight.Check(local)!.Contains("继续恢复"));
        Expect(File.ReadAllText(journal)=="unfinished"&&File.ReadAllText(Path.Combine(saves,"world.json"))=="original");
        File.Move(journal,journal+".fixture");
        Directory.CreateDirectory(journal);
        Expect(SavePreflight.Check(local)!=null);
        Directory.Move(journal,journal+".test");
        File.WriteAllText(Path.Combine(saves,"world.slot1.json.pending"),"partial");
        Expect(SavePreflight.Check(local)==null);
        Directory.Move(saves,saves+".before");
        File.WriteAllText(saves,"unexpected");
        Expect(SavePreflight.Check(local)!=null&&File.ReadAllText(saves)=="unexpected");
        Console.WriteLine("PASS 11 isolated guard checks");
    }
}
"""+guard
    env={k:v for k,v in os.environ.items() if not any(phrase in k.upper() for phrase in ("TOKEN","SECRET","KEY","PASSWORD","SOULWILD"))}
    env.update(DOTNET_PROCESSOR_COUNT="1",DOTNET_CLI_TELEMETRY_OPTOUT="1")
    with tempfile.TemporaryDirectory(prefix="sw-guard-") as tmp:
        t=Path(tmp)
        (t/"Program.cs").write_text(program,encoding="utf8")
        (t/"NuGet.Config").write_text("<configuration><packageSources><clear /></packageSources></configuration>")
        (t/"test.csproj").write_text('<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup><TargetFramework>net8.0</TargetFramework><OutputType>Exe</OutputType><Nullable>enable</Nullable><NuGetAudit>false</NuGetAudit></PropertyGroup></Project>')
        res=subprocess.check_output(["dotnet","run","-p:UseSharedCompilation=false","--configuration","Release"],env=env,cwd=t,timeout=60)
        assert b"PASS 11 isolated" in res
    return dict(program=digest(src.read_bytes()),guard=digest(guard.encode()),script=digest(Path(__file__).read_bytes()),tests=11,webview=False,gameStarted=False)
if __name__=="__main__":
    if not __debug__:raise SystemExit("Assertions required")
    result=run()
    print(result)
    (root/"target/post-preflight.json").write_text(json.dumps(result,indent=2)+"\n")

