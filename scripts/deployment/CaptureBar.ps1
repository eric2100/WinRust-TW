param([ValidateSet('Before','After','Restored')][string]$Mode='Before')
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
Add-Type 'using System;using System.Runtime.InteropServices;using System.Text;
public static class BarShot {
 public static IntPtr Bar(string n){return FindWindow(n,null);}
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string n,string t);
 [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
 [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
 [DllImport("user32.dll")] public static extern bool IsHungAppWindow(IntPtr h);
 [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h,[Out] int[] r);
 [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint flags);
 [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
}'
[void][BarShot]::SetProcessDPIAware()
function Write-Status($msg){Add-Content -Encoding UTF8 -LiteralPath "$PSScriptRoot\run.log" -Value "$(Get-Date -Format o) $Mode $msg"}
try{
if($Mode -eq 'Before'){[void][IO.Directory]::CreateDirectory((Join-Path $PSScriptRoot 'QA'))}
Add-Type -AssemblyName System.Windows.Forms; $count=[System.Windows.Forms.Screen]::AllScreens.Count;Write-Status "Screens $count";foreach($cls in 'topbar','topbar_second'){if($count -lt 2 -and $cls -eq 'topbar_second'){continue}
 . "$PSScriptRoot/Wait-Bar.ps1"
 $sizeFile="$PSScriptRoot\QA\$cls-size.txt"
 $expected=if($Mode -ne 'Before'){Get-Content $sizeFile -First 1}
 $script:lastRect=''
 try{
 Wait-Bar {
    $script:hw=[BarShot]::Bar($cls)
    if(!$hw){return 'missing'}
    $script:owner=[uint32]0
    [void][BarShot]::GetWindowThreadProcessId($hw,[ref]$script:owner)
    $process=Get-Process -Id $owner -ErrorAction SilentlyContinue
    if($process.ProcessName -ne 'topbar' -or $process.SessionId -ne [Diagnostics.Process]::GetCurrentProcess().SessionId){return 'wrong owner'}
    if([BarShot]::IsHungAppWindow($hw)){return 'hung'}
    if(![BarShot]::IsWindowVisible($hw)){return 'hidden'}
    $script:r=[int[]]::new(4)
    if(![BarShot]::GetWindowRect($hw,$r)){return 'missing rectangle'}
    $script:w=$r[2]-$r[0];$script:h=$r[3]-$r[1]
    if($w -le 0 -or $h -le 0 -or ($expected -and $expected -ne "$w,$h")){return "invalid size $w,$h expected $expected"}
    $key="$hw $owner $r"
    if($key -ne $script:lastRect){$script:lastRect=$key;return 'moving'}
    'ready'
 }
 }catch{throw "$cls owner=$owner hw=$hw $_"}
 if($Mode -eq "Before"){Set-Content $sizeFile "$w,$h"}elseif((Get-Content $sizeFile -First 1) -ne "$w,$h"){throw "Bar size changed"}
 $img=[Drawing.Bitmap]::new($w,$h)
 $g=[Drawing.Graphics]::FromImage($img)
 $dc=$g.GetHdc()
 try{$ok=[BarShot]::PrintWindow($hw,$dc,2)}finally{$g.ReleaseHdc($dc);$g.Dispose()}
 if(!$ok){
 $screen=[Drawing.Graphics]::FromImage($img)
 try{$screen.CopyFromScreen($r[0],$r[1],0,0,$img.Size)}finally{$screen.Dispose()}
 Write-Status "Captured visible $cls rectangle"
 }
 $img.Save("$PSScriptRoot\QA\$Mode-$cls.png",[Drawing.Imaging.ImageFormat]::Png)
 $img.Dispose()
 Write-Status "$cls active=$owner geometry=$($r -join ',')"
}
}catch{Write-Status $_.Exception.Message;exit 1}
