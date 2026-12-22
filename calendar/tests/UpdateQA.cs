using System;
using System.IO;
using System.Linq;
using System.Security.Cryptography;
using System.Text;
class QA {
 static void Assert(bool ok,string s){if(!ok)throw new Exception(s);Console.WriteLine("OK "+s);}
 static void Fail(Action a,string s){try{a();}catch{Console.WriteLine("Rejected "+s);return;}throw new Exception("accepted "+s);}
 static int Main(string[] args){
  try{
   if(args.Length==0){Console.WriteLine(Updates.Latest().ToString());return 0;}
   var root=Path.GetFullPath(args[0]);Directory.CreateDirectory(root);
   var target=Path.Combine(root,"almanac.exe");
   File.Copy(args[1],target,false);
   var old=File.ReadAllBytes(target);
   var data=File.ReadAllBytes(args[2]);
   var one=new PrivateVersion("0.8.8-1");
   var two=new PrivateVersion("0.8.8-2");
   var ten=new PrivateVersion("0.8.8-10");
   Assert(new PrivateVersion("5.0.2")<one&&one<two&&two<ten&&ten<new PrivateVersion("0.8.9-1"),"legacy and numeric revisions");
   PrivateVersion ignored;
   foreach(var input in new[]{"0.8.8-0","0.8.8-01","0.8.8","0.8.8-a","0.8.8-1-2","0.8.8-2147483648"})
    Assert(!PrivateVersion.TryParse(input,out ignored),"invalid "+input);
   var version=two;
   var signature=File.ReadAllText(args[3]).Trim();
   var bad=File.ReadAllBytes(args[4]);
   var badSig=File.ReadAllText(args[5]).Trim();
   var prefs=Path.Combine(root,"r5-prefs");var pin=Path.Combine(root,"pin.lnk");
   File.WriteAllText(prefs,"saved");File.WriteAllText(pin,"pinned");
   var now=new DateTime(2026,12,22,9,0,0);
   Assert(Updates.AtTime("09:00","",now)&&!Updates.AtTime("09:01","",now)&&!Updates.AtTime("29:70","",now)&&!Updates.AtTime("09:00","2026-12-22",now),"scheduled check");
   Assert(Updates.Skip(version,"0.8.8-2",false)&&!Updates.Skip(version,"0.8.8-2",true)&&!Updates.Skip(version,"0.8.8-3",false),"skip only exact version");
   Assert(!Updates.Due(DateTime.UtcNow.ToString("o"))&&Updates.Due("")&&Updates.Due(DateTime.UtcNow.AddHours(-25).ToString("o")),"daily");
   Fail(()=>Updates.Install(target,version,data,badSig),"wrong signature");
   Fail(()=>Updates.Install(target,Updates.Current,data,signature),"same version");
   Fail(()=>Updates.Install(target,new PrivateVersion("5.0.2"),data,signature),"downgrade");
   Fail(()=>Updates.Install(target,version,data,File.ReadAllText(args[6]).Trim()),"other channel");
   using(var running=System.Diagnostics.Process.Start(target,"--qa-hold")){
    try{
     if(running.WaitForExit(500))throw new Exception("test process not running");
   Fail(()=>Updates.Install(target,version,bad,badSig),"broken release");
   Assert(File.ReadAllBytes(target).SequenceEqual(old)&&Directory.GetFiles(root,"*.bak").Length==1,"restored byte for byte after failed probe");
   string backup=Updates.Install(target,version,data,signature);
   Assert(File.ReadAllBytes(backup).SequenceEqual(old)&&File.ReadAllBytes(target).SequenceEqual(data),"installed and backup hash matches");
   Assert(File.ReadAllText(prefs)=="saved"&&File.ReadAllText(pin)=="pinned","settings and pins");
   Assert(!running.HasExited,"active executable replaced");running.Kill();running.WaitForExit();
   var saved=File.ReadAllBytes(backup);
   File.WriteAllText(backup,"corrupt");
   Fail(()=>Updates.Restore(target,Updates.Current.ToString()),"damaged backup");
   File.WriteAllBytes(backup,saved);
   Updates.Restore(target,Updates.Current.ToString());
   Assert(File.ReadAllBytes(target).SequenceEqual(old),"one-click restore");
    }finally{if(!running.HasExited){running.Kill();running.WaitForExit();}}
   }
   return 0;
  }catch(Exception e){Console.WriteLine(e.GetType().Name+" "+e.Message);return 1;}
 }
}
