using Steamworks;
using Steamworks.Data;
using System.Text.Json;
using System.Net.Http.Json;

namespace Soulwild;

internal sealed class Awards {
    internal static readonly string[] Catalog = {
        "FIRST_CHOICE","LANDFALL","TWELVE","NEW_LIFE","TRADE_WINDS",
        "FIVE_TOWNS","DELVER","FIVE_CROWNS","LONG_TIDE","DEEP_LIGHT","CAVE_SMITH","CAVE_GIFT","THREE_DEPTHS","CHARTERED","NINE_BEACONS","RUBBING","LIFELINE","KEEP_WORD","BUILDER","UNDERTOW","NEW_SEASON","PORT_CALL","REOPEN","STORM_RUN","REFUGE","LESSON","THREE_GENERATIONS","GRADUATE","HEIR","MEDIATOR","EMBASSY","COMMONWEALTH","METROPOLIS","FIELD_MEDIC","MASTERWORK","VETERAN","SUPPLY_ORDER","PUBLIC_WORK","ALL_CAUSES","TWO_WAYS"
    };
    readonly HashSet<string> known = new(), pending = new(), writing = new();
    public void Observe(IEnumerable<string> earned) {
        foreach(var id in earned)
            if(Catalog.Contains(id) && !known.Contains(id)) pending.Add(id);
    }
    public bool Flush(Func<string,bool> state,Func<string,bool> trigger,Func<bool> store) {
        if(writing.Count!=0)return false;
        foreach(var id in pending.ToArray()) {
            if(state(id)&&!dirty.Contains(id)) {known.Add(id);pending.Remove(id);}
            else if(trigger(id)) writing.Add(id);
        }
        if(writing.Count==0)return false;
        if(store())return true;
        Complete(false);
        return false;
    }
    // SetAchievement updates the local cache immediately. On failure keep
    // the dirty set separate so a cached true cannot masquerade as a commit.
    readonly HashSet<string> dirty = new();
    public void Complete(bool success) {
        foreach(var id in writing) {
            if(success){known.Add(id);dirty.Remove(id);pending.Remove(id);}
            else dirty.Add(id);
        }
        writing.Clear();
    }
    // Cache only unconfirmed catalog IDs. Store outside saves so account
    // snapshots never enter an unrelated profile or a cloud file pattern.
    internal string[] Pending() => Catalog.Where(pending.Contains).ToArray();
    internal void Restore(string path){
        try{
            if(!File.Exists(path))return;
            var file=new FileInfo(path);
            if(file.Length>4096||file.Attributes.HasFlag(FileAttributes.ReparsePoint))return;
            var ids=JsonSerializer.Deserialize<string[]>(File.ReadAllBytes(path));
            // A prior process may have updated Steam's local cache but never
            // received confirmation of StoreStats. Re-submit those IDs.
            if(ids!=null){
                Observe(ids);
                dirty.UnionWith(pending);
            }
        }catch(Exception ex) when(ex is IOException or UnauthorizedAccessException or JsonException){}
    }
    internal bool Persist(string path){
        string? tmp=null;
        try {
            var next=Pending();
            if(next.Length==0){
                if(File.Exists(path))File.Delete(path);
                return true;
            }
            Directory.CreateDirectory(Path.GetDirectoryName(path)!);
            tmp=path+"."+Guid.NewGuid().ToString("N")+".tmp";
            using(var stream=new FileStream(tmp,FileMode.CreateNew,FileAccess.Write,FileShare.None)){
                JsonSerializer.Serialize(stream,next);
                stream.Flush(true);
            }
            File.Move(tmp,path,true);
            tmp=null;
            return true;
        }catch(Exception ex) when(ex is IOException or UnauthorizedAccessException){return false;}
        finally{
            if(tmp!=null)try{File.Delete(tmp);}catch(IOException){}catch(UnauthorizedAccessException){}
        }
    }
    internal static bool DiskCheck() {
        var home=Directory.CreateTempSubdirectory("sw-queue-");
        try{
            string path=Path.Combine(home.FullName,"101","pending.json");
            string other=Path.Combine(home.FullName,"202","pending.json");
            var first=new Awards();
            first.Observe(new[]{"ALL_CAUSES","DELVER","BAD","DELVER"});
            if(!first.Flush(_=>false,_=>true,()=>true)||!first.Persist(path))return false;
            var retry=new Awards();
            retry.Restore(other);
            if(retry.Pending().Length!=0)return false;
            retry.Restore(path);
            if(!retry.Pending().SequenceEqual(new[]{"DELVER","ALL_CAUSES"}))return false;
            if(!retry.Flush(_=>true,_=>true,()=>true))return false;
            retry.Complete(true);
            if(!retry.Persist(path)||File.Exists(path))return false;
            File.WriteAllText(path,"{");
            retry.Restore(path);
            File.WriteAllText(path,"[\"BAD\",\"TWELVE\"]");
            retry.Restore(path);
            return retry.Pending().SequenceEqual(new[]{"TWELVE"});
        } finally {home.Delete(true);}
    }
    internal static bool Check() {
        if(Catalog.Length!=40 || Catalog.Distinct().Count()!=40 || !DiskCheck())return false;
        var q=new Awards();
        int sets=0,stores=0;
        bool flush()=>q.Flush(id=>id=="TWELVE"||sets>0,id=>{sets++;return true;},()=>++stores>1);
        q.Observe(new[]{"TWELVE","BAD","DELVER","DELVER"});
        if(flush()||!flush()||flush())return false;
        q.Complete(false);
        if(!flush())return false;
        q.Complete(true);
        q.Observe(new[]{"DELVER"});
        return !flush()&&sets==3&&stores==3&&q.known.SetEquals(new[]{"TWELVE","DELVER"});
    }
}

