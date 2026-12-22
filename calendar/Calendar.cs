using System;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Text;
using System.Drawing;
using System.Windows.Forms;
using System.Collections.Generic;
using System.Globalization;

partial class CalendarWindow : Form {
 static readonly DateTime origin=new DateTime(1899,12,1), min=new DateTime(1900,1,1), max=new DateTime(2200,12,31);
 static readonly string folder=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData),"WinRust"), file=Path.Combine(folder,"almanac.txt"), hide=Path.Combine(folder,"hide-seconds");
 static readonly Color jade=Color.FromArgb(10,67,62), red=Color.FromArgb(106,27,12), cream=Color.FromArgb(249,247,240);
 static readonly string[] defaults={"GBST","{日期}({曜}) {時間}","{農曆}  · {提醒}"};
 string[] cfg=defaults;
 string[] data;
 DateTimePicker picker=new DateTimePicker();
 Button[] days=new Button[42];
 Label title,summary,live,terms,events,year;
 TextBox info;
 DateTime last=DateTime.Today;
 Timer timer=new Timer();
 static T Add<T>(Control c,T v,int x,int y,int w,int h,string s) where T:Control{
  v.SetBounds(x,y,w,h);v.Text=s;c.Controls.Add(v);return v;
 }
 static Button Btn(Control c,int x,int y,int w,int h,string s,Action action){
  var b=Add(c,new Button{FlatStyle=FlatStyle.Flat,BackColor=Color.White,ForeColor=jade,Cursor=Cursors.Hand},x,y,w,h,s);
  b.FlatAppearance.BorderSize=0;b.Click+=delegate{action();};return b;
 }
 static Label Lab(Control c,int x,int y,int w,int h,string s,float size,Color color){
  return Add(c,new Label{Font=new Font("Microsoft JhengHei UI",size,FontStyle.Bold),ForeColor=color,TextAlign=ContentAlignment.MiddleLeft},x,y,w,h,s);
 }
 string[] Row(DateTime d){return data[(d-origin).Days].Split('\t');}
 Panel header;
 Label upcoming;
 ToolTip hints=new ToolTip();
 void MoveTo(DateTime d){picker.Value=d<min?min:d>max?max:d;}
 void DrawMonth(){
  DateTime d=picker.Value.Date, first=d.AddDays(1-d.Day);
  year.Text=d.ToString("yyyy 年 M 月")+(d.Year>2100?"  推算":"");
  for(int i=0;i<42;i++){
   var b=days[i];var v=first.AddDays(i-(int)first.DayOfWeek);
   b.Visible=v.Month==d.Month;
   if(v.Month!=d.Month)continue;
   var a=Row(v);var sub=a[0].Substring(a[0].Length-2);
   if(sub=="初一")sub=a[0].Substring(3,a[0].Length-5);
   string note=Notice(v);
   var line=note==""?sub:note.Split('、')[0].Replace("聖誕","").Replace("拜拜","");
   if(line.Length>4)line=line.Substring(0,3)+"…";
   b.Tag=v;b.Text=(v==d?"✓ ":"")+v.Day+"\n"+line;hints.SetToolTip(b,a[0]+"\n"+note);
   b.AccessibleName=v.ToString("yyyy年M月d日 dddd")+" "+a[0]+" "+note+(v==d?" 已選取":"")+(v==DateTime.Today?" 今天":"");
   Style(b,v==d?(dark?Color.FromArgb(9,62,60):jade):v==DateTime.Today?Color.Bisque:dark?paper:Color.White,
    v==d?Color.White:v==DateTime.Today?ink:note!=""?(dark?gold:red):dark?Color.WhiteSmoke:jade);
   b.FlatAppearance.BorderSize=v==d||v==DateTime.Today?2:1;
   b.FlatAppearance.BorderColor=v==d?Color.White:v==DateTime.Today?ink:dark?Color.FromArgb(132,162,156):Color.FromArgb(110,131,125);
  }
  var soon=new List<string>();
  for(int i=1;i<61&&soon.Count<3&&d.AddDays(i)<=max;i++){
   var v=d.AddDays(i);string note=Notice(v);
   if(note!="")soon.Add(v.ToString("MM/dd")+"  "+note.Split('、')[0]);
  }
  upcoming.Text=string.Join("     ",soon);
  var r=Row(d);title.Text=d.ToString("M 月 d 日  dddd");
  summary.Text=r[0]+"  ·  "+r[1]+"年";
  DateTime p=d,n=d.AddDays(1);
  while(Row(p)[2]=="")p=p.AddDays(-1);
  while(Row(n)[2]=="")n=n.AddDays(1);
  terms.Text=Row(p)[2]+p.ToString(" M/d")+"    →    "+Row(n)[2]+n.ToString(" M/d")+"（還有 "+(n-d).Days+" 天）";
  events.Text=Notice(d);
  if(events.Text=="")events.Text="明日  "+(Notice(d.AddDays(1))==""?"無提醒":Notice(d.AddDays(1)));
  hints.SetToolTip(events,Notice(d,true));
  info.Text=(Notice(d,true)==""||Notice(d,true)==events.Text&&events.Text.Length<=19?"":Notice(d,true)+"\r\n\r\n")+r[0].Substring(0,3)+" "+r[6]+"    "+r[12]+"\r\n"+r[11]+"    "+r[13]+"\r\n\r\n宜    "+r[7]+"\r\n\r\n忌    "+r[8]+"\r\n\r\n吉神    "+r[9]+"\r\n凶煞    "+r[10];
 }
 void TickClock(){
  DateTime now=DateTime.Now;
  if(last!=now.Date){if(picker.Value.Date==last)MoveTo(now.Date);last=now.Date;DrawMonth();}
  LiveTime(now);
 }
 void Settings(){
  using(var dlg=new Form{Text="工作列時鐘與提醒",Font=Font,ClientSize=new Size(542,382),BackColor=cream,StartPosition=FormStartPosition.CenterParent,MaximizeBox=false,FormBorderStyle=FormBorderStyle.FixedDialog}){
   var checks=new CheckBox[6];
   string[] names={"神明聖誕","初一、十五","天赦日","二十四節氣","12 小時制","顯示秒數"};
   for(int i=0;i<6;i++){
    checks[i]=Add(dlg,new CheckBox(),22+i%3*169,14+i/3*36,160,31,names[i]);
    checks[i].Checked=i==5?!File.Exists(hide):cfg[0].Contains("GBSTH"[i]);
   }
   Lab(dlg,22,91,490,30,"工作列第一行與第二行",12,jade);
   var a=Add(dlg,new TextBox{MaxLength=40},22,125,495,30,cfg[1]);
   var b=Add(dlg,new TextBox{MaxLength=40},22,165,495,30,cfg[2]);
   Lab(dlg,22,205,510,94,"{曜}  {日期}  {民國}  {月日}  {週}  {星期}  {時間}\n                {農曆}  {生肖}  {節氣}  {提醒}\n提醒顯示在月曆與時鐘上。今天沒有時，會預告明天。",10,jade);
   Btn(dlg,22,314,140,42,"還原格式",delegate{a.Text=defaults[1];b.Text=defaults[2];});
   Btn(dlg,365,314,152,42,"儲存",delegate{
    if(a.Text.Trim()==""||b.Text.Trim()==""){MessageBox.Show("請填寫兩行格式。");return;}
    string flags="";
    for(int i=0;i<5;i++)if(checks[i].Checked)flags+="GBSTH"[i];
    string[] updated={flags,a.Text.Trim(),b.Text.Trim()};
    try{
     Directory.CreateDirectory(folder);
     string temp=Path.Combine(folder,Path.GetRandomFileName());
     File.WriteAllLines(temp,updated,new UTF8Encoding(false));
     if(File.Exists(file))File.Replace(temp,file,null);else File.Move(temp,file);
     if(checks[5].Checked)File.Delete(hide);else File.WriteAllText(hide,"");
     cfg=updated;UpdateClock();DrawMonth();TickClock();dlg.Close();
    }catch(IOException){MessageBox.Show("無法儲存，請檢查檔案是否被占用。");}
    catch(UnauthorizedAccessException){MessageBox.Show("沒有寫入設定的權限。");}
   }).BackColor=Color.Bisque;
   var preset=Add(dlg,new ComboBox{DropDownStyle=ComboBoxStyle.DropDownList},178,322,164,34,"");
   preset.Items.AddRange(new[]{"精簡","標準","完整"});
   preset.SelectedIndexChanged+=delegate{
    a.Text=preset.SelectedIndex==0?"{月日} {時間}":defaults[1];
    b.Text=preset.SelectedIndex==0?"{農曆}":preset.SelectedIndex==1?defaults[2]:"{農曆}  {生肖}  · {提醒}";
   };
   if(dark)Tint(dlg);dlg.ShowDialog(this);
  }
 }

 CalendarWindow(){
  Icon=System.Drawing.Icon.ExtractAssociatedIcon(Application.ExecutablePath);
  using(var sr=new StreamReader(new GZipStream(typeof(CalendarWindow).Assembly.GetManifestResourceStream("days"),CompressionMode.Decompress),Encoding.UTF8))
   data=sr.ReadToEnd().Split('\n');
  LoadOptions();
  if(!testing&&File.Exists(file)&&new FileInfo(file).Length<1024){
   var c=File.ReadAllLines(file);if(c.Length==3)cfg=c;
  }
  Text="西螺天云宮萬年曆  ·  流浪翰自製版 "+Updates.Current;
  ClientSize=new Size(1088,704);MinimumSize=Size;StartPosition=FormStartPosition.CenterScreen;
  Font=new Font("Microsoft JhengHei UI",10);BackColor=cream;DoubleBuffered=true;
  header=Add(this,new Panel(),0,0,1088,76,"");header.Anchor=AnchorStyles.Left|AnchorStyles.Right|AnchorStyles.Top;
  Lab(header,22,11,231,52,"西螺天云宮  萬年曆",16,Color.White);
  live=Lab(header,258,11,180,52,"",16,gold);
  MainActions();
  year=Lab(this,23,92,220,50,"",16,jade);
  Btn(this,255,96,46,41,"〈",delegate{MoveTo(picker.Value.AddMonths(-1));});
  Btn(this,306,96,74,41,"今天",delegate{MoveTo(DateTime.Today);});
  Btn(this,385,96,46,41,"〉",delegate{MoveTo(picker.Value.AddMonths(1));});
  string[] nav={"上個月","今天","下個月"};
  int j=0;
  foreach(var button in Controls.OfType<Button>().OrderBy(x=>x.Left)){
   button.AccessibleName=nav[j++];button.Height=46;button.Font=new Font(Font.FontFamily,12,FontStyle.Bold);Outline(button);
  }
  picker.AccessibleName="選擇日期";
  picker.Font=new Font(Font.FontFamily,12);
  picker.MinDate=min;picker.MaxDate=max;picker.Format=DateTimePickerFormat.Custom;picker.CustomFormat="yyyy/MM/dd";
  Add(this,picker,449,104,158,34,"");
  var week=new Label[7];
  for(int i=0;i<7;i++)week[i]=Lab(this,53+i*84,149,37,31,"日一二三四五六"[i].ToString(),11,jade);
  for(int i=0;i<42;i++){
   var b=Btn(this,23+i%7*84,188+i/7*67,80,63,"",delegate{});
   b.Click+=delegate{MoveTo((DateTime)b.Tag);};
   Outline(b);days[i]=b;
  }
  var card=Add(this,new Panel{BackColor=Color.White},634,96,431,494,"");
  card.Anchor=AnchorStyles.Top|AnchorStyles.Bottom|AnchorStyles.Right;
  title=Lab(card,21,14,388,46,"",19,jade);
  summary=Lab(card,21,65,391,36,"",15,red);
  terms=Lab(card,21,106,396,32,"",11,jade);
  events=Lab(card,21,144,392,43,"",11,red);
  events.AutoEllipsis=true;
  info=Add(card,new TextBox{Multiline=true,ReadOnly=true,BorderStyle=BorderStyle.None,ScrollBars=ScrollBars.Vertical,BackColor=Color.White,ForeColor=Color.FromArgb(40,56,53)},23,196,390,274,"");
  info.AccessibleName="當日宜忌與農曆詳情";
  info.Anchor=AnchorStyles.Top|AnchorStyles.Bottom|AnchorStyles.Left;
  Lab(this,23,604,108,42,"近期提醒",12,red).Anchor=AnchorStyles.Bottom|AnchorStyles.Left;
  upcoming=Lab(this,137,604,925,42,"",11,jade);upcoming.Anchor=AnchorStyles.Left|AnchorStyles.Right|AnchorStyles.Bottom;
  Lab(this,23,655,1036,32,"1900 – 2100 年   ／   2101 – 2200 年為推算值       聖誕及宜忌僅供民俗參考，請以各宮廟公告為準。",10,jade).Anchor=AnchorStyles.Bottom|AnchorStyles.Left;
  Resize+=delegate{
   int width=ClientSize.Width-500,height=ClientSize.Height-302;
   for(int i=0;i<7;i++)week[i].Left=12+(2*i+1)*width/14;
   for(int i=0;i<42;i++)days[i].SetBounds(23+i%7*width/7,188+i/7*height/6,width/7-4,height/6-4);
  };
  picker.ValueChanged+=delegate{DrawMonth();};Theme();DrawMonth();TickClock();
  timer.Interval=500;timer.Tick+=delegate{TickClock();};timer.Start();
 }
 [STAThread] static int Main(string[] args){
  System.Threading.Thread.CurrentThread.CurrentCulture=new CultureInfo("zh-TW",false);
  Application.EnableVisualStyles();
  if(args.Length==2&&(args[0]=="--calendar-probe"||args[0]=="--calendar-update"||args[0]=="--calendar-restore"))return UpdateEntry(args);
  testing=args.Length==1&&args[0]=="--test";
  if(testing){
   try{using(var w=new CalendarWindow()){
    w.Show();
    foreach(var d in new[]{min,max,new DateTime(2101,1,1),new DateTime(2025,7,25),new DateTime(2026,12,22)}){
     w.MoveTo(d);Application.DoEvents();if(w.days.Count(x=>x.Visible)!=DateTime.DaysInMonth(d.Year,d.Month))return 2;
    }
    if(!w.terms.Text.Contains("小寒")||!w.summary.Text.Contains("冬月十四"))return 3;
    w.TestR5();
   }}catch(Exception ex){File.WriteAllText("test-error.txt",ex.ToString());return 4;}
   return 0;
  }
  bool first;bool tray=args.Length==1&&(args[0]=="--tray"||args[0]=="--resume-tray");
  if(args.Length==1&&(args[0]=="--resume"||args[0]=="--resume-tray")){
   for(int i=0;i<100;i++){
    System.Threading.EventWaitHandle prior;
    if(!System.Threading.EventWaitHandle.TryOpenExisting(@"Local\TianYunGongR5",out prior))break;
    prior.Dispose();System.Threading.Thread.Sleep(100);
   }
  }
  using(var signal=new System.Threading.EventWaitHandle(false,System.Threading.EventResetMode.AutoReset,@"Local\TianYunGongR5",out first)){
   if(!first){if(!tray)signal.Set();return 0;}
   using(var w=new CalendarWindow())w.Run(tray,signal);
  }
  return 0;
 }
}
