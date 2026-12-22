using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;
using System.Globalization;

namespace Soulwild;

// All operations run before Engine.exe, under the launcher's existing game mutex.
// Never accept an arbitrary path, copy a link, or overwrite an existing snapshot.
internal sealed class SaveVault {
    readonly string home, saves, vault, pending, account, version;
    static readonly Regex Entry = new(@"\Aworld(?:\.slot[1-3])?\.(?:json|bak[12]|season-[0-9]{1,39}\.json|preserved-[0-9]{1,39}|trial\.json|metrics\.jsonl)(?:\.pending)?\z");
    static readonly Regex Id = new(@"\A(auto|manual|before)-[0-9]{1,5}\.[0-9]{1,5}\.[0-9]{1,5}-[0-9]{8}-[0-9]{6}-[0-9a-f]{32}\z");
    static void Require(bool condition) {
        if(!condition)throw new InvalidDataException("Save snapshot check failed.");
    }
    static FileAttributes? Attributes(string path) {
        try { return File.GetAttributes(path); }
        catch(FileNotFoundException){ return null; }
        catch(DirectoryNotFoundException){ return null; }
    }
    static bool Present(string path,bool dir) {
        var attr=Attributes(path);
        if(attr==null)return false;
        Require((attr.Value & (FileAttributes.Directory|FileAttributes.ReparsePoint|FileAttributes.Device))==
                (dir ? FileAttributes.Directory : 0));
        return true;
    }
    static void Folder(string path) {
        if(!Present(path,true))Directory.CreateDirectory(path);
        Require(Present(path,true));
    }
    public SaveVault(string local,uint owner) {
        Require(Path.IsPathFullyQualified(local)&&Present(local,true));
        version=typeof(SaveVault).Assembly.GetName().Version!.ToString(3);
        account=owner.ToString(CultureInfo.InvariantCulture);
        home=Path.Combine(local,"Soulwild");
        Present(home,true);
        Require(Attributes(Path.Combine(home,"restore.pending"))==null);
        if(owner!=0) {
            home=Path.Combine(home,"steam");
            Present(home,true);
            home=Path.Combine(home,account);
            Present(home,true);
        }
        saves=Path.Combine(home,"saves");
        vault=Path.Combine(home,"Snapshots");
        pending=Path.Combine(home,"snapshot.pending");
        Present(vault,true);
        Present(saves,true);
    }
    string NewId(string mode)=>mode+"-"+version+"-"+DateTime.UtcNow.ToString("yyyyMMdd-HHmmss",CultureInfo.InvariantCulture)+"-"+Guid.NewGuid().ToString("N");
    string Root(string id) {
        Require(Id.IsMatch(id));
        return Path.Combine(vault,id);
    }
    static string[] Files(string path) {
        Require(Present(path,true));
        var files=Directory.GetFileSystemEntries(path);
        Array.Sort(files,StringComparer.Ordinal);
        foreach(var file in files)
            Require(Entry.IsMatch(Path.GetFileName(file))&&Present(file,false));
        return files;
    }
    static byte[] Summary(string path) {
        var result=new StringBuilder();
        foreach(string src in Files(path)){
            using var f=File.OpenRead(src);
            result.Append(Convert.ToHexString(SHA256.HashData(f))).Append(' ').Append(Path.GetFileName(src)).Append('\n');
        }
        return Encoding.ASCII.GetBytes(result.ToString());
    }
    static void Write(string path,byte[] bytes) {
        using var f=new FileStream(path,FileMode.CreateNew,FileAccess.Write,FileShare.None);
        f.Write(bytes);f.Flush(true);
    }
    static void Copy(string src,string dst) {
        Require(Attributes(dst)==null);
        Folder(dst);
        foreach(string path in Files(src)) {
            using var input=File.OpenRead(path);
            using var output=new FileStream(Path.Combine(dst,Path.GetFileName(path)),FileMode.CreateNew,FileAccess.Write,FileShare.None);
            input.CopyTo(output);output.Flush(true);
        }
    }
    byte[] Manifest(string id,byte[] payload)=>Encoding.ASCII.GetBytes("Soulwild 1\n"+account+"\n"+id+"\n").Concat(payload).ToArray();
    byte[] Inspect(string root,string id) {
        Require(Present(root,true)&&Directory.GetFileSystemEntries(root).Length==2);
        string stamp=Path.Combine(root,"sha256.txt");
        Require(Present(stamp,false));
        byte[] payload=Summary(Path.Combine(root,"saves"));
        byte[] expected=Manifest(id,payload);
        Require(new FileInfo(stamp).Length==expected.Length&&File.ReadAllBytes(stamp).SequenceEqual(expected));
        return payload;
    }
    public int Verify(string id)=>Inspect(Root(id),id).Count(b=>b==10);
    public IEnumerable<string> List() {
        if(!Present(vault,true))return Array.Empty<string>();
        return Directory.EnumerateDirectories(vault).Select(p=>Path.GetFileName(p)!)
            .Where(n=>Id.IsMatch(n)).OrderByDescending(n=>n.Split('-')[2]+n.Split('-')[3],StringComparer.Ordinal).ToArray();
    }
    public string Capture(bool automatic=false) {
        Require(!Interrupted);
        if(!Present(saves,true))return "";
        if(automatic&&List().Any(n=>n.StartsWith("auto-"+version+"-",StringComparison.Ordinal)&&Usable(n)))return "";
        var payload=Summary(saves);
        if(payload.Length==0)return "";
        Folder(vault);
        string id=NewId(automatic?"auto":"manual");
        string temp=Path.Combine(vault,"copy-"+Guid.NewGuid().ToString("N"));
        Folder(temp);
        Copy(saves,Path.Combine(temp,"saves"));
        Write(Path.Combine(temp,"sha256.txt"),Manifest(id,payload));
        Require(Inspect(temp,id).SequenceEqual(payload)&&Summary(saves).SequenceEqual(payload));
        Directory.Move(temp,Root(id));
        Require(Verify(id)>0);
        return id;
    }
    bool Usable(string id) {
        try {return Verify(id)>0;}
        catch(Exception e) when(e is IOException or InvalidDataException or UnauthorizedAccessException){return false;}
    }
    public bool Interrupted=>Present(pending,false);
    // Journal the restore only after staging and rechecking both images.
    // The previous directory becomes its own verified backup. No files are removed.
    public void Restore(string id,Action<int>? checkpoint=null) {
        Require(!Interrupted);
        var desired=Inspect(Root(id),id);
        Require(desired.Length>0);
        string prior=NewId("before");
        string retained=Root(prior),original=Path.Combine(retained,"saves");
        string staged=Path.Combine(home,"incoming-"+prior);
        bool existed=Present(saves,true);
        byte[] previous=existed?Summary(saves):Array.Empty<byte>();
        if(existed&&previous.SequenceEqual(desired))return;
        Copy(Path.Combine(Root(id),"saves"),staged);
        Require(Summary(staged).SequenceEqual(desired));
        if(existed){
            Folder(retained);
            Write(Path.Combine(retained,"sha256.txt"),Manifest(prior,previous));
            Require(Summary(saves).SequenceEqual(previous));
        }
        string temp=pending+"-"+Guid.NewGuid().ToString("N");
        Write(temp,Encoding.ASCII.GetBytes(id+"\n"+prior+"\n"+(existed?"1":"0")));
        File.Move(temp,pending);
        checkpoint?.Invoke(1);
        if(existed)Directory.Move(saves,original);
        checkpoint?.Invoke(2);
        if(existed)Require(Inspect(retained,prior).SequenceEqual(previous));
        Directory.Move(staged,saves);
        checkpoint?.Invoke(3);
        Require(Summary(saves).SequenceEqual(desired));
        File.Delete(pending);
    }
    public void Resume() {
        Require(Interrupted&&new FileInfo(pending).Length<256);
        var parts=File.ReadAllText(pending).Split('\n');
        Require(parts.Length==3&&(parts[2]=="1"||parts[2]=="0"));
        string id=parts[0],prior=parts[1];
        Require(Id.IsMatch(prior)&&prior.StartsWith("before-",StringComparison.Ordinal)&&id!=prior);
        bool existed=parts[2]=="1";
        var desired=Inspect(Root(id),id);
        Require(desired.Length>0);
        string retained=Root(prior),original=Path.Combine(retained,"saves");
        string staged=Path.Combine(home,"incoming-"+prior);
        if(Present(staged,true)){
            Require(Summary(staged).SequenceEqual(desired));
            if(existed){
                Require(Present(retained,true));
                if(Present(original,true)){
                    Require(!Present(saves,true));
                    Inspect(retained,prior);
                }else{
                    var stamp=Path.Combine(retained,"sha256.txt");
                    var expected=Manifest(prior,Summary(saves));
                    Require(Present(stamp,false)&&new FileInfo(stamp).Length==expected.Length&&File.ReadAllBytes(stamp).SequenceEqual(expected));
                    Directory.Move(saves,original);
                    Inspect(retained,prior);
                }
            }
            Directory.Move(staged,saves);
        }
        if(existed)Inspect(retained,prior);
        Require(Summary(saves).SequenceEqual(desired));
        File.Delete(pending);
    }
}
