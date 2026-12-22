using System;
using System.IO;
using System.Net;
using System.Text;
using System.Diagnostics;
using System.Linq;
using System.Globalization;
using System.Security.Cryptography;
using System.Web.Script.Serialization;

static partial class Updates {
 internal const int Limit=32*1024*1024;
 internal static bool Due(string value){
  DateTime dt;
  return !DateTime.TryParseExact(value,"o",CultureInfo.InvariantCulture,DateTimeStyles.RoundtripKind,out dt)
   ||dt>DateTime.UtcNow||DateTime.UtcNow-dt>=TimeSpan.FromDays(1);
 }
 // Only the private build consults the locally installed Git Credential Manager.
 static string Credential(){
  if(Repo.EndsWith("-Private",StringComparison.Ordinal)==false)return null;
  var git=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles),@"Git\mingw64\bin");
  var info=new ProcessStartInfo(Path.Combine(git,"git-credential-manager.exe"),"get"){
   UseShellExecute=false,CreateNoWindow=true,WorkingDirectory=git,
   RedirectStandardInput=true,RedirectStandardOutput=true,RedirectStandardError=true};
  info.EnvironmentVariables["GCM_INTERACTIVE"]="never";
  info.EnvironmentVariables["GIT_TERMINAL_PROMPT"]="0";
  using(var p=Process.Start(info)){
   p.BeginErrorReadLine();
   var read=p.StandardOutput.ReadToEndAsync();
   p.StandardInput.Write("protocol=https\nhost=github.com\n\n");p.StandardInput.Close();
   if(!p.WaitForExit(15000)){p.Kill();throw new TimeoutException();}
   if(p.ExitCode==0&&read.Wait(3000))foreach(var line in read.Result.Split('\n'))
    if(line.StartsWith("password=",StringComparison.Ordinal)&&line.Length>9)return line.Substring(9).Trim();
   throw new UnauthorizedAccessException();
  }
 }
 static byte[] Get(string path,int limit,bool asset){
  ServicePointManager.SecurityProtocol=SecurityProtocolType.Tls12;
  var uri=new Uri("https://api.github.com/repos/"+Repo+"/releases/"+path);
  var token=Credential();
  for(int i=0;i<3;i++){
   var request=(HttpWebRequest)WebRequest.Create(uri);
   request.Timeout=20000;request.ReadWriteTimeout=20000;request.AllowAutoRedirect=false;
   request.UserAgent="LunarClock/"+Current;request.Accept=asset?"application/octet-stream":"application/vnd.github+json";
   if(i==0&&token!=null)request.Headers["Authorization"]="Bearer "+token;
   using(var response=(HttpWebResponse)request.GetResponse()){
    if(response.StatusCode==HttpStatusCode.Found&&asset){
     uri=new Uri(response.Headers["Location"]);
     if(uri.Scheme!="https"||!uri.IsDefaultPort||!uri.Host.EndsWith(".githubusercontent.com",StringComparison.OrdinalIgnoreCase))throw new InvalidDataException();
     continue;
    }
    if(response.StatusCode!=HttpStatusCode.OK||response.ContentLength>limit)throw new InvalidDataException();
    using(var input=response.GetResponseStream())using(var output=new MemoryStream()){
     byte[] buf=new byte[65536];int n;
     while((n=input.Read(buf,0,buf.Length))>0){
      if(output.Length+n>limit)throw new InvalidDataException();
      output.Write(buf,0,n);
     }
     return output.ToArray();
    }
   }
  }
  throw new InvalidDataException();
 }
 public class Asset {public long id{get;set;} public string name{get;set;}}
 public class Release {
  public string body{get;set;}
  public string tag_name{get;set;} public Asset[] assets{get;set;}
  public bool draft{get;set;} public bool prerelease{get;set;}
  public PrivateVersion Number(){
   PrivateVersion v;
   if(draft||prerelease||tag_name==null||!tag_name.StartsWith("v")||!PrivateVersion.TryParse(tag_name.Substring(1),out v)
    ||tag_name!="v"+v)throw new InvalidDataException();
   return v;
  }
  byte[] Read(string name,int limit){
   long id=assets.Single(a=>a.name==name).id;
   if(id<=0)throw new InvalidDataException();
   return Get("assets/"+id,limit,true);
  }
  public string Apply(string target){
   var n=Number();
   if(n<=Current)throw new InvalidDataException();
   string file="TianYunGong-Calendar-"+n+".exe";
   string sig=Encoding.ASCII.GetString(Read(file+".sig",2048)).Trim();
   return Install(target,n,Read(file,Limit),sig);
  }
 }
 internal static Release Fetch(){
  var json=Encoding.UTF8.GetString(Get("latest",1048576,false));
  return new JavaScriptSerializer().Deserialize<Release>(json);
 }
 internal static PrivateVersion Latest(){return Fetch().Number();}
 internal static string Hash(byte[] data){
  using(var h=SHA256.Create())return BitConverter.ToString(h.ComputeHash(data)).Replace("-","");
 }
 internal static string Install(string target,PrivateVersion next,byte[] data,string sig){
  if(next<=Current||data.Length==0||data.Length>Limit)throw new InvalidDataException();
  string hash=Hash(data);
  var message=Encoding.ASCII.GetBytes(Repo+"\n"+next+"\n"+hash);
  using(var rsa=new RSACryptoServiceProvider()){
   rsa.PersistKeyInCsp=false;rsa.FromXmlString(Key);
   if(!rsa.VerifyData(message,"SHA256",Convert.FromBase64String(sig)))throw new InvalidDataException();
  }
  return Swap(target,next,data,hash,false);
 }
 internal static bool AtTime(string time,string last,DateTime now){
  DateTime at;
  return DateTime.TryParseExact(time,"HH:mm",CultureInfo.InvariantCulture,DateTimeStyles.None,out at)
   &&now.TimeOfDay>=at.TimeOfDay&&last!=now.ToString("yyyy-MM-dd",CultureInfo.InvariantCulture);
 }
 internal static bool Skip(PrivateVersion v,string skip,bool manual){return !manual&&skip==v.ToString();}
 internal static string Previous(string target){
  var file=target+".previous";
  if(!File.Exists(file)||new FileInfo(file).Length>512)return "";
  var parts=File.ReadAllLines(file);
  PrivateVersion v;Guid id;
  if(parts.Length!=3||!PrivateVersion.TryParse(parts[0],out v)||v.ToString()!=parts[0]||
   !Guid.TryParseExact(parts[1],"N",out id)||parts[2].Length!=64)return "";
  return parts[0];
 }
 internal static void Restore(string target,string version){
  if(string.IsNullOrEmpty(version)||Previous(target)!=version)throw new InvalidDataException();
  var parts=File.ReadAllLines(target+".previous");
  if(parts.Length!=3||parts[0]!=version)throw new InvalidDataException();
  var source=target+"."+version+"."+Guid.ParseExact(parts[1],"N").ToString("N")+".bak";
  if((File.GetAttributes(source)&FileAttributes.ReparsePoint)!=0||new FileInfo(source).Length>Limit)throw new InvalidDataException();
  var data=File.ReadAllBytes(source);
  if(Hash(data)!=parts[2])throw new InvalidDataException();
  Swap(target,new PrivateVersion(version),data,parts[2],true);
 }
 static string Swap(string target,PrivateVersion next,byte[] data,string hash,bool restoring){
  var suffix=Guid.NewGuid().ToString("N");
  var stage=target+"."+suffix+".new";
  var backup=target+"."+Current+"."+suffix+".bak";
  var old=Hash(File.ReadAllBytes(target));
  try{
   using(var stream=new FileStream(stage,FileMode.CreateNew,FileAccess.Write,FileShare.None)){
    stream.Write(data,0,data.Length);stream.Flush(true);
   }
   if(Hash(File.ReadAllBytes(stage))!=hash)throw new InvalidDataException();
   File.Move(target,backup);
   try{
    if(Hash(File.ReadAllBytes(backup))!=old)throw new InvalidDataException();
    File.Move(stage,target);
    if(!restoring||hash!=LegacyHash)using(var p=Process.Start(new ProcessStartInfo(target,"--calendar-probe "+next){
     UseShellExecute=false,WorkingDirectory=Path.GetDirectoryName(target),CreateNoWindow=true})){
     if(!p.WaitForExit(20000)){p.Kill();p.WaitForExit();throw new TimeoutException();}
     if(p.ExitCode!=0||Hash(File.ReadAllBytes(target))!=hash)throw new InvalidDataException();
    }
    var record=target+".previous";
    if(restoring)File.Delete(record);
    else{
     File.WriteAllLines(stage,new[]{Current.ToString(),suffix,old});
     if(File.Exists(record))File.Replace(stage,record,null);else File.Move(stage,record);
    }
    return backup;
   }catch{
    if(File.Exists(target))File.Move(target,stage);
    File.Move(backup,target);
    if(Hash(File.ReadAllBytes(target))!=old)throw new IOException("restore");
    File.Copy(target,backup);
    throw;
   }
  }finally{if(File.Exists(stage))File.Delete(stage);}
 }
}
