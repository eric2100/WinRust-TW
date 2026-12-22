using System;
using System.IO;
using System.Linq;
using System.Drawing;
using System.Windows.Forms;

partial class CalendarWindow {
 Button hourMode,secondsMode;
 static readonly Color ink=Color.FromArgb(7,48,45);
 static void Outline(Button b){
  b.Paint+=delegate(object sender,PaintEventArgs e){
   if(!b.Focused)return;
   using(var pen=new Pen(b.ForeColor,3))e.Graphics.DrawRectangle(pen,4,4,b.Width-9,b.Height-9);
  };
  b.GotFocus+=delegate{b.Invalidate();};
  b.LostFocus+=delegate{b.Invalidate();};
 }
 static void Style(Button b,Color bg,Color fg){
  b.BackColor=bg;b.ForeColor=fg;
  bool light=bg.GetBrightness()>.5;
  b.FlatAppearance.MouseOverBackColor=light?Color.FromArgb(255,232,167):Color.FromArgb(5,49,48);
  b.FlatAppearance.MouseDownBackColor=light?Color.FromArgb(255,211,118):Color.FromArgb(3,31,29);
 }
 void MainActions(){
  hourMode=Btn(header,440,14,133,48,"",delegate{QuickChange(true);});
  hourMode.Name="HourMode";
  secondsMode=Btn(header,581,14,110,48,"",delegate{QuickChange(false);});
  secondsMode.Name="SecondsMode";
  Btn(header,721,14,196,48,"神明聖誕與提醒",Manage);
  Btn(header,929,14,135,48,"進階格式",Settings);
  foreach(var b in header.Controls.OfType<Button>()){
   b.Anchor=AnchorStyles.Right|AnchorStyles.Top;
   b.Font=new Font(Font.FontFamily,12,FontStyle.Bold);
   b.AccessibleName=b.Text;
   Outline(b);
  }
  hints.SetToolTip(hourMode,"切換 12 或 24 小時制");
  hints.SetToolTip(secondsMode,"顯示或隱藏秒數");
 }
 string SecondsPath(){return testing?Local("test-hide-seconds"):hide;}
 void QuickChange(bool hours){
  try{
   if(hours){
    var next=(string[])cfg.Clone();
    var parts=next[0].Split(':');
    bool half=!parts[0].Contains("H");
    parts[0]=parts[0].Replace("H","")+(half?"H":"");
    if(parts.Length==2){
     var state=parts[1].Split('|');
     if(state.Length==2){
      var opts=state[1].Split(',');
      if(opts.Length==7){opts[3]=half?"1":"0";parts[1]=state[0]+"|"+string.Join(",",opts);}
     }
    }
    next[0]=string.Join(":",parts);
    for(int i=1;i<=2;i++)foreach(var token in new[]{"{12時}","{24時}","{12EN}","{中文時間}"})
     next[i]=next[i].Replace(token,half?"{12時}":"{24時}");
    Save(testing?"test-mode.ini":"almanac.txt",string.Join("\n",next));
    cfg=next;
   }else if(File.Exists(SecondsPath()))File.Delete(SecondsPath());
   else Save(testing?"test-hide-seconds":"hide-seconds","");
   TickClock();
  }catch(Exception ex){
   if(!(ex is IOException||ex is UnauthorizedAccessException))throw;
   MessageBox.Show(this,"無法儲存時間格式，請檢查設定資料夾的寫入權限。");
  }
 }
 void LiveTime(DateTime now){
  bool half=cfg[0].Split(':')[0].Contains("H"),sec=!File.Exists(SecondsPath());
  live.Text=now.ToString((half?"tt h:mm":"HH:mm")+(sec?":ss":""));
  if(hourMode.Text==(half?"12 小時制":"24 小時制")&&secondsMode.Text==(sec?"秒數：開":"秒數：關"))return;
  hourMode.Text=half?"12 小時制":"24 小時制";
  secondsMode.Text=sec?"秒數：開":"秒數：關";
  hourMode.AccessibleName=hourMode.Text+"，按下切換小時制";
  secondsMode.AccessibleName=secondsMode.Text+"，按下切換秒數";
 }
}
