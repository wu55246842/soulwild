using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.WinForms;
using System.Diagnostics;
using System.Net.Http;
using System.Text;

namespace Soulwild;

internal static class SavePreflight {
    // The manager holds the same session mutex while swapping save directories.
    // Never create a fresh profile between its two directory renames.
    internal static string? Check(string? local,uint account=0) {
        const string inaccessible = "Cannot check the save folder. Close the game and check folder access. 无法检查存档目录，请检查文件夹权限。";
        if(string.IsNullOrWhiteSpace(local) || !Path.IsPathFullyQualified(local)) return inaccessible;
        try {
            string home=Path.Combine(local,"Soulwild");
            if((File.GetAttributes(local) & FileAttributes.Directory)==0) return inaccessible;
            if((File.GetAttributes(home) & (FileAttributes.ReparsePoint|FileAttributes.Directory))!=FileAttributes.Directory)
                return inaccessible;
            try {
                File.GetAttributes(Path.Combine(home,"restore.pending"));
                return "An interrupted folder restore needs attention. Back up the entire Soulwild data folder and choose Resume recovery in the original manager. Do not delete restore.pending.\n存档目录恢复中断。请备份整个 Soulwild 数据目录，再用原管理器「继续恢复」。请保留 restore.pending。";
            } catch(FileNotFoundException) {}
            if(account!=0){
                foreach(var part in new[]{"steam",account.ToString()}){
                    home=Path.Combine(home,part);
                    if((File.GetAttributes(home)&(FileAttributes.ReparsePoint|FileAttributes.Directory))!=FileAttributes.Directory)
                        return inaccessible;
                }
            }
            var flags=File.GetAttributes(Path.Combine(home,"saves"));
            return (flags & (FileAttributes.ReparsePoint|FileAttributes.Directory))==FileAttributes.Directory ? null : inaccessible;
        } catch(FileNotFoundException) { return Directory.Exists(local)?null:inaccessible; }
          catch(DirectoryNotFoundException) { return Directory.Exists(local)?null:inaccessible; }
          catch(Exception ex) when(ex is IOException or UnauthorizedAccessException or System.Security.SecurityException or ArgumentException or NotSupportedException) {
              return inaccessible;
          }
    }
}

