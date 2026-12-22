$ErrorActionPreference='Stop'
Push-Location (Split-Path $PSScriptRoot)
try {
 New-Item -ItemType Directory -Force target\release|Out-Null
 & "$env:SystemRoot\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:winexe /win32icon:calendar\temple.ico /platform:x64 /optimize+ /codepage:65001 /resource:calendar\days.gz,days /resource:calendar\birthdays.tsv,birthdays /out:target\release\almanac.exe /r:System.Web.Extensions.dll /r:System.Windows.Forms.dll /r:System.Drawing.dll calendar\*.cs
 if($LASTEXITCODE){throw 'Calendar build failed'}
}finally{Pop-Location}
