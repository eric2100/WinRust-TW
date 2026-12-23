function Wait-Bar([scriptblock]$Probe,[int]$Attempts=240,[int]$Delay=250){
    $stable=0
    for($i=0;$i -lt $Attempts;$i++){
        $state=& $Probe
        if($state -eq 'ready'){
            if(++$stable -ge 2){return}
        }else{$stable=0}
        if($Delay){Start-Sleep -Milliseconds $Delay}
    }
    throw "timeout: $state"
}
