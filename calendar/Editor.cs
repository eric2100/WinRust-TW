using System;
using System.Drawing;
using System.Windows.Forms;
using System.Linq;
using System.IO;
using System.Collections.Generic;
partial class CalendarWindow {
 static Color night=Color.FromArgb(21,37,37),paper=Color.FromArgb(33,52,51),gold=Color.FromArgb(251,200,132);
 void Tint(Control root){
  foreach(Control c in root.Controls){
   if(c is Panel||c is Button||c is TextBox||c is ListBox){c.BackColor=dark?paper:Color.White;}
   c.ForeColor=dark?(c.ForeColor==red?gold:Color.WhiteSmoke):jade;
   if(c.HasChildren)Tint(c);
  }
  if(root is Form)root.BackColor=dark?night:cream;
 }
 void Theme(){
  Tint(this);summary.ForeColor=events.ForeColor=dark?gold:red;
  header.BackColor=dark?Color.FromArgb(12,29,29):jade;
  foreach(Control c in header.Controls){c.ForeColor=Color.White;c.BackColor=header.BackColor;}
  foreach(var b in header.Controls.OfType<Button>())Style(b,b.Text=="神明聖誕與提醒"?Color.FromArgb(255,213,125):Color.White,ink);
  foreach(var b in Controls.OfType<Button>().Where(b=>!days.Contains(b)))Style(b,dark?paper:Color.White,dark?Color.White:ink);
  live.ForeColor=gold;
 }
 void Manage(){
  using(var w=new Form{ClientSize=new Size(758,545),Text="神明聖誕與提醒",Font=Font,StartPosition=FormStartPosition.CenterParent,BackColor=cream,FormBorderStyle=FormBorderStyle.FixedDialog,MaximizeBox=false}){
   var working=items.Select(x=>Entry.Parse(x.Line())).ToList();
   Lab(w,20,12,310,32,"神明聖誕",15,jade);
   var search=Add(w,new TextBox{MaxLength=32},20,56,213,30,"");
   var fav=Add(w,new CheckBox(),240,52,92,32,"收藏");
   var list=Add(w,new ListBox{IntegralHeight=false,ItemHeight=25,BorderStyle=BorderStyle.None},20,93,300,366,"");
   var selected=new List<Entry>();
   Action refresh=delegate{
    list.Items.Clear();
    selected=working.Where(x=>x.Name.Contains(search.Text.Trim())&&(!fav.Checked||x.Star)).OrderBy(x=>x.Month*100+x.Day).ToList();
    foreach(var e in selected)list.Items.Add((e.Star?"★ ":"  ")+e.Month.ToString("00")+"/"+e.Day.ToString("00")+"   "+e.Name+(e.Enabled?"":"（停用）"));
   };
   search.TextChanged+=delegate{refresh();};fav.CheckedChanged+=delegate{refresh();};
   Action<bool> edit=add=>{
    if(!add&&list.SelectedIndex<0)return;
    var e=add?Entry.Parse("1\t1\t新神明"):selected[list.SelectedIndex];
    using(var dlg=new Form{Text=add?"新增聖誕":"編輯聖誕",ClientSize=new Size(420,326),Font=Font,BackColor=cream,StartPosition=FormStartPosition.CenterParent,FormBorderStyle=FormBorderStyle.FixedDialog,MaximizeBox=false}){
     Lab(dlg,19,12,370,27,"神明名稱",10,jade);
     var name=Add(dlg,new TextBox{MaxLength=24},20,45,378,31,e.Name);
     var m=Add(dlg,new NumericUpDown{Minimum=1,Maximum=12},20,92,62,30,"");m.Value=e.Month;
     Lab(dlg,85,92,25,27,"月",10,jade);
     var d=Add(dlg,new NumericUpDown{Minimum=1,Maximum=30},117,92,65,30,"");d.Value=e.Day;
     Lab(dlg,185,92,31,27,"日",10,jade);
     var mode=Add(dlg,new ComboBox{DropDownStyle=ComboBoxStyle.DropDownList},230,92,165,30,"");
     mode.Items.AddRange(new[]{"平月","閏月","皆可"});mode.SelectedIndex=Math.Max(0,mode.Items.IndexOf(e.Leap));
     Lab(dlg,19,134,302,28,"提醒備註",10,jade);
     var note=Add(dlg,new TextBox{MaxLength=90},20,166,378,31,e.Note);
     var on=Add(dlg,new CheckBox{Checked=e.Enabled},20,206,125,32,"啟用");var star=Add(dlg,new CheckBox{Checked=e.Star},164,206,134,32,"加入收藏");
     Btn(dlg,248,261,150,43,"確定",delegate{
      string n=name.Text.Trim();
      if(n==""||n.Any(Char.IsControl)||note.Text.Any(Char.IsControl)||working.Any(x=>x!=e&&x.Name==n&&x.Month==m.Value&&x.Day==d.Value&&x.Leap==mode.Text)){MessageBox.Show("請填寫有效名稱並確認日期沒有重複。");return;}
      e.Month=(int)m.Value;e.Day=(int)d.Value;e.Name=n;e.Note=note.Text;e.Enabled=on.Checked;e.Star=star.Checked;e.Leap=mode.Text;
      if(add)working.Add(e);refresh();dlg.Close();
     });
     if(dark)Tint(dlg);dlg.ShowDialog(w);
    }
   };
   list.DoubleClick+=delegate{edit(false);};
   Btn(w,20,472,90,45,"新增",()=>edit(true));Btn(w,119,472,93,45,"編輯",()=>edit(false));
   Btn(w,222,472,97,45,"移除",delegate{if(list.SelectedIndex>=0&&MessageBox.Show("從清單移除這筆聖誕？","確認",MessageBoxButtons.YesNo)==DialogResult.Yes){working.Remove(selected[list.SelectedIndex]);refresh();}});
   Lab(w,354,12,374,32,"彈出通知",15,jade);
   Func<int,string,bool,CheckBox> check=(y,s,v)=>Add(w,new CheckBox{Checked=v},357,y,220,33,s);
   Func<int,int,DateTimePicker> time=(y,v)=>Add(w,new DateTimePicker{Format=DateTimePickerFormat.Custom,CustomFormat="HH:mm",ShowUpDown=true},590,y,135,32,"");
   var pre=check(66,"前一天",previous);var day=check(115,"當天",same);
   var a=time(66,eve);a.Value=DateTime.Today.AddMinutes(eve);
   var b=time(115,morning);b.Value=DateTime.Today.AddMinutes(morning);
   var stars=check(167,"只提醒收藏的神明",onlyStars);
   var audio=check(210,"播放提示音",sound);
   var bg=check(253,"登入後啟動並常駐",background);
   var theme=check(296,"深色模式",dark);
   Lab(w,354,340,382,105,"聖誕按農曆計算，預設只在平月提醒。\n關閉視窗後，常駐程式會繼續提醒。\n設定時間後一小時內登入會補發。",10,jade);
   Btn(w,355,472,143,45,"試看通知",delegate{ShowAlert("提醒預覽   明日農曆三月廿三\r\n天上聖母聖誕");});
   Btn(w,531,472,197,45,"儲存全部變更",delegate{
    try{
     Save("r5-birthdays.tsv",string.Join("\n",working.Select(x=>x.Line())));
     items=working;previous=pre.Checked;same=day.Checked;eve=(int)a.Value.TimeOfDay.TotalMinutes;morning=(int)b.Value.TimeOfDay.TotalMinutes;onlyStars=stars.Checked;sound=audio.Checked;background=bg.Checked;dark=theme.Checked;
     Save("r5-prefs",Options());Startup();UpdateClock();Theme();DrawMonth();w.Close();
    }catch(Exception ex){MessageBox.Show("無法完整儲存設定。"+ex.Message);}
   });
   refresh();if(dark)Tint(w);w.ShowDialog(this);
  }
 }
}
