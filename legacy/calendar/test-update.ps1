$ErrorActionPreference="Stop"
$here=$PSScriptRoot
$dir=Join-Path ([IO.Path]::GetTempPath()) ("LunarClock-QA-"+[guid]::NewGuid().ToString("N"))
[void][IO.Directory]::CreateDirectory($dir)
$csc="$env:SystemRoot\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
$repo=([regex]::Match((Get-Content "$here\Channel.cs" -Raw),'Repo="([^"]+)"')).Groups[1].Value
if(!$repo){throw "channel"}
Copy-Item "$here\*" $dir -Recurse
Push-Location $dir
try{
$rsa=[Security.Cryptography.RSACryptoServiceProvider]::new(2048)
$rsa.PersistKeyInCsp=$false
function Write-TestSignature($file,$out,$channel){
 $msg=$channel+[char]10+"0.8.8-2"+[char]10+(Get-FileHash $file).Hash
 $sig=$rsa.SignData([Text.Encoding]::ASCII.GetBytes($msg),"SHA256")
 [Convert]::ToBase64String($sig)|Set-Content $out -Encoding ascii
}
$original=Get-Content Channel.cs -Raw
$test=$original -replace '<RSAKeyValue>.*</RSAKeyValue>',$rsa.ToXmlString($false)
$test|Set-Content Channel.cs -Encoding utf8
& $csc /nologo /codepage:65001 /r:System.Web.Extensions.dll /out:Check.exe tests\UpdateQA.cs Updates.cs Channel.cs
if($LASTEXITCODE){throw 'qa compile'}
function New-TestBuild($name){
 & $csc /nologo /target:winexe /win32icon:temple.ico /platform:x64 /optimize+ /codepage:65001 /resource:days.gz,days /resource:birthdays.tsv,birthdays "/out:$name.exe" /r:System.Web.Extensions.dll /r:System.Windows.Forms.dll /r:System.Drawing.dll *.cs
 if($LASTEXITCODE){throw 'test build'}
}
$originalCalendar=Get-Content Calendar.cs -Raw -Encoding UTF8
$originalCalendar.Replace('static int Main(string[] args){','static int Main(string[] args){if(args.Length==1&&args[0]=="--qa-hold"){System.Threading.Thread.Sleep(30000);return 0;}')|Set-Content Calendar.cs -Encoding utf8
New-TestBuild previous
$originalCalendar|Set-Content Calendar.cs -Encoding utf8
($test -replace 'new PrivateVersion\("[0-9.-]+"\)','new PrivateVersion("0.8.8-2")')|Set-Content Channel.cs -Encoding utf8
New-TestBuild next
Write-TestSignature next.exe good.sig $repo
Write-TestSignature previous.exe broken.sig $repo
Write-TestSignature next.exe wrong.sig "other/repo"
& .\Check.exe trial previous.exe next.exe good.sig previous.exe broken.sig wrong.sig
if($LASTEXITCODE){throw 'qa failed'}
"QA $repo $dir"
}finally{$rsa.Dispose();Pop-Location}
