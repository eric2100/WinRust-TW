using System;
using System.IO;
using System.Diagnostics;
using System.Windows.Forms;
using System.Security.Principal;
using System.Threading.Tasks;

partial class CalendarWindow {
 static readonly string UpdatePrefix="calendar-"+Updates.Repo.Split('/')[1]+"-";
 ToolStripMenuItem checkUpdates,autoInstall,daily;
 NotifyIcon trayIcon;
 bool checking,installing;
 DateTime nextPoll;
 static bool Admin(){
  using(var id=WindowsIdentity.GetCurrent())return new WindowsPrincipal(id).IsInRole(WindowsBuiltInRole.Administrator);
 }
 ToolStripMenuItem Preference(string title,string key,bool initial){
  var item=new ToolStripMenuItem(title);
  item.Checked=ReadLocal(UpdatePrefix+key,initial?"1":"0")=="1";
  item.Click+=delegate{
   try{
    Save(UpdatePrefix+key,item.Checked?"0":"1");item.Checked=!item.Checked;
    autoInstall.Enabled=daily.Checked;nextPoll=DateTime.MinValue;
   }catch(Exception){MessageBox.Show("無法儲存萬年曆更新設定。");}
  };
  return item;
 }
 void History(string message){
  try{
   var text=DateTime.Now.ToString("yyyy/MM/dd HH:mm")+"  "+message+Environment.NewLine+ReadLocal(UpdatePrefix+"history","");
   Save(UpdatePrefix+"history",text.Substring(0,Math.Min(text.Length,8000)));
  }catch(IOException){}catch(UnauthorizedAccessException){}
 }
 protected override bool ProcessCmdKey(ref Message msg,Keys key){
  if(key==(Keys.Control|Keys.U)&&!installing){UpdateOptions();return true;}
  return base.ProcessCmdKey(ref msg,key);
 }
 void UpdateOptions(){
  using(var dlg=new Form{Text="萬年曆更新與紀錄",Font=new System.Drawing.Font("Microsoft JhengHei UI",12),
    ClientSize=new System.Drawing.Size(640,478),StartPosition=FormStartPosition.CenterScreen,AutoScroll=true,
    BackColor=System.Drawing.Color.White,ForeColor=ink}){
   var at=ReadLocal(UpdatePrefix+"time","09:00");
   Lab(dlg,20,12,220,45,"每天檢查時間（24 小時制）",12,ink);
   var time=Add(dlg,new TextBox{AccessibleName="每天檢查時間，24 小時制，例如 09:30",AutoSize=false,MaxLength=5},270,12,110,46,at);
   var skip=ReadLocal(UpdatePrefix+"skip","");
   var clear=Add(dlg,new CheckBox{Enabled=skip!=""},20,65,595,46,skip==""?"目前沒有略過的版本":"取消略過 "+skip);
   Lab(dlg,20,116,590,40,"更新紀錄與版本說明",13,ink);
   var text="版本 "+Updates.Current+"  以 WinRust 0.8.8 為基礎，末碼為私人版修訂次數。"+Environment.NewLine+
    ReadLocal(UpdatePrefix+"history","")+Environment.NewLine+ReadLocal(UpdatePrefix+"notes","");
   var history=Add(dlg,new TextBox{AccessibleName="更新紀錄與版本說明",ReadOnly=true,Multiline=true,
    ScrollBars=ScrollBars.Vertical,BackColor=System.Drawing.Color.White,ForeColor=ink},20,160,600,232,text);
   history.Anchor=AnchorStyles.Top|AnchorStyles.Bottom|AnchorStyles.Left|AnchorStyles.Right;
   var cancel=Btn(dlg,340,409,130,48,"取消",dlg.Close);
   var save=Btn(dlg,485,409,135,48,"儲存",delegate{
    if(!Updates.AtTime(time.Text,"",DateTime.Today.AddDays(1).AddTicks(-1))){
     MessageBox.Show(dlg,"請輸入 00:00 至 23:59，例如 09:30。");time.Focus();return;
    }
    try{
     Save(UpdatePrefix+"time",time.Text);
     if(clear.Checked)Save(UpdatePrefix+"skip","");
     nextPoll=DateTime.MinValue;dlg.Close();
    }catch(Exception){MessageBox.Show(dlg,"設定無法儲存，請檢查資料夾權限。");}
   });
   foreach(var btn in new[]{save,cancel}){
    btn.Anchor=AnchorStyles.Bottom|AnchorStyles.Right;Outline(btn);Style(btn,jade,System.Drawing.Color.White);
    btn.AccessibleName=btn.Text;
   }
   dlg.MinimumSize=dlg.Size;
   if(testing){
    var normal=dlg.Size;
    dlg.Scale(new System.Drawing.SizeF(2f,2f));
    if(time.Width<200||time.Bounds.IntersectsWith(history.Bounds)||save.Bounds.IntersectsWith(cancel.Bounds))
     throw new Exception("update options zoom");
    dlg.Scale(new System.Drawing.SizeF(.5f,.5f));dlg.Size=normal;
   }
   dlg.CancelButton=cancel;dlg.AcceptButton=save;
   clear.AccessibleName=clear.Text;
   if(testing)dlg.Shown+=delegate{
    time.Focus();
    if(time.Height<44||time.AccessibilityObject.Role!=AccessibleRole.Text||
       String.IsNullOrWhiteSpace(history.AccessibilityObject.Name)||
       !dlg.SelectNextControl(time,true,true,true,true)||dlg.ActiveControl!=clear){
     dlg.Close();return;
    }
    Shot(dlg,"update-options.png");
    time.Text="11:45";clear.Checked=true;save.PerformClick();
   };
   dlg.ShowDialog();
  }
 }
 void AddUpdates(ToolStripMenuItem root){
  var options=new ToolStripMenuItem("檢查時間與更新紀錄…（Ctrl+U）");
  options.Click+=delegate{UpdateOptions();};
  var previous=Updates.Previous(Application.ExecutablePath);
  var restore=new ToolStripMenuItem(previous==""?"尚無可還原的版本":"還原上一版 "+previous){Enabled=previous!=""};
  restore.Click+=delegate{CheckRelease(true,previous);};
  root.DropDownItems.AddRange(new ToolStripItem[]{new ToolStripSeparator(),options,new ToolStripSeparator(),restore});
  root.DropDown.Font=new System.Drawing.Font("Microsoft JhengHei UI",12);
  foreach(ToolStripItem item in root.DropDownItems)if(item is ToolStripMenuItem){
   item.AutoSize=false;item.Size=new System.Drawing.Size(385,46);item.AccessibleName=item.Text;
  }
 }
 void UpdateMenu(ContextMenuStrip menu){
  var root=new ToolStripMenuItem("萬年曆更新  ·  "+Updates.Current);
  checkUpdates=new ToolStripMenuItem("立即檢查 GitHub 更新");
  checkUpdates.Click+=delegate{CheckRelease(true);};
  daily=Preference("每天檢查新版","daily",true);
  autoInstall=Preference("自動安裝已驗證的新版","install",false);
  autoInstall.Enabled=daily.Checked;
  root.DropDownItems.AddRange(new ToolStripItem[]{checkUpdates,daily,autoInstall});
  AddUpdates(root);
  menu.Items.Insert(1,root);
  foreach(ToolStripItem item in menu.Items){
   item.AccessibleName=item.Text;item.AutoSize=false;item.Size=new System.Drawing.Size(276,46);
  }
 }
 void PollRelease(){
  if(DateTime.UtcNow<nextPoll||checking||!daily.Checked)return;
  nextPoll=DateTime.UtcNow.AddSeconds(30);
  if(Updates.AtTime(ReadLocal(UpdatePrefix+"time","09:00"),ReadLocal(UpdatePrefix+"day",""),DateTime.Now)){
   nextPoll=DateTime.UtcNow.AddHours(1);CheckRelease(false);
  }
 }
 void ReportUpdate(bool manual,string text){
  if(manual)MessageBox.Show(text,"萬年曆更新");
  else if(trayIcon!=null)trayIcon.ShowBalloonTip(8000,"萬年曆更新",text,ToolTipIcon.Info);
 }
 async void CheckRelease(bool manual,string restore=null){
  if(checking||testing)return;
  checking=true;checkUpdates.Enabled=false;
  try{
   var version=Updates.Current;
   if(restore!=null){
    version=new PrivateVersion(restore);
    if(MessageBox.Show("要還原至 "+version+" 並重新啟動萬年曆嗎？設定與釘選會保留。","還原萬年曆",
      MessageBoxButtons.YesNo,MessageBoxIcon.Question,MessageBoxDefaultButton.Button2)!=DialogResult.Yes)return;
   }else{
    var release=await Task.Run(()=>Updates.Fetch());
    version=release.Number();
    if(IsDisposed)return;
    if(manual)History("檢查 GitHub，最新正式版 "+version);
    Save(UpdatePrefix+"day",DateTime.Now.ToString("yyyy-MM-dd",System.Globalization.CultureInfo.InvariantCulture));
    var notes=(release.body??"").Trim();
    if(notes.Length>4000)notes=notes.Substring(0,4000);
    Save(UpdatePrefix+"notes","GitHub "+version+Environment.NewLine+notes);
    if(version<=Updates.Current){
     if(manual)ReportUpdate(true,"目前使用 "+Updates.Current+"，GitHub 尚無較新的正式版。");
     return;
    }
    if(Updates.Skip(version,ReadLocal(UpdatePrefix+"skip",""),manual)||(!manual&&!daily.Checked))return;
    string title="萬年曆 "+version+" 已推出。";
    if(!manual&&(!autoInstall.Checked||Visible||(Installed()&&!Admin()))){
     ReportUpdate(false,title+"請從常駐圖示選擇「立即檢查 GitHub 更新」。");return;
    }
    if(manual){
     var answer=MessageBox.Show(title+"\n"+notes.Substring(0,Math.Min(320,notes.Length))+
      "\n\n是：備份並安裝，完成後重啟\n否：略過這一版\n取消：稍後決定","萬年曆更新",
      MessageBoxButtons.YesNoCancel,MessageBoxIcon.Question,MessageBoxDefaultButton.Button3);
     if(answer==DialogResult.No){Save(UpdatePrefix+"skip",version.ToString());History("略過 "+version);}
     if(answer!=DialogResult.Yes)return;
    }
   }
   bool dialog=false;
   foreach(Form f in Application.OpenForms)if(f!=this&&f.Visible)dialog=true;
   if(dialog||!Enabled){
    ReportUpdate(manual,"請先關閉編輯視窗或提醒，再檢查更新。");return;
   }
   installing=true;Enabled=false;trayIcon.ContextMenuStrip.Enabled=false;
   var exe=Application.ExecutablePath;
   var start=new ProcessStartInfo(exe,(restore==null?"--calendar-update ":"--calendar-restore ")+version){
    WorkingDirectory=Path.GetDirectoryName(exe),UseShellExecute=true};
   if(Installed()&&!Admin())start.Verb="runas";
   using(var worker=Process.Start(start)){
    await Task.Run(()=>worker.WaitForExit());
    if(worker.ExitCode!=0)throw new IOException();
   }
   History((restore==null?"更新":"還原")+" "+Updates.Current+" → "+version);
   if(restore!=null){try{Save(UpdatePrefix+"skip",Updates.Current.ToString());}catch(IOException){}catch(UnauthorizedAccessException){}}
   var resume=new ProcessStartInfo(exe,Visible?"--resume":"--resume-tray"){UseShellExecute=false};
   Process.Start(resume);
   trayIcon.Visible=false;Application.ExitThread();
  }catch(Exception){
   History(installing?"安裝或還原失敗":"未能完成檢查");
   if(!IsDisposed)ReportUpdate(manual,installing?"更新未完成。請確認原版仍可啟動，並檢查安裝目錄的 .bak 備份。":
    "無法取得 GitHub 更新，請檢查網路或儲存庫存取權限。");
  }finally{
   if(!IsDisposed){
    if(installing){Enabled=true;trayIcon.ContextMenuStrip.Enabled=true;}
    installing=false;checking=false;checkUpdates.Enabled=true;
   }
  }
 }
 static int UpdateEntry(string[] args){
  try{
   if(args[0]=="--calendar-probe"){
    if(args[1]!=Updates.Current.ToString())return 11;
    testing=true;
    using(var w=new CalendarWindow()){
     w.MoveTo(new DateTime(2026,12,22));
     return w.summary.Text.Contains("冬月十四")&&w.items.Count>=100?0:12;
    }
   }
   if(args[0]=="--calendar-restore"){Updates.Restore(Application.ExecutablePath,args[1]);return 0;}
   var release=Updates.Fetch();
   if(args[1]!=release.Number().ToString())return 13;
   release.Apply(Application.ExecutablePath);return 0;
  }catch{return 14;}
 }
}
