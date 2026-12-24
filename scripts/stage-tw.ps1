# Stage a clean, pre-built TW installer and its calendar. Never publish private keys.
param([Parameter(Mandatory)][string]$Artifacts,[Parameter(Mandatory)][string]$Destination)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot
$version=[regex]::Match((Get-Content "$root/Cargo.toml" -Raw),'(?m)^version = "([0-9.]+-[1-9][0-9]*)"').Groups[1].Value
if(!$version -or $version -notmatch '^\d+\.\d+\.\d+-[1-9]\d*$'){throw 'Invalid TW revision'}
$dest=(New-Item -ItemType Directory -Force $Destination).FullName
Copy-Item "$Artifacts/plugin-launcher.exe" "$dest/WinRust.exe" -Force
$calendar="$dest/TianYunGong-Calendar-$version.exe"
Copy-Item "$root/payload/almanac.exe" $calendar -Force
& "$root/calendar/sign-release.ps1" -File $calendar
$hash=(Get-FileHash "$dest/WinRust.exe").Hash.ToLowerInvariant()
$manifest="$dest/manifest.txt"
[IO.File]::WriteAllLines($manifest,[string[]]@('winrust-manifest 1',"version v$version","$hash WinRust.exe"),[Text.UTF8Encoding]::new($false))
$vault=Join-Path $env:LOCALAPPDATA 'WinRust-TW-Signing'
$old=$env:WINRUST_SIGNING_KEY
$tmp=Join-Path $vault ([guid]::NewGuid().ToString('N'))
try {
    $env:WINRUST_SIGNING_KEY=$tmp
    $sealed=[IO.File]::ReadAllBytes("$vault/signing.dpapi")
    [IO.File]::WriteAllBytes($tmp,[Security.Cryptography.ProtectedData]::Unprotect($sealed,$null,'CurrentUser'))
    & "$Artifacts/winrust-sign.exe" sign $manifest "$dest/manifest.sig"
    if($LASTEXITCODE){throw 'Cannot sign TW manifest'}
}finally{
    $env:WINRUST_SIGNING_KEY=$old
    if(Test-Path -LiteralPath $tmp){Remove-Item -LiteralPath $tmp}
}
$env:TW_RELEASE=$dest
Push-Location $root
try{
    cargo test --locked --release -p plugin-launcher --test update_engine tw_signed_release_roundtrip -- --ignored
    if($LASTEXITCODE){throw 'TW verification failed'}
}finally{Pop-Location}
