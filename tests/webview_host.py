"""Build an instrumented copy of the WinForms host, never ship the harness."""
from pathlib import Path
import os,subprocess,tempfile,shutil,json,sys,socket

if not __debug__:raise RuntimeError("Enable assertions")
root=Path(__file__).resolve().parents[1]
folder=root/"desktop"

def change(code,old,new):
    assert code.count(old)==1,old
    return code.replace(old,new)

def smoke():
    # Keep the same native host, engine boot path, WebView2 runtime, and close handler.
    # The probe changes only presentation, profile isolation and test interaction.
    content=(folder/"Program.cs").read_text(encoding="utf8")
    content=change(content,"Controls.Add(browser);", """ShowInTaskbar=false;
        Opacity=0;
        Controls.Add(browser);""")
    content=change(content,"Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData)",'Environment.GetEnvironmentVariable("LOCALAPPDATA")!')
    content=change(content,'web.Navigate(Origin+"/");','''web.Navigate(Origin+"/");
            await Probe(web);''')
    content=change(content,'    private async void Save(','''    async Task Probe(CoreWebView2 web) {
        async Task Until(string predicate){
            for(int i=0;i<120;i++){
                if(await web.ExecuteScriptAsync(predicate)=="true")return;
                await Task.Delay(100);
            }
            throw new InvalidOperationException("Timed out on "+predicate);
        }
        await Until("!!document.querySelector('.titlePlay') && game.desktop && !game.cloud.active && !game.steam");
        var mode=Environment.GetEnvironmentVariable("SW_PROBE");
        if(mode=="first"){
            await web.ExecuteScriptAsync("document.querySelector('.titlePlay').click()");
            await Until("document.querySelectorAll('.startPlan').length===4");
            await web.ExecuteScriptAsync("document.querySelectorAll('.startPlan')[1].click()");
            await Until("!!document.querySelector('#paper .actions .primary:not(:disabled)')");
            await web.ExecuteScriptAsync("document.querySelector('#paper .actions .primary').click()");
        }else{
            await web.ExecuteScriptAsync("command({action:'Load',slot:1,backup:0});true");
        }
        await Until("game.slot===1 && !!game.voyage?.living?.villages?.society && game.voyage.difficulty===1");
        await web.ExecuteScriptAsync("closeDeck();showDeck(10)");
        await Until("document.querySelectorAll('.socMetric').length===6");
        await web.ExecuteScriptAsync("openCouncil(game.voyage,8)");
        await Until("islandView.section===8");
        var id=await web.ExecuteScriptAsync("game.voyage.id");
        File.WriteAllText(mode+".receipt",id);
        Close();
    }
    private async void Save(''')
    content=change(content,'if(IsDisposed)return;', 'if(IsDisposed)return;File.WriteAllText("probe.error",ex.Message);Environment.Exit(3);')
    content=change(content,'if(!saved) saved=MessageBox.Show','if(!saved)Environment.Exit(4);if(!saved) saved=MessageBox.Show')
    with socket.socket() as port:
        port.bind(("127.0.0.1",4390))
    env={k:v for k,v in os.environ.items() if not any(p in k.upper() for p in ("TOKEN","SECRET","KEY","PASSWORD","SOULWILD","STEAM","WEBVIEW"))}
    env.update(DOTNET_PROCESSOR_COUNT="1",DOTNET_CLI_TELEMETRY_OPTOUT="1",RUST_MIN_STACK="33554432",TOKIO_WORKER_THREADS="1")
    with tempfile.TemporaryDirectory(prefix="sw-window-",ignore_cleanup_errors=True) as tmp:
        base=Path(tmp)
        user=base/"profile"
        user.mkdir()
        out=base/"host"
        for f in ("Soulwild.csproj","SteamBridge.cs","packages.lock.json"):
            shutil.copyfile(folder/f,base/f)
        (base/"Program.cs").write_text(content,encoding="utf8")
        (base/"NuGet.Config").write_text("<configuration><packageSources><clear /></packageSources></configuration>")
        subprocess.run(["dotnet","restore","--locked-mode","--disable-parallel"],cwd=base,env=env,check=True,timeout=60)
        subprocess.run(["dotnet","build","-c","Release","--no-restore","-m:1","-p:UseSharedCompilation=false","-o",out],cwd=base,env=env,check=True,timeout=90)
        shutil.copyfile(Path(sys.argv[1]) if len(sys.argv)>1 else root/"target/release/soulwild.exe",out/"Engine.exe")
        env.update(LOCALAPPDATA=str(user),TEMP=tmp,TMP=tmp)
        for mode in ("first","again"):
            env["SW_PROBE"]=mode
            run=subprocess.run([out/"Soulwild.exe"],cwd=out,env=env,timeout=55)
            if run.returncode:
                err=out/"probe.error"
                raise RuntimeError(err.read_text() if err.exists() else run.returncode)
            data=json.loads((user/"Soulwild/saves/world.slot1.json").read_bytes())
            assert data["schema"]==48 and data["voyage"]["living"]["villages"]["society"]
            assert json.loads((out/(mode+".receipt")).read_bytes())==data["voyage"]["id"]
            assert not (user/"Soulwild/steam").exists()
        assert (out/"first.receipt").read_bytes()==(out/"again.receipt").read_bytes()
        print("PASS isolated WebView2 host, new campaign, native close, restart and council")
if __name__=="__main__":smoke()
