using System;
using System.Windows.Forms;
using System.IO;
using System.Drawing;
partial class CalendarWindow {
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
  Shot(this,"calendar-test.png");
  dark=!dark;Theme();DrawMonth();Shot(this,"dark-test.png");
 }
 static void Shot(Form w,string f){Application.DoEvents();using(var bmp=new Bitmap(w.Width,w.Height)){w.DrawToBitmap(bmp,w.ClientRectangle);bmp.Save(Path.Combine(Environment.CurrentDirectory,f));}}
}