internal sealed class SteamBridge : IDisposable {
    readonly System.Windows.Forms.Timer timer=new(){Interval=125};
    readonly HttpClient http=new(new HttpClientHandler{UseProxy=false,AllowAutoRedirect=false}){
        Timeout=TimeSpan.FromSeconds(2),MaxResponseContentBufferSize=4096};
    readonly Awards awards=new();
    bool started,stats,reading,disposed;
    long poll,refresh,storeDeadline;
    public uint Account {get;private set;}
    public SteamBridge() {
        var path=Path.Combine(AppContext.BaseDirectory,"soulwild.steam.json");
        if(!File.Exists(path))return;
        try {
            using var config=JsonDocument.Parse(File.ReadAllText(path));
            uint app=config.RootElement.GetProperty("appId").GetUInt32();
            if(app==0||app==480||Environment.GetEnvironmentVariable("SteamAppId")!=app.ToString())return;
            SteamClient.Init(app,false);
            started=true;
            if(!SteamClient.IsValid||!SteamApps.IsSubscribed||SteamClient.AppId.Value!=app)return;
            Account=SteamClient.SteamId.AccountId;
            if(Account==0)return;
            SteamUserStats.OnUserStatsReceived+=Received;
            SteamUserStats.OnUserStatsStored+=Stored;
            timer.Tick+=Tick;
        } catch(Exception){ Account=0; }
    }
    string? cache;
    string[] persisted=Array.Empty<string>();
    void SavePending(){
        if(cache==null)return;
        var next=awards.Pending();
        if(!persisted.SequenceEqual(next)&&awards.Persist(cache))persisted=next;
    }
    public void Ready(){
        if(Account==0)return;
        // Boot invokes this after the save root preflight has validated the profile.
        var local=Environment.GetEnvironmentVariable("LOCALAPPDATA");
        if(!string.IsNullOrEmpty(local)){
            cache=Path.Combine(local,"Soulwild","steam",Account.ToString(),"achievements.pending.json");
            awards.Restore(cache);
            persisted=awards.Pending();
        }
        timer.Start();
    }
    void Received(SteamId id,Result result){
        if(id.Value==SteamClient.SteamId.Value)stats=result==Result.OK;
    }
    void Stored(Result result){
        awards.Complete(result==Result.OK);
        SavePending();
        storeDeadline=0;
        if(result!=Result.OK){stats=false;refresh=Environment.TickCount64+30000;}
    }
    async void Tick(object? sender,EventArgs e){
        try {
            SteamClient.RunCallbacks();
            if(!SteamClient.IsValid||SteamClient.SteamId.AccountId!=Account){timer.Stop();return;}
            long now=Environment.TickCount64;
            if(storeDeadline!=0 && now>storeDeadline)Stored(Result.Fail);
            if(!stats&&now>=refresh&&SteamClient.IsLoggedOn){
                refresh=now+30000;
                SteamUserStats.RequestCurrentStats();
            }
            if(reading||now<poll)return;
            poll=now+3000;
            reading=true;
            try {
                var earned=await http.GetFromJsonAsync<string[]>("http://127.0.0.1:4390/achievements");
                if(disposed||!timer.Enabled||SteamClient.SteamId.AccountId!=Account)return;
                awards.Observe(earned??Array.Empty<string>());
                SavePending();
                if(stats&&SteamClient.IsLoggedOn&&awards.Flush(
                    id=>new Achievement(id).State,
                    id=>new Achievement(id).Trigger(false),SteamUserStats.StoreStats))
                    storeDeadline=Environment.TickCount64+30000;
                SavePending();
            } finally {reading=false;}
        }catch(HttpRequestException){}catch(OperationCanceledException){}catch(JsonException){}
        catch(Exception){if(!disposed)timer.Stop();}
    }
    public void Dispose(){
        disposed=true;
        SavePending();
        timer.Dispose();
        http.Dispose();
        if(!started)return;
        SteamUserStats.OnUserStatsReceived-=Received;
        SteamUserStats.OnUserStatsStored-=Stored;
        SteamClient.Shutdown();
    }
}
