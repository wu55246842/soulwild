using System;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Text;
using System.Drawing;
using System.Reflection;
using System.Security.Cryptography;
using System.Threading;
using System.Windows.Forms;
using System.Collections.Generic;
using System.Diagnostics;
using System.Text.RegularExpressions;

[assembly: AssemblyTitle("Soulwild Preview • Island Manager")]
[assembly: AssemblyCompany("Laowudi")]
[assembly: AssemblyVersion(Build.FileVersion)]

internal sealed class Manager {
    readonly string home, root, live, saves, backups, previous;
    readonly bool testing;
    const string mark="Soulwild.build";
    static readonly string[] names=Build.Files.Concat(new[]{mark}).ToArray();
    internal Manager(string folder, bool test) {
        Check(!String.IsNullOrEmpty(folder)&&Path.IsPathRooted(folder)&&Directory.Exists(folder),"User folder unavailable. 无法定位用户目录。");
        home=folder;
        testing=test;
        root=Path.Combine(home,"Programs","Soulwild Preview");
        live=Path.Combine(root,"Game");
        previous=Path.Combine(root,"Previous");
        saves=Path.Combine(home,"Soulwild","saves");
        backups=Path.Combine(home,"Soulwild","Backups");
    }
    static void Check(bool ok,string error){if(!ok) throw new InvalidOperationException(error);}
    static void Plain(string path) {
        for(var d=new DirectoryInfo(path);d!=null;d=d.Parent){
            try{Check((File.GetAttributes(d.FullName)&FileAttributes.ReparsePoint)==0,"Link found. 检测到链接，请使用普通目录。");}
            catch(FileNotFoundException){} catch(DirectoryNotFoundException){}
        }
    }
    static string Hash(Stream stream) {
        using(var h=SHA256.Create()) return BitConverter.ToString(h.ComputeHash(stream)).Replace("-","").ToLowerInvariant();
    }
    static string Digest(string path){Plain(path);using(var f=File.OpenRead(path))return Hash(f);}
    static string[] Files(string dir) {
        Plain(dir);
        return Directory.GetFileSystemEntries(dir).Select(f=>{Plain(f);return Path.GetFileName(f);}).ToArray();
    }
    static string Owner(string dir) {
        if(!Directory.Exists(dir))return "";
        string[] all=Files(dir);
        Check(all.All(n=>names.Contains(n))&&all.All(n=>File.Exists(Path.Combine(dir,n)))&&all.Contains(mark),
             "Unknown files or missing marker. 目录有其他文件或缺少版本标记，已保留原目录。");
        string path=Path.Combine(dir,mark);
        Check(new FileInfo(path).Length<100,"Unknown version. 版本无法识别。");
        string id=File.ReadAllText(path);
        Check(id==Build.Id||id==Build.Prior,"Unsupported version. 不能覆盖其他版本。");
        return id;
    }
    static void Verify(string dir,string id) {
        Check(Owner(dir)==id,"Unexpected version. 版本不符。");
        var hashes=id==Build.Id?Build.Hashes:Build.Old;
        for(int i=0;i<Build.Files.Length;i++)
            Check(Digest(Path.Combine(dir,Build.Files[i]))==hashes[i],"File mismatch. 文件损坏，请修复。");
    }
    static void Retry(Action op) {
        for(int i=0;;i++){
            try{op();return;}
            catch(IOException error){
                int code=error.HResult&0xffff;
                if(i==16||(code!=32&&code!=33&&code!=5))throw;
            }
            catch(UnauthorizedAccessException){if(i==16)throw;}
            Thread.Sleep(150);
        }
    }
    static void Move(string from,string to) {
        Retry(()=>Directory.Move(from,to));
    }
    static void RemoveVerified(string dir,string id) {
        Verify(dir,id);
        foreach(string name in names)Retry(()=>File.Delete(Path.Combine(dir,name)));
        Retry(()=>Directory.Delete(dir,false));
    }
    void Stage(string dir) {
        Check(!Directory.Exists(dir),"Stage busy. 临时目录已存在。");
        Directory.CreateDirectory(dir);
        using(var payload=Assembly.GetExecutingAssembly().GetManifestResourceStream("Payload")){
            Check(Hash(payload)==Build.Archive,"Damaged package. 安装包不完整。");
            payload.Position=0;
            using(var zip=new ZipArchive(payload,ZipArchiveMode.Read)){
                Check(zip.Entries.Count==Build.Files.Length,"Unexpected package. 安装包不符。");
                foreach(string name in Build.Files){
                    var entry=zip.GetEntry(Build.Prefix+name);
                    Check(entry!=null,"Incomplete package. 安装包缺少文件。");
                    using(var src=entry.Open())
                    using(var dest=new FileStream(Path.Combine(dir,name),FileMode.CreateNew,FileAccess.Write,FileShare.None)){
                        src.CopyTo(dest);dest.Flush(true);
                    }
                }
            }
        }
        File.WriteAllText(Path.Combine(dir,mark),Build.Id);
        Verify(dir,Build.Id);
    }
    static bool SaveFile(string name){
        return Regex.IsMatch(name,@"\Aworld(\.slot[1-3])?\.(json|bak[12]|preserved-\d+)\z");
    }
    string Snapshot(bool optional) {
        Plain(saves); Plain(backups);
        if(!Directory.Exists(saves)){
            if(optional)return "";
            throw new IOException("No saves yet. 尚无存档。");
        }
        var list=Files(saves).Where(SaveFile).ToArray();
        if(list.Length==0){
            if(optional)return "";
            throw new IOException("No saves yet. 尚无存档。");
        }
        string id=DateTime.UtcNow.ToString("yyyyMMdd-HHmmss")+"-"+Guid.NewGuid().ToString("N").Substring(0,8);
        string tmp=Path.Combine(backups,".partial-"+id), done=Path.Combine(backups,id);
        Directory.CreateDirectory(tmp);
        var sums=new List<string>();
        foreach(string name in list){
            string src=Path.Combine(saves,name), dest=Path.Combine(tmp,name);
            string hash=Digest(src);
            File.Copy(src,dest,false);
            Check(hash==Digest(dest)&&hash==Digest(src),"Save changed. 存档有变动，备份未完成。");
            sums.Add(hash+"  "+name);
        }
        File.WriteAllLines(Path.Combine(tmp,"SHA256.txt"),sums);
        File.WriteAllText(Path.Combine(tmp,"Version.txt"),Owner(live));
        Directory.Move(tmp,done);
        return done;
    }
    string Restore(string id) {
        Check(Regex.IsMatch(id,@"\A\d{8}-\d{6}-[a-f0-9]{8}\z"),"Choose one backup folder. 请选择一份备份。");
        string source=Path.Combine(backups,id);
        Plain(source);Plain(saves);
        var files=Files(source);
        Check(files.Contains("SHA256.txt")&&files.Contains("Version.txt")&&files.Any(SaveFile),"Missing backup files. 备份不完整。");
        string version=File.ReadAllText(Path.Combine(source,"Version.txt"));
        Verify(live,Build.Id);
        Check(version==Build.Id||version==Build.Prior||version=="","Incompatible backup. 备份版本不兼容。");
        string[] sums=File.ReadAllLines(Path.Combine(source,"SHA256.txt"));
        var list=files.Where(SaveFile).ToArray();
        Check(sums.Length==list.Length&&list.Length+2==files.Length&&list.All(n=>sums.Contains(Digest(Path.Combine(source,n))+"  "+n)),
            "Incomplete or changed backup. 备份已损坏。");
        string stamp=Guid.NewGuid().ToString("N");
        string staged=saves+".restore-"+stamp, retained=saves+".before-"+stamp;
        bool exists=Directory.Exists(saves);
        if(exists)Check(Files(saves).All(SaveFile),"Unexpected save files. 存档目录含其他文件，请先检查。");
        Directory.CreateDirectory(staged);
        foreach(string n in list) {
            string path=Path.Combine(staged,n);
            File.Copy(Path.Combine(source,n),path,false);
            Check(sums.Contains(Digest(path)+"  "+n),"Copy error. 复制失败。");
        }
        string safety=Snapshot(true);
        if(exists)Move(saves,retained);
        try{Move(staged,saves);}
        catch{if(exists&&!Directory.Exists(saves))Move(retained,saves);throw;}
        return "已恢复全部槽位  /  All slots restored\r\n"+safety;
    }
    internal string Apply(string action) {
        using(var gate=new Mutex(false,@"Local\SoulwildGame")){
            bool locked=false;
            try {
                try{locked=gate.WaitOne(0);}catch(AbandonedMutexException){locked=true;}
                Check(locked,"Close Soulwild first. 请先退出游戏。");
                Check(!System.Net.NetworkInformation.IPGlobalProperties.GetIPGlobalProperties().GetActiveTcpListeners().Any(ep=>ep.Port==4390),
                    "Game service busy. 请等待游戏完全退出。");
                Plain(root);Plain(live);Plain(previous);
                if(action=="backup")return Snapshot(false);
                if(action.StartsWith("restore-"))return Restore(action.Substring(8));
                if(action=="check"){Verify(live,Build.Id);return live;}
                Check(action=="install"||action=="remove"||(testing&&action=="fail"),"Unknown operation");
                Directory.CreateDirectory(root);
                if(!Directory.Exists(live)&&Directory.Exists(previous)){
                    Owner(previous);
                    Move(previous,live);
                }
                string old=Owner(live);
                if(action=="remove"){
                    Check(old!="","Not installed. 尚未安装。");
                    Verify(live,old);
                    if(Directory.Exists(previous))RemoveVerified(previous,Owner(previous));
                    string retired=Path.Combine(root,".remove-"+Guid.NewGuid().ToString("N"));
                    Move(live,retired);
                    RemoveVerified(retired,old);
                    if(Files(root).Length==0) Directory.Delete(root,false);
                    return "Game removed. Saves kept. 已移除游戏，存档保留。";
                }
                // Never run a launcher or engine, stop an application, or call a system installation service.
                Snapshot(true);
                string stage=Path.Combine(root,".new-"+Guid.NewGuid().ToString("N"));
                Stage(stage);
                try {
                    if(Directory.Exists(previous)) {
                        string prior=Owner(previous);
                        try{Verify(previous,prior);}
                        catch(IOException){prior="";}
                        catch(InvalidOperationException){prior="";}
                        if(prior=="")Directory.Move(previous,Path.Combine(root,".kept-"+Guid.NewGuid().ToString("N")));
                        else RemoveVerified(previous,prior);
                    }
                    if(old!="")Move(live,previous);
                    try {
                        if(action=="fail")throw new IOException("Interrupted before swap");
                        Move(stage,live);
                    } catch {
                        if(old!=""&&!Directory.Exists(live))Move(previous,live);
                        throw;
                    }
                } finally {
                    if(Directory.Exists(stage))RemoveVerified(stage,Build.Id);
                }
                Verify(live,Build.Id);
                if(old!=""){
                    bool intact=false;
                    try{Verify(previous,old);intact=true;}catch(IOException){}catch(InvalidOperationException){}
                    if(!intact)Directory.Move(previous,Path.Combine(root,".kept-"+Guid.NewGuid().ToString("N")));
                    else if(old==Build.Id)RemoveVerified(previous,old);
                }
                return live;
            }finally{if(locked)gate.ReleaseMutex();}
        }
    }