internal sealed class GameWindow : Form {
    private const string Origin = "http://127.0.0.1:4390";
    private readonly WebView2 browser = new() { Dock = DockStyle.Fill };
    private Process? engine;
    private bool shuttingDown, saved, ready;
    [STAThread]
    static void Main(string[] args) {
        if(args.Contains("--platform-check")){Environment.ExitCode=Awards.Check()?0:1;return;}
        using var instance = new Mutex(true, @"Local\SoulwildGame", out var owns);
        if (!owns) { MessageBox.Show("Soulwild is already running. 游戏已运行。"); return; }
        using var steam=new SteamBridge();
        var warning=SavePreflight.Check(Environment.GetEnvironmentVariable("LOCALAPPDATA"),steam.Account);
        if(warning!=null){MessageBox.Show(warning,"Soulwild",MessageBoxButtons.OK,MessageBoxIcon.Warning);return;}
        ApplicationConfiguration.Initialize();
        bool backups=args.Contains("--backups")||Control.ModifierKeys.HasFlag(Keys.Shift);
        if(!BackupWindow.Prepare(Environment.GetEnvironmentVariable("LOCALAPPDATA")!,steam.Account,backups))return;
        using var game = new GameWindow(steam);
        Application.Run(game);
        instance.ReleaseMutex();
    }
    readonly SteamBridge steam;
    public GameWindow(SteamBridge steam) {
        this.steam=steam;
        Text="灵野 · Soulwild";
        MinimumSize=new Size(960,640);
        StartPosition=FormStartPosition.CenterScreen;
        ClientSize=new Size(1280,780);
        BackColor=Color.FromArgb(16,39,36);
        Controls.Add(browser);
        Shown+=Boot;
        FormClosing+=Save;
        FormClosed+=(_,_)=>{
            if (engine is {HasExited:false}) {
                engine.StandardInput.Close();
                engine.WaitForExit(3000);
            }
            engine?.Dispose();
        };
    }
    bool borderless;
    Rectangle windowed;
    FormWindowState previousState;
    Size windowMinimum;
    void DisplayStatus(CoreWebView2 web) {
        if(!IsDisposed && !shuttingDown && web.Source==Origin+"/")
            web.PostWebMessageAsString(borderless?"display:full":"display:window");
    }
    void DisplayMode(CoreWebView2 web, bool full) {
        if(shuttingDown || IsDisposed || WindowState==FormWindowState.Minimized)return;
        if(full!=borderless){
            SuspendLayout();
            try{
                if(full){
                    var screen=Screen.FromHandle(Handle);
                    previousState=WindowState;
                    windowed=WindowState==FormWindowState.Normal?Bounds:RestoreBounds;
                    windowMinimum=MinimumSize;
                    WindowState=FormWindowState.Normal;
                    MinimumSize=Size.Empty;
                    FormBorderStyle=FormBorderStyle.None;
                    Bounds=screen.Bounds;
                }else{
                    var area=Screen.FromRectangle(windowed).WorkingArea;
                    WindowState=FormWindowState.Normal;
                    FormBorderStyle=FormBorderStyle.Sizable;
                    MinimumSize=new Size(Math.Min(area.Width,windowMinimum.Width),Math.Min(area.Height,windowMinimum.Height));
                    var w=Math.Min(area.Width,Math.Max(MinimumSize.Width,windowed.Width));
                    var h=Math.Min(area.Height,Math.Max(MinimumSize.Height,windowed.Height));
                    Bounds=new Rectangle(Math.Clamp(windowed.Left,area.Left,area.Right-w),
                        Math.Clamp(windowed.Top,area.Top,area.Bottom-h),w,h);
                    if(previousState==FormWindowState.Maximized)WindowState=previousState;
                }
                borderless=full;
            }finally{ResumeLayout(true);}
        }
        DisplayStatus(web);
    }
    private async void Boot(object? sender,EventArgs e) {
        try {
            var info=new ProcessStartInfo(Path.Combine(AppContext.BaseDirectory,"Engine.exe"),"--desktop") {
                WorkingDirectory=AppContext.BaseDirectory, UseShellExecute=false,
                CreateNoWindow=true, RedirectStandardInput=true, RedirectStandardOutput=true
            };
            info.Environment.Remove("OPENROUTER_API_KEY");
            info.Environment.Remove("SOULWILD_STEAM_ACCOUNT");
            if(steam.Account!=0)info.Environment["SOULWILD_STEAM_ACCOUNT"]=steam.Account.ToString();
            engine=Process.Start(info) ?? throw new InvalidOperationException();
            using var timeout=new CancellationTokenSource(TimeSpan.FromSeconds(20));
            while(await engine.StandardOutput.ReadLineAsync(timeout.Token) is string line) {
                if(line=="Soulwild "+Origin+"/"){ready=true;break;}
            }
            if (!ready || engine.HasExited) throw new InvalidOperationException("Check port 4390 and save data. 请检查游戏端口及存档。");
            var dir=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Soulwild","WebView");
            var env=await CoreWebView2Environment.CreateAsync(null,dir);
            await browser.EnsureCoreWebView2Async(env);
            var web=browser.CoreWebView2;
            web.Settings.AreDevToolsEnabled=false;
            web.Settings.AreDefaultContextMenusEnabled=false;
            web.Settings.IsPasswordAutosaveEnabled=false;
            web.Settings.IsGeneralAutofillEnabled=false;
            web.NavigationStarting+=(_,a)=>a.Cancel=a.Uri!=Origin+"/";
            web.NewWindowRequested+=(_,a)=>a.Handled=true;
            web.PermissionRequested+=(_,a)=>a.State=CoreWebView2PermissionState.Deny;
            web.WebMessageReceived+=(_,a)=>{
                if(a.Source!=Origin+"/")return;
                switch(a.TryGetWebMessageAsString()){
                    case "saved": saved=true;Close();break;
                    case "display:status": DisplayStatus(web);break;
                    case "display:full": DisplayMode(web,true);break;
                    case "display:window": DisplayMode(web,false);break;
                }
            };
            Deactivate+=(_,_)=>{
                if(!IsDisposed && !shuttingDown && !saved && browser.CoreWebView2?.Source==Origin+"/")
                    web.PostWebMessageAsString("focus:lost");
            };
            steam.Ready();
            web.Navigate(Origin+"/");
        } catch(Exception ex) {
            if(IsDisposed)return;
            MessageBox.Show("Cannot start Soulwild. Check Microsoft Edge WebView2 Runtime. 启动失败，请检查 WebView2 运行时。\n"+ex.Message);
            Close();
        }
    }
    private async void Save(object? sender,FormClosingEventArgs e){
        if(saved || !ready || engine is null || engine.HasExited)return;
        e.Cancel=true;
        if(shuttingDown)return;
        shuttingDown=true;
        try {
            using var client=new HttpClient(new HttpClientHandler{UseProxy=false}){Timeout=TimeSpan.FromSeconds(5)};
            using var request=new HttpRequestMessage(HttpMethod.Post,Origin+"/command");
            request.Headers.Add("Origin",Origin);
            request.Content=new ByteArrayContent(Encoding.UTF8.GetBytes("{\"action\":\"Quit\"}"));
            request.Content.Headers.ContentType=new("application/json");
            using var response=await client.SendAsync(request);
            saved=response.IsSuccessStatusCode&&(await response.Content.ReadAsStringAsync()).Contains("\"saved\":true");
        } catch(HttpRequestException){} catch(TaskCanceledException){}
        shuttingDown=false;
        if(!saved) saved=MessageBox.Show("Save failed. Exit anyway? 保存失败，仍要退出吗？","Soulwild",MessageBoxButtons.YesNo,MessageBoxIcon.Warning,MessageBoxDefaultButton.Button2)==DialogResult.Yes;
        if(saved && !IsDisposed) BeginInvoke(Close);
    }
}
