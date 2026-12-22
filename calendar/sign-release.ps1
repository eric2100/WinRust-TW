# Only signs a local calendar binary. No network or publication.
param([Parameter(Mandatory=$true)][string]$File)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Security
$repo="eric2100/WinRust-R5-Private"
$version=(Get-Content "$PSScriptRoot/Cargo.toml"|Where-Object {$_ -match '^version='}|Select-Object -First 1).Split('"')[1]
$key=[IO.File]::ReadAllText("$PSScriptRoot/key.xml")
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
