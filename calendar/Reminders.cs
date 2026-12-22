using System;
using System.IO;
using System.Linq;
using System.Text;
using System.Drawing;
using System.Windows.Forms;
using System.Collections.Generic;
using Microsoft.Win32;

partial class CalendarWindow {
 static bool testing;
 static string Local(string name){return Path.Combine(testing?Environment.CurrentDirectory:folder,name);}
 static string ReadLocal(string name,string def){
  var p=Local(name);return File.Exists(p)&&new FileInfo(p).Length<512000?File.ReadAllText(p):def;
 }
 static void Save(string name,string value){
  var p=Local(name);Directory.CreateDirectory(Path.GetDirectoryName(p));
  var t=Path.Combine(Path.GetDirectoryName(p),Path.GetRandomFileName());
  File.WriteAllText(t,value,new UTF8Encoding(false));
  if(File.Exists(p))File.Replace(t,p,null);else File.Move(t,p);
 }
 class Entry {
  public int Month,Day;
  public string Name,Note,Leap;
  public bool Enabled,Star;
  public string Line(){return string.Join("\t",Month,Day,Name,Note,Leap,Enabled,Star);}
  public static Entry Parse(string line){
   var a=line.Split('\t');int m,d;
   if(a.Length<3||!int.TryParse(a[0],out m)||!int.TryParse(a[1],out d)||m<1||m>12||d<1||d>30||a[2].Length>24||String.IsNullOrWhiteSpace(a[2]))return null;
   return new Entry{Month=m,Day=d,Name=a[2],Note=a.Length>3?a[3]:"",Leap=a.Length>4?a[4]:"平月",Enabled=a.Length<6||a[5]=="True",Star=a.Length>6&&a[6]=="True"};
  }
 }
 List<Entry> items;
 static string[] months="正 二 三 四 五 六 七 八 九 十 冬 臘".Split(' ');
 static string[] lunarDays="初一 初二 初三 初四 初五 初六 初七 初八 初九 初十 十一 十二 十三 十四 十五 十六 十七 十八 十九 二十 廿一 廿二 廿三 廿四 廿五 廿六 廿七 廿八 廿九 三十".Split(' ');
 static List<Entry> LoadEntries(bool original){
  using(var reader=new StreamReader(typeof(CalendarWindow).Assembly.GetManifestResourceStream("birthdays"),Encoding.UTF8)){
   var source=reader.ReadToEnd();
   if(!original&&!testing)source=ReadLocal("r5-birthdays.tsv",source);
   return source.Split(new[]{'\r','\n'},StringSplitOptions.RemoveEmptyEntries).Select(Entry.Parse).Where(e=>e!=null).ToList();
  }
 }
 bool dark,previous=true,same=true,sound,background=true,onlyStars;
 int eve=1200,morning=480;
 string Options(){return string.Join("|",previous,same,eve,morning,sound,background,dark,onlyStars);}
 void LoadOptions(){
  items=LoadEntries(false);
  if(testing){items.Add(Entry.Parse("3\t23\t測試神明"));items.Add(Entry.Parse("6\t1\t平月測試"));return;}
  var a=ReadLocal("r5-prefs","").Split('|');
  int x,y;
  if(a.Length!=8||!int.TryParse(a[2],out x)||!int.TryParse(a[3],out y)||x<0||y<0||x>=1440||y>=1440)return;
  previous=a[0]=="True";same=a[1]=="True";eve=x;morning=y;sound=a[4]=="True";background=a[5]=="True";dark=a[6]=="True";onlyStars=a[7]=="True";
 }
 string Notice(DateTime date,bool detail=false){
  if(date<min||date>max)return "";
  var r=Row(date);string label=r[0];bool leap=label.Contains("閏");
  int m=Array.IndexOf(months,label.Substring(3).Replace("閏","").Split('月')[0])+1;
  int d=Array.IndexOf(lunarDays,label.Substring(label.Length-2))+1;
  var a=new List<string>();
  if(cfg[0].Contains("T"))a.Add(r[2]);
  if(cfg[0].Contains("G"))foreach(var e in items.Where(e=>e.Enabled&&(!onlyStars||e.Star)&&e.Month==m&&e.Day==d&&(e.Leap=="皆可"||e.Leap==(leap?"閏月":"平月"))).OrderByDescending(e=>e.Star))
   a.Add(e.Name+"聖誕"+(detail&&e.Note!=""?"（"+e.Note+"）":""));
  if(cfg[0].Contains("S"))a.Add(r[5]);
  if(cfg[0].Contains("B")&&(d==1||d==15))a.Add(lunarDays[d-1]+"拜拜");
  a.Add(r[3]);return string.Join("、",a.Where(x=>x!="").Distinct());
 }
 string Due(DateTime now,bool before){
  if(!(before?previous:same))return "";
  var delta=(int)now.TimeOfDay.TotalMinutes-(before?eve:morning);
  if(delta<0||delta>=60)return "";
  return Notice(now.Date.AddDays(before?1:0),true);
 }
 int shown;
 Form popup;
 DateTime snooze=DateTime.MaxValue;
 string message="";
 void CheckAlerts(DateTime now){
  var lines=new List<string>();
  var sent=testing?testSent:ReadLocal("r5-sent","");
  if(!sent.StartsWith(now.ToString("yyyyMMdd")+"|"))sent=now.ToString("yyyyMMdd")+"|";
  foreach(bool before in new[]{false,true}){
   var key=before?"E":"M";
   if(sent.Contains(key))continue;
   var note=Due(now,before);if(note=="")continue;
   var day=now.Date.AddDays(before?1:0);
   lines.Add((before?"明日":"今日")+day.ToString(" M/d  ")+Row(day)[0]+"\r\n"+note);
   sent+=key;
  }
  if(lines.Count>0){
   if(testing)testSent=sent;else Save("r5-sent",sent);
   string extra=string.Join("\r\n\r\n",lines);
   ShowAlert((snooze!=DateTime.MaxValue||popup!=null?message+"\r\n":"")+extra);
  }else if(now>=snooze)ShowAlert(message);
 }
 string testSent="";
 void ShowAlert(string body){
  snooze=DateTime.MaxValue;message=body;
  if(popup!=null)popup.Close();
  var f=popup=new Form{Text="萬年曆提醒",FormBorderStyle=FormBorderStyle.FixedToolWindow,TopMost=true,ShowInTaskbar=false,ClientSize=new Size(410,218),Font=Font,BackColor=cream,StartPosition=FormStartPosition.Manual};
  var area=Screen.PrimaryScreen.WorkingArea;
  f.Location=new Point(area.Right-f.Width-18,area.Bottom-f.Height-18);
  Lab(f,18,10,378,34,"西螺天云宮   /   祭拜提醒",13,jade);
  Add(f,new TextBox{TabStop=false,Multiline=true,ReadOnly=true,ScrollBars=ScrollBars.Vertical,BorderStyle=BorderStyle.None,BackColor=cream,ForeColor=red,Font=new Font("Microsoft JhengHei UI",12)},20,53,370,98,body);
  Btn(f,18,163,119,39,"查看月曆",delegate{ShowMain();MoveTo(DateTime.Today.AddDays(body.StartsWith("明日")?1:0));f.Close();});
  Btn(f,143,163,138,39,"10 分鐘後提醒",delegate{snooze=DateTime.Now.AddMinutes(10);f.Close();});
  Btn(f,287,163,102,39,"關閉",f.Close);
  f.FormClosed+=delegate{popup=null;};
  if(dark)Tint(f);
  f.Show();f.ActiveControl=f.Controls.OfType<Button>().Last();shown++;if(sound&&!testing)System.Media.SystemSounds.Asterisk.Play();
 }
 void UpdateClock(){
  if(testing)return;
  var d=DateTime.Today;var text=Notice(d);bool tomorrow=text=="";
  if(tomorrow)text=Notice(d.AddDays(1));
  var parts=text.Split('、');
  var brief=(tomorrow&&text!=""?"明日":"")+parts[0]+(parts.Length>1?" +"+(parts.Length-1):"");
  var value=d.ToString("yyyyMMdd")+"|"+brief;
  if(ReadLocal("r5-day.txt","")!=value)Save("r5-day.txt",value);
 }
 ContextMenuStrip TrayMenu(Action exit){
  var menu=new ContextMenuStrip();
  menu.Items.Add("開啟萬年曆",null,delegate{ShowMain();});
  menu.Items.Add("結束提醒",null,delegate{exit();});
  UpdateMenu(menu);return menu;
 }
 void ShowMain(){Show();WindowState=FormWindowState.Normal;Activate();}
 static bool Installed(){return string.Equals(Application.ExecutablePath,Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles),@"topbar\almanac.exe"),StringComparison.OrdinalIgnoreCase);}
 void Startup(){
  if(testing)return;
  if(Installed()&&background)return;
  using(var key=Registry.CurrentUser.CreateSubKey(@"Software\Microsoft\Windows\CurrentVersion\Run")){
   if(background)key.SetValue("TianYunGongCalendar", "\""+Application.ExecutablePath+"\" --tray");
   else key.DeleteValue("TianYunGongCalendar",false);
  }
 }
 void Run(bool tray,System.Threading.EventWaitHandle wake){
  if(tray&&!background)return;
  if(!tray){
   try{Startup();}
   catch(UnauthorizedAccessException){MessageBox.Show("無法加入登入啟動，仍可使用萬年曆。");}
   catch(IOException){MessageBox.Show("登入啟動設定未儲存。");}
  }
  using(var icon=new NotifyIcon{Icon=Icon,Text="西螺天云宮萬年曆",Visible=true}){
   trayIcon=icon;bool exiting=false;
   icon.DoubleClick+=delegate{ShowMain();};
   icon.ContextMenuStrip=TrayMenu(delegate{exiting=true;Close();Application.ExitThread();});
   FormClosing+=delegate(object sender,FormClosingEventArgs e){if(installing){e.Cancel=true;return;}if(!exiting&&background&&e.CloseReason==CloseReason.UserClosing){e.Cancel=true;Hide();}};
   FormClosed+=delegate{Application.ExitThread();};
   if(!tray)ShowMain();
   long minute=-1;
   timer.Tick+=delegate{
    if(installing)return;
    if(wake.WaitOne(0))ShowMain();
    var now=DateTime.Now;
    if(minute==now.Ticks/TimeSpan.TicksPerMinute)return;
    try{PollRelease();UpdateClock();CheckAlerts(now);minute=now.Ticks/TimeSpan.TicksPerMinute;}
    catch(IOException){minute=now.Ticks/TimeSpan.TicksPerMinute;}
    catch(UnauthorizedAccessException){minute=now.Ticks/TimeSpan.TicksPerMinute;}
   };
   Application.Run();
  }
 }
}