    static readonly Color Ink=Color.FromArgb(23,57,56), Cream=Color.FromArgb(247,241,215);
    internal Form Window(){
        var f=new Form{Text="灵野  /  Soulwild    •    "+Build.Id,ClientSize=new Size(620,469),BackColor=Ink,
            ForeColor=Cream,Font=new Font("Microsoft YaHei UI",10),FormBorderStyle=FormBorderStyle.FixedDialog,
            StartPosition=FormStartPosition.CenterScreen,MaximizeBox=false,AutoScaleMode=AutoScaleMode.Dpi,
            Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath)};
        Action<string,int,int,float> label=(text,y,height,size)=>f.Controls.Add(new Label{Text=text,
            Location=new Point(26,y), Size=new Size(570,height),Font=new Font(f.Font.FontFamily,size)});
        label("灵野    /    SOULWILD",19,47,21);
        label("风栖群岛      •      WINDREST ISLES       /       "+Build.Id,70,30,10);
        label("请先退出游戏。更新前自动备份存档。游戏需要 WebView2。\nClose the game first. Saves are backed up before updates.\nPlaying requires WebView2. Open Soulwild.exe in the game folder.",110,79,10);
        var status=new TextBox{Text=live,ReadOnly=true,Multiline=true,BackColor=Cream,ForeColor=Ink,BorderStyle=BorderStyle.FixedSingle,
           Location=new Point(26,371),Size=new Size(568,75),ScrollBars=ScrollBars.Vertical};
        f.Controls.Add(status);
        string[] captions={"安装或修复  /  Install or repair","检查文件  /  Verify","备份存档  /  Back up saves","恢复全部槽位  /  Restore saves","打开游戏目录  /  Game folder","备份目录  /  Backups","卸载游戏  /  Uninstall"};
        string[] ops={"install","check","backup","restore","game","backups","remove"};
        bool busy=false;
        f.FormClosing+=(sender,e)=>{if(busy)e.Cancel=true;};
        for(int i=0;i<ops.Length;i++){
            string op=ops[i];
            var btn=new Button{Text=captions[i],Location=new Point(26+(i%2)*288,190+i/2*44),Size=new Size(280,39),
                FlatStyle=FlatStyle.Flat,BackColor=i==0?Color.FromArgb(245,185,107):Cream,ForeColor=Ink};
            btn.FlatAppearance.BorderSize=0;
            btn.Click+=async(sender,e)=>{
                if(busy)return;
                if(op=="remove"&&MessageBox.Show(f,"移除游戏，保留存档与备份？\nRemove the game and keep saves and backups?",
                    "Soulwild",MessageBoxButtons.YesNo,MessageBoxIcon.Question,MessageBoxDefaultButton.Button2)!=DialogResult.Yes)return;
                string task=op;
                if(op=="restore"){
                    using(var picker=new FolderBrowserDialog{SelectedPath=backups,ShowNewFolderButton=false,
                        Description="选择一个时间戳目录  /  Pick a dated backup folder (UTC)"}){
                        if(picker.ShowDialog(f)!=DialogResult.OK)return;
                        if(!String.Equals(Path.GetDirectoryName(picker.SelectedPath),backups,StringComparison.OrdinalIgnoreCase)){
                            status.Text="请选择备份目录内的一份备份。 / Choose one snapshot inside Backups.";return;
                        }
                        string id=Path.GetFileName(picker.SelectedPath);
                        if(MessageBox.Show(f,id+"\n备份当前存档，然后恢复全部槽位？\nBack up current saves and restore ALL slots?",
                            "Soulwild",MessageBoxButtons.YesNo,MessageBoxIcon.Question,MessageBoxDefaultButton.Button2)!=DialogResult.Yes)return;
                        task="restore-"+id;
                    }
                }
                busy=true;status.Text="正在处理…  /  Working…";
                foreach(var b in f.Controls.OfType<Button>())b.Enabled=false;
                try{
                    if(op=="game"||op=="backups"){
                        string dir=op=="game"?live:backups;
                        Plain(dir);
                        Check(Directory.Exists(dir),"Folder not created yet. 尚未创建目录。");
                        Process.Start(new ProcessStartInfo(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Windows),"explorer.exe"),"\""+dir+"\""){UseShellExecute=false});
                        status.Text=dir;
                    }else status.Text="完成  /  Done\r\n"+await System.Threading.Tasks.Task.Run(()=>Apply(task));
                }catch(Exception ex){status.Text="未完成  /  Failed\r\n"+ex.Message;}
                finally{busy=false;foreach(var b in f.Controls.OfType<Button>())b.Enabled=true;}
            };
            f.Controls.Add(btn);
        }
        return f;
    }
    [STAThread] static int Main(string[] args) {
        if(args.Length!=0){
            try{
                Check(args.Length==3&&args[0]=="--isolated"&&Regex.IsMatch(args[1],@"\Asw-portable-[0-9a-f]{32}\z"),"Test arguments");
                string dir=Path.Combine(Path.GetTempPath(),args[1]);
                Plain(dir);
                Check(File.ReadAllText(Path.Combine(dir,".qa"))==args[1],"Unknown test root");
                new Manager(dir,true).Apply(args[2]);return 0;
            }catch(Exception error){Console.Error.WriteLine(error.GetType().Name+" "+error.Message);return 9;}
        }
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);
        try{
            string folder=Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
            Check(String.Equals(folder,Environment.GetEnvironmentVariable("LOCALAPPDATA"),StringComparison.OrdinalIgnoreCase),
                "Local data directory mismatch. 本地数据目录不一致。");
            Application.Run(new Manager(folder,false).Window());
        }catch(Exception e){MessageBox.Show(e.Message,"Soulwild");return 1;}
        return 0;
    }
}
