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
        async Task DisplayTest(){
            await web.ExecuteScriptAsync("showDeck(5)");
            await Until("document.querySelector('#displayMode')?.getAttribute('aria-pressed')==='false'");
            var original=Bounds;
            var screen=Screen.FromHandle(Handle);
            await web.ExecuteScriptAsync("document.querySelector('#displayMode').click()");
            await Until("document.querySelector('#displayMode').getAttribute('aria-pressed')==='true'");
            if(!borderless||Bounds!=screen.Bounds||FormBorderStyle!=FormBorderStyle.None||TopMost)
                throw new InvalidOperationException("fullscreen bounds "+Bounds+" vs "+screen.Bounds);
            await web.ExecuteScriptAsync("document.dispatchEvent(new KeyboardEvent('keydown',{key:'F11',repeat:true}))");
            await Task.Delay(150);
            if(!borderless)throw new InvalidOperationException("repeated shortcut");
            await web.ExecuteScriptAsync("document.dispatchEvent(new KeyboardEvent('keydown',{key:'F11'}))");
            await Until("document.querySelector('#displayMode').getAttribute('aria-pressed')==='false'");
            if(borderless||FormBorderStyle!=FormBorderStyle.Sizable||!screen.WorkingArea.Contains(Bounds))
                throw new InvalidOperationException("window bounds");
            if(screen.WorkingArea.Contains(original)&&original!=Bounds)throw new InvalidOperationException("restore size");
            if(mode=="first"){
                await Until("pref('pauseAway','0')==='0'");
                await web.ExecuteScriptAsync("document.querySelector('.pauseAway').click()");
                await Until("pref('pauseAway','0')==='1'");
                await web.ExecuteScriptAsync("closeDeck();command({action:'Auto',instance:game.voyage.id,value:true});true");
                await Until("game.speed>0&&game.tick>0");
                OnDeactivate(EventArgs.Empty);
                await Until("game.speed===0&&!pausingAway");
                var tick=await web.ExecuteScriptAsync("game.tick");
                await Task.Delay(650);
                if(tick!=await web.ExecuteScriptAsync("game.tick"))throw new InvalidOperationException("unexpected resume");
            }else{
                await Until("pref('pauseAway','0')==='1'");
                await web.ExecuteScriptAsync("document.querySelector('.pauseAway').click()");
                await Until("pref('pauseAway','0')==='0'");
                await web.ExecuteScriptAsync("closeDeck();command({action:'Speed',value:1});true");
                await Until("game.speed>0");
                OnDeactivate(EventArgs.Empty);
                var tick=await web.ExecuteScriptAsync("game.tick");
                await Until("game.speed>0&&game.tick>"+tick);
                await web.ExecuteScriptAsync("command({action:'Speed',value:0});true");
                await Until("game.speed===0");
            }
            File.WriteAllText(mode+".display","ok");
        }
        await DisplayTest();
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
    panel=(folder/"BackupWindow.cs").read_text(encoding="utf8")
    panel=change(panel,"        Reload(\"\");\n    }\n    void Reload",'''        ShowInTaskbar=false;
        Opacity=0;
        Shown+=(_,_)=>{
            try{
                if(list.Items.Count!=1||restore.Enabled||resume.Enabled||!copy.Enabled)throw new Exception("initial buttons");
                list.SelectedIndex=0;
                if(!restore.Enabled||!detail.Text.Contains("verified"))throw new Exception("verify");
                copy.PerformClick();
                if(list.Items.Count!=2||!restore.Enabled)throw new Exception("copy");
                var selected=list.SelectedIndex;
                var folder=Path.Combine(Environment.GetEnvironmentVariable("LOCALAPPDATA")!,"Soulwild","Snapshots");
                var automatic=Directory.GetDirectories(folder,"auto-*").Single();
                var manifest=Path.Combine(automatic,"sha256.txt");
                byte[] digest=File.ReadAllBytes(manifest);
                File.AppendAllText(manifest,"x");
                list.SelectedIndex=1-selected;
                if(restore.Enabled||!detail.Text.Contains("failed"))throw new Exception("corrupt");
                File.WriteAllBytes(manifest,digest);
                list.SelectedIndex=selected;
                if(!restore.Enabled)throw new Exception("reselect");
                var saves=Path.Combine(Environment.GetEnvironmentVariable("LOCALAPPDATA")!,"Soulwild","saves");
                var token=Path.Combine(saves,"world.slot1.preserved-987");
                File.WriteAllText(token,"temporary");
                restore.PerformClick();
                if(!File.Exists(token)||list.SelectedIndex!=selected)throw new Exception("cancel");
                restore.PerformClick();
                if(File.Exists(token)||list.Items.Count!=3||restore.Enabled||!detail.Text.Contains("Done."))throw new Exception("restore");
                if(list.Height<60||detail.Height<30||head.Bounds.IntersectsWith(list.Bounds)||actions.Bounds.IntersectsWith(list.Bounds))throw new Exception("bounds");
                if(actions.Controls.Cast<Control>().Any(c=>!actions.ClientRectangle.Contains(c.Bounds)))throw new Exception("button clipped");
                using var frame=new Bitmap(Width,Height);
                DrawToBitmap(frame,new Rectangle(Point.Empty,Size));
                frame.Save("backups.png",System.Drawing.Imaging.ImageFormat.Png);
                File.WriteAllText("backup.receipt","ok");
            }catch(Exception e){File.WriteAllText("probe.error",e.Message);Environment.Exit(7);}
            Close();
        };
        Reload("");
    }
    int confirmations;
    DialogResult Answer(params object[] values){
        if(!values.Contains(MessageBoxDefaultButton.Button2))throw new Exception("default choice");
        return ++confirmations==1?DialogResult.No:DialogResult.Yes;
    }
    void Reload''')
    panel=change(panel,"if(MessageBox.Show(this,","if(Answer(this,")
    panel=change(panel,"MessageBox.Show(this,Problem,Text,MessageBoxButtons.OK,MessageBoxIcon.Warning);",'File.WriteAllText("probe.error","panel failure");Environment.Exit(6);')
    panel=change(panel,"MessageBox.Show(Problem,", 'Environment.Exit(8);MessageBox.Show(Problem,')
    with socket.socket() as port:
        port.bind(("127.0.0.1",4390))
    env={k:v for k,v in os.environ.items() if not any(p in k.upper() for p in ("TOKEN","SECRET","KEY","PASSWORD","SOULWILD","STEAM","WEBVIEW"))}
    env.update(DOTNET_PROCESSOR_COUNT="1",DOTNET_CLI_TELEMETRY_OPTOUT="1",RUST_MIN_STACK="33554432",TOKIO_WORKER_THREADS="1")
    with tempfile.TemporaryDirectory(prefix="sw-window-",ignore_cleanup_errors=True) as tmp:
        base=Path(tmp)
        user=base/"profile"
        user.mkdir()
        out=base/"host"
        for f in ("Soulwild.csproj","SteamBridge.cs","SaveVault.cs","packages.lock.json"):
            shutil.copyfile(folder/f,base/f)
        (base/"BackupWindow.cs").write_text(panel,encoding="utf8")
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
            assert data["schema"]==52 and data["voyage"]["living"]["villages"]["society"]
            assert (out/(mode+".display")).read_text()=="ok"
            assert json.loads((out/(mode+".receipt")).read_bytes())==data["voyage"]["id"]
            assert not (user/"Soulwild/steam").exists()
        snapshot=lambda:{p.name:p.read_bytes() for p in (user/"Soulwild/saves").iterdir()}
        original=snapshot()
        run=subprocess.run([out/"Soulwild.exe","--backups"],cwd=out,env=env,timeout=30)
        if run.returncode:
            err=out/"probe.error"
            raise RuntimeError(err.read_text() if err.exists() else run.returncode)
        assert snapshot()==original and (out/"backup.receipt").read_text()=="ok"
        shutil.copy2(out/"backups.png",root/"target/backup-ui.png")
        print("PASS isolated backup form, verify, create, decline and accept full restore")
        backups=list((user/"Soulwild/Snapshots").glob("auto-*/saves/world.slot1.json"))
        assert len(backups)==1 and json.loads(backups[0].read_bytes())["voyage"]["id"]==data["voyage"]["id"]
        assert (out/"first.receipt").read_bytes()==(out/"again.receipt").read_bytes()
        print("PASS WebView2 borderless on/off, key repeat, pause on deactivation opt-in, settings restart, native close and council")
if __name__=="__main__":smoke()
