using System;
using System.Windows.Forms;
using System.IO;
using System.Drawing;
partial class CalendarWindow {
 static double Light(Color c){
  Func<byte,double> lin=n=>n<=10?n/3294.6:Math.Pow((n/255.0+0.055)/1.055,2.4);
  return .2126*lin(c.R)+.7152*lin(c.G)+.0722*lin(c.B);
 }
 void CheckMain(){
  var mode=Array.Find(header.Controls.Find("HourMode",false),c=>c is Button) as Button;
  if(mode==null)throw new Exception("missing hour selector");
  var original=cfg;
  mode.PerformClick();if(cfg[0]==original[0])throw new Exception("time toggle");
  mode.PerformClick();cfg=original;TickClock();
  mode.Focus();
  if(ActiveControl!=mode||!ProcessTabKey(true)||ActiveControl!=secondsMode)throw new Exception("keyboard navigation");
  bool hidden=File.Exists(SecondsPath());
  secondsMode.PerformClick();
  if(File.Exists(SecondsPath())==hidden)throw new Exception("seconds");
  secondsMode.PerformClick();
  if(File.Exists(SecondsPath())!=hidden)throw new Exception("seconds restore");
  if(!ProcessTabKey(false)||ActiveControl!=mode)throw new Exception("reverse navigation");
  cfg=new[]{"GBT:ST|1,2,3,0,1,0,1","{日期} {24時}","{農曆} {提醒}"};
  mode.PerformClick();
  if(cfg[0]!="GBTH:ST|1,2,3,1,1,0,1"||cfg[1]!="{日期} {12時}"||cfg[2]!="{農曆} {提醒}")throw new Exception("preserve settings");
  cfg=original;TickClock();
  bool exit=false;
  using(var menu=TrayMenu(delegate{exit=true;})){
   Hide();menu.Items[0].PerformClick();if(!Visible)throw new Exception("tray open");
   if(!daily.Checked||autoInstall.Checked||menu.Items.Count!=3)throw new Exception("update defaults");
   if(((ToolStripMenuItem)menu.Items[1]).DropDownItems.Count<7)throw new Exception("missing update controls");
   foreach(ToolStripItem item in ((ToolStripMenuItem)menu.Items[1]).DropDownItems)
    if(item is ToolStripMenuItem&&(item.Height<44||String.IsNullOrWhiteSpace(item.AccessibleName)))throw new Exception("update menu accessibility");
   Save(UpdatePrefix+"skip","0.8.8-2");
   UpdateOptions();
   if(ReadLocal(UpdatePrefix+"time","")!="11:45"||ReadLocal(UpdatePrefix+"skip","missing")!="")throw new Exception("options not saved");
   autoInstall.PerformClick();if(!autoInstall.Checked)throw new Exception("opt in");
   autoInstall.PerformClick();
   menu.Items[2].PerformClick();if(!exit)throw new Exception("tray exit");
  }
  hourMode.Focus();
  int actions=0;
  foreach(Control parent in new Control[]{header,this})foreach(Control c in parent.Controls){
   if(!(c is Button)||!c.Visible)continue;
   var b=(Button)c;
   if(parent==header){
    actions++;
    if(b.BackColor==header.BackColor)throw new Exception("header action blends into background");
   }
   if(b.Width<44||b.Height<44||String.IsNullOrEmpty(b.AccessibleName)||!b.TabStop)throw new Exception("button "+b.Text);
   foreach(Color bg in new[]{b.BackColor,b.FlatAppearance.MouseOverBackColor,b.FlatAppearance.MouseDownBackColor}){
    double x=Light(b.ForeColor),y=Light(bg);
    if((Math.Max(x,y)+.05)/(Math.Min(x,y)+.05)<7)throw new Exception("contrast "+b.Text);
   }
  }
  if(actions!=4)throw new Exception("header actions");
 }
 void TestR5(){
  var d=new DateTime(2026,5,9);
  if(!Notice(d).Contains("天上聖母")||items.Count<100)throw new Exception("birthdays");
  var now=new DateTime(2026,5,8,20,0,0);
  if(Due(now.AddMinutes(-1),true)!=""||!Due(now,true).Contains("天上聖母")||!Due(d.AddHours(8),false).Contains("天上聖母"))throw new Exception("time");
  if(!Due(d.AddHours(8),false).Contains("測試神明"))throw new Exception("custom");
  if(Notice(new DateTime(2025,7,25)).Contains("平月測試"))throw new Exception("leap");
  if(Entry.Parse("13\t1\t錯誤")!=null||Entry.Parse("1\t0\t錯誤")!=null||Entry.Parse("1\t1\t")!=null)throw new Exception("invalid");
  if(Due(now.AddHours(1),true)!=""||Due(d.AddHours(7),false)!="")throw new Exception("boundary");
  items.RemoveAll(e=>e.Name=="測試神明");
  CheckAlerts(now);
  CheckAlerts(now);
  if(shown!=1)throw new Exception("duplicate");
  Application.DoEvents();
  Shot(popup,"popup-test.png");
  popup.Close();
  CheckAlerts(d.AddHours(8));CheckAlerts(d.AddHours(8));
  if(shown!=2)throw new Exception("same day");
  popup.Close();
  if(!Notice(new DateTime(2026,3,5)).Contains("天赦日")||!Notice(new DateTime(2026,12,23)).Contains("十五"))throw new Exception("other");
  var sample=Entry.Parse("6\\t1\\t閏月測試".Replace("\\t","\t"));
  sample.Leap="閏月";sample.Star=true;items.Add(sample);
  onlyStars=true;
  if(!Notice(new DateTime(2025,7,25)).Contains(sample.Name)||Notice(d).Contains("天上聖母"))throw new Exception("star");
  onlyStars=false;
  Size=new Size(1200,800);Application.DoEvents();Size=MinimumSize;
  MoveTo(new DateTime(2026,12,22));
  CheckMain();Shot(this,"calendar-test.png");
  dark=!dark;Theme();DrawMonth();CheckMain();Shot(this,"dark-test.png");
 }
 static void Shot(Form w,string f){Application.DoEvents();using(var bmp=new Bitmap(w.Width,w.Height)){w.DrawToBitmap(bmp,new Rectangle(0,0,w.Width,w.Height));bmp.Save(Path.Combine(Environment.CurrentDirectory,f));}}
}
