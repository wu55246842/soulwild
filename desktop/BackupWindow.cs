namespace Soulwild;

// Standalone launcher entry. No WebView, API key or game process is needed.
internal sealed class BackupWindow:Form {
    const string Problem="Could not verify the files. Keep all copies. Check space, file permissions and unexpected files in saves. Close any other engine and try again.\n无法核对文件，请保留所有副本。检查空间、读写权限和存档目录的额外文件。关闭其他引擎后重试。";
    readonly SaveVault vault;
    readonly ListBox list=new(){Dock=DockStyle.Fill,HorizontalScrollbar=true};
    readonly Label detail=new(){Dock=DockStyle.Bottom,AutoSize=false,Height=64};
    readonly Button restore=new(){Text="恢复全部槽位  /  Restore all",AutoSize=true,Enabled=false};
    readonly Button copy=new(){Text="立即备份  /  Back up",AutoSize=true};
    readonly Button resume=new(){Text="继续恢复  /  Resume",AutoSize=true};
    public static bool Prepare(string local,uint account,bool open){
        try {
            var vault=new SaveVault(local,account);
            if(open||vault.Interrupted) {
                using var panel=new BackupWindow(vault,account);
                panel.ShowDialog();
                return false;
            }
            vault.Capture(true);
            return true;
        } catch(Exception e) when(IsFailure(e)){
            MessageBox.Show(Problem,"Soulwild",MessageBoxButtons.OK,MessageBoxIcon.Warning);
            return false;
        }
    }
    static bool IsFailure(Exception e)=>e is IOException or InvalidDataException or UnauthorizedAccessException or System.Security.SecurityException or ArgumentException or NotSupportedException;
    public BackupWindow(SaveVault source,uint owner){
        vault=source;
        Text="Soulwild  ·  存档备份  /  Save backups";
        StartPosition=FormStartPosition.CenterScreen;
        MinimumSize=new Size(760,480);
        ClientSize=new Size(760,510);
        Padding=new Padding(18);
        Font=new Font("Segoe UI",11);
        BackColor=Color.FromArgb(16,43,42);
        ForeColor=Color.FromArgb(239,239,217);
        list.BackColor=Color.FromArgb(25,65,62);
        list.ForeColor=ForeColor;
        list.BorderStyle=BorderStyle.None;
        list.IntegralHeight=false;
        detail.ForeColor=Color.FromArgb(255,217,132);
        detail.Padding=new Padding(0,9,0,0);
        var head=new Label{Dock=DockStyle.Top,AutoSize=true,Padding=new Padding(0,0,0,15),
            Text=(owner==0?"本地档  /  Offline":"Steam  "+owner)+
            "\n选择一个备份核对全部文件。恢复会保留当前目录，关闭后重新打开游戏。"+
            "\nSelect a snapshot to verify. Restore keeps the previous folder. Relaunch to play."+
            "\n只恢复自己的备份。Use only your own backups.  ·  UTC"};
        var actions=new FlowLayoutPanel{Dock=DockStyle.Bottom,AutoSize=true,WrapContents=true};
        foreach(var action in new[]{copy,restore,resume}){
            action.FlatStyle=FlatStyle.Flat;
            action.BackColor=Color.FromArgb(255,217,132);
            action.ForeColor=BackColor;
            action.Padding=new Padding(5,3,5,3);
            actions.Controls.Add(action);
        }
        var heading=new Label{Dock=DockStyle.Top,AutoSize=true,
            Font=new Font(Font,FontStyle.Bold),ForeColor=detail.ForeColor,
            Text="存档备份  /  Save backups",Padding=new Padding(0,0,0,8)};
        Controls.AddRange(new Control[]{list,detail,actions,head,heading});
        list.SelectedIndexChanged+=(_,_)=>Run(Inspect,true);
        copy.Click+=(_,_)=>Run(()=>{
            var id=vault.Capture();
            Reload(id);
            if(id=="")detail.Text="没有可备份的内容。  /  Nothing to back up.";
        });
        restore.Click+=(_,_)=>Run(()=>{
            if(list.SelectedItem is not Entry entry||vault.Verify(entry.Id)==0)return;
            if(MessageBox.Show(this,"换回这份备份的全部进度？将保留当前目录。\nRestore all slots and seasons? Your current folder will be retained.\n"+entry,
                Text,MessageBoxButtons.YesNo,MessageBoxIcon.Warning,MessageBoxDefaultButton.Button2)!=DialogResult.Yes)return;
            vault.Restore(entry.Id);
            Done();
        });
        resume.Click+=(_,_)=>Run(()=>{vault.Resume();Done();});
        Reload("");
    }
    void Reload(string focus){
        list.Items.Clear();
        bool pending=vault.Interrupted;
        restore.Enabled=false;
        list.Enabled=copy.Enabled=!pending;
        resume.Enabled=pending;
        detail.Text=pending?"上次恢复中断，请继续恢复。 / Restore interrupted. Choose Resume.":"";
        if(pending)return;
        foreach(var id in vault.List()){
            var entry=new Entry(id);
            list.Items.Add(entry);
            if(id==focus)list.SelectedItem=entry;
        }
        if(list.Items.Count==0)detail.Text="暂无备份。 / No backups yet.";
    }
    void Inspect(){
        restore.Enabled=false;
        if(list.SelectedItem is not Entry entry)return;
        int count=vault.Verify(entry.Id);
        detail.Text=count+" 个文件校验通过  /  files verified\n"+entry;
        restore.Enabled=count>0;
    }
    void Done(){
        Reload("");
        detail.Text="已完成。关闭此窗口后重新打开游戏。 / Done. Close and relaunch to play.";
    }
    void Run(Action action,bool selecting=false){
        try {UseWaitCursor=true;action();}
        catch(Exception e) when(IsFailure(e)){
            restore.Enabled=false;
            detail.Text="校验未通过。 / Verification failed.";
            if(selecting)return;
            MessageBox.Show(this,Problem,Text,MessageBoxButtons.OK,MessageBoxIcon.Warning);
            Close();
        } finally{UseWaitCursor=false;}
    }
    sealed record Entry(string Id){
        public override string ToString(){
            var p=Id.Split('-');
            var kind=p[0] switch {"auto"=>"启动前 / Startup","manual"=>"手动 / Manual",_=>"恢复前 / Before restore"};
            return $"{p[2][..4]}-{p[2][4..6]}-{p[2][6..]}  {p[3][..2]}:{p[3][2..4]}:{p[3][4..]}    v{p[1]}    {kind}    {p[4][..8]}";
        }
    }
}
