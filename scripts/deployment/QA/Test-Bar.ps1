$ErrorActionPreference='Stop'
. "$PSScriptRoot/../Wait-Bar.ps1"
$i=0
$x=Wait-Bar { $script:i++;if($script:i -lt 50){'hidden'}else{'ready'} } 60 0
if($i -ne 51){throw "unstable $i"}
foreach($state in 'hidden','wrong owner','hung','invalid size'){
 try{Wait-Bar {$state} 3 0;throw 'accepted'}catch{if(!$_.Exception.Message.Contains("timeout: $state")){throw}}
}
