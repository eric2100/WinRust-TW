# Only signs a local calendar binary. No network or publication.
param([Parameter(Mandatory=$true)][string]$File)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Security
$source=Get-Content "$PSScriptRoot\Channel.cs" -Raw
$repo=[regex]::Match($source,'Repo="(eric2100/[a-zA-Z0-9-]+)"').Groups[1].Value
$version=[regex]::Match($source,'new PrivateVersion\("([0-9.-]+)"\)').Groups[1].Value
$key=[regex]::Match($source,'Key="([^"]+)"').Groups[1].Value
$asset=Get-Item -LiteralPath $File
if(!$repo -or !$version -or $asset.Name -cne "TianYunGong-Calendar-$version.exe" -or $asset.VersionInfo.FileVersion -ne $version.Replace('-','.')){throw 'Incorrect release asset'}
$vault=Join-Path $env:LOCALAPPDATA ("LunarClockSigning\"+$repo.Split('/')[1]+".dpapi")
$rsa=[Security.Cryptography.RSACryptoServiceProvider]::new()
$rsa.PersistKeyInCsp=$false
try{
 $rsa.ImportCspBlob([Security.Cryptography.ProtectedData]::Unprotect([IO.File]::ReadAllBytes($vault),$null,'CurrentUser'))
 if($rsa.ToXmlString($false) -cne $key){throw "Signing identity mismatch"}
 $message=$repo+[char]10+$version+[char]10+(Get-FileHash -LiteralPath $asset.FullName).Hash
 $bytes=[Text.Encoding]::ASCII.GetBytes($message)
 $signature=$rsa.SignData($bytes,"SHA256")
 if(!$rsa.VerifyData($bytes,"SHA256",$signature)){throw 'Signature failed'}
 [IO.File]::WriteAllText($asset.FullName+".sig",[Convert]::ToBase64String($signature),[Text.Encoding]::ASCII)
}finally{$rsa.Dispose()}
