param([string]$Serial="",[switch]$Install,[switch]$Stop,[switch]$Repack)
$ErrorActionPreference='Stop'
if(($Stop -and $Install) -or ($Repack -and ($Stop -or $Install))){throw 'Use only one operation at a time.'}
$root=$PSScriptRoot
if (!(Test-Path "$root\SimLink.exe") -and (Test-Path "$root\..\Cargo.toml")) {
    $root=[IO.Path]::GetFullPath("$PSScriptRoot\..\dist")
    $adb="$root\SimLink-Portable\platform-tools\adb.exe"
    $bin="$root\SimLink-Portable\SimLink.exe"
} else {
    $adb="$root\platform-tools\adb.exe"
    $bin="$root\SimLink.exe"
}
$apk="$root\SimLink-Agent-1.1.0.apk"
function Invoke-Phone([string]$Command) {
    $response=& $adb -s $Serial shell $Command
    if($LASTEXITCODE -ne 0){throw "OPPO did not complete this operation. Unlock it and check USB."}
    return ($response -join [Environment]::NewLine).Trim()
}
if (!(Test-Path -LiteralPath $adb)){throw "Missing platform-tools. Use the complete activation kit."}
$phones=@(& $adb devices -l | Where-Object {$_ -match '^\S+\s+device\s+.*model:PCHM10\s'} | ForEach-Object {($_ -split '\s+')[0]})
if (!$Serial -and $phones.Count -eq 1){$Serial=$phones[0]}
if (!$Serial -or $Serial -notmatch '^[A-Za-z0-9_.-]+$' -or $Serial -cnotin $phones){throw 'Connect one authorized PCHM10 and unlock it on this trusted computer.'}
if ((Invoke-Phone 'getprop ro.product.brand') -ine 'OPPO'){throw 'Not an OPPO phone'}
$package='vn.simlink.agent'
$pkg=(& $adb -s $Serial shell pm path $package | Select-Object -First 1)
if($pkg -and !$Install){
    $installedHash=(Invoke-Phone 'p=$(pm path vn.simlink.agent | head -n 1 | cut -c9-); sha256sum "$p" | cut -c1-64')
    if($installedHash -ne (Get-FileHash -Algorithm SHA256 -LiteralPath $apk).Hash){throw "Different APK found. Check the installation before using -Install."}
}
if($Stop){
    if($pkg){
        $null=Invoke-Phone 'p=$(pm path vn.simlink.agent | head -n 1 | cut -c9-); CLASSPATH="$p" app_process /system/bin vn.simlink.agent.Bridge stop'
        $null=Invoke-Phone 'am force-stop vn.simlink.agent'
    }
    Write-Output 'Agent stopped on the selected OPPO.'
    return
}
if($Repack -and !$pkg){throw 'Install and activate Agent first.'}
if(!$pkg -or $Install){
    Write-Output 'Unlock the OPPO. Approve SimLink Agent on the phone if ColorOS asks.'
    & $adb -s $Serial install --no-incremental -r $apk
    if ($LASTEXITCODE){
        $destination='/sdcard/Download/SimLink-Agent-1.1.0.apk'
        $exists=Invoke-Phone "if [ -e $destination ]; then echo yes; else echo no; fi"
        if($exists -eq 'no'){
            & $adb -s $Serial push $apk $destination
            if($LASTEXITCODE){throw 'Could not copy the APK. Unlock the OPPO and retry.'}
        }
        $downloadHash=Invoke-Phone "sha256sum $destination | cut -c1-64"
        if($downloadHash -ne (Get-FileHash -Algorithm SHA256 -LiteralPath $apk).Hash){throw 'Another file is in Download. Check the APK before continuing.'}
        Write-Output 'Tren OPPO, mo Quan ly tep > Download > SimLink-Agent-1.1.0.apk. Chon Cai dat, sau do Mo.'
        Write-Output 'Waiting up to 2 minutes for installation on OPPO. You can also run Activate-Agent again later.'
        $found=$null
        $until=(Get-Date).AddMinutes(2)
        do {
            Start-Sleep -Seconds 3
            $pkg=(& $adb -s $Serial shell pm path $package | Select-Object -First 1)
            if($pkg){
                $found=Invoke-Phone 'p=$(pm path vn.simlink.agent | head -n 1 | cut -c9-); sha256sum "$p" | cut -c1-64'
                if($found -eq $downloadHash){break}
            }
        } while((Get-Date) -lt $until)
        if($found -ne $downloadHash){throw 'Install the verified APK on OPPO, then relaunch Activate-Agent.'}
    }
}
$path=Invoke-Phone 'pm path vn.simlink.agent'
if($path -notmatch '^package:/data/app/.+/base\.apk$'){throw 'Agent package not found'}
$installedHash=(Invoke-Phone 'p=$(pm path vn.simlink.agent | head -n 1 | cut -c9-); sha256sum "$p" | cut -c1-64')
if($installedHash -ne (Get-FileHash -Algorithm SHA256 -LiteralPath $apk).Hash){throw "APK integrity check failed."}
if(!$Repack){$null=Invoke-Phone 'am start -W -n vn.simlink.agent/.MainActivity'}
$key=Invoke-Phone 'content read --uri content://vn.simlink.agent.keys/pc'
if($key -cnotmatch '^[0-9a-f]{64}$'){throw 'Cannot read the SimLink pairing key. Open the app on OPPO first.'}
if(!$Repack){
$null=Invoke-Phone 'p=$(pm path vn.simlink.agent | head -n 1 | cut -c9-); CLASSPATH="$p" app_process /system/bin vn.simlink.agent.Bridge stop'
Start-Sleep -Seconds 3
$null=Invoke-Phone 'umask 077; p=$(pm path vn.simlink.agent | head -n 1 | cut -c9-); export CLASSPATH="$p"; nohup setsid app_process /system/bin vn.simlink.agent.Bridge </dev/null >/data/local/tmp/simlink-agent.log 2>&1 &'
Start-Sleep -Seconds 5
$ping=Invoke-Phone 'p=$(pm path vn.simlink.agent | head -n 1 | cut -c9-); CLASSPATH="$p" app_process /system/bin vn.simlink.agent.Bridge ping'
if($ping -ne 'OK'){throw 'Agent helper did not start. Open SimLink Agent on OPPO and activate again.'}
$null=Invoke-Phone 'svc usb setScreenUnlockedFunctions rndis'
}
$folder=Join-Path $root "SimLink-PC"
New-Item -ItemType Directory -Force -Path $folder | Out-Null
Copy-Item -LiteralPath $bin -Destination "$folder\SimLink.exe" -Force
foreach($f in 'THIRD_PARTY.txt','AGENT.md','Xuat-Log.cmd'){
    $item=Join-Path $root $f
    if(!(Test-Path $item)){$item=Join-Path "$root\SimLink-Portable" $f}
    if(Test-Path $item){Copy-Item -LiteralPath $item -Destination $folder -Force}
}
[IO.File]::WriteAllText("$folder\agent.key",$key,[Text.Encoding]::ASCII)
$key=$null
$sha=[Security.Cryptography.SHA256]::Create()
try{
    $pin=[BitConverter]::ToString($sha.ComputeHash([Text.Encoding]::ASCII.GetBytes($Serial.ToLowerInvariant()))).Replace('-','').ToLowerInvariant()
}finally{$sha.Dispose()}
[IO.File]::WriteAllText("$folder\agent.mode","SimLink USB"+[Environment]::NewLine+$pin,[Text.Encoding]::ASCII)
[IO.File]::WriteAllText("$folder\portable.flag","portable")
$payload=@('SimLink.exe','agent.key','agent.mode','portable.flag','THIRD_PARTY.txt','AGENT.md','Xuat-Log.cmd')
if(!(Test-Path -LiteralPath "$folder\AGENT.md")){Copy-Item -LiteralPath "$PSScriptRoot\..\docs\AGENT.md" -Destination $folder}
New-Item -ItemType Directory -Force -Path "$folder\platform-tools" | Out-Null
foreach($tool in 'adb.exe','AdbWinApi.dll','AdbWinUsbApi.dll','NOTICE.txt','source.properties'){
    Copy-Item -LiteralPath (Join-Path (Split-Path $adb -Parent) $tool) -Destination "$folder\platform-tools" -Force
    $payload+="platform-tools\$tool"
}
$transfer=Join-Path $root 'PC-KHAC'
New-Item -ItemType Directory -Force -Path $transfer | Out-Null
Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
$privateZip=Join-Path $transfer 'SimLink-PC-Private.zip'
$tmp=Join-Path $root ("private-build-"+[guid]::NewGuid().ToString('N')+".tmp")
$zip=[IO.Compression.ZipFile]::Open($tmp,[IO.Compression.ZipArchiveMode]::Create)
try{
    foreach($file in $payload){
        [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip,"$folder\$file",$file.Replace('\','/')) | Out-Null
    }
}finally{$zip.Dispose()}
Move-Item -LiteralPath $tmp -Destination $privateZip -Force
$probe=Start-Process "$folder\SimLink.exe" -ArgumentList '--agent-check' -WindowStyle Hidden -Wait -PassThru
if($probe.ExitCode -eq 0){Write-Output 'Verified: Agent is connected to mobile data over USB.'}
elseif($probe.ExitCode -eq 3){Write-Warning 'Agent connected. Turn off phone Wi-Fi and enable mobile data.'}
else{Write-Warning 'Pairing saved but no USB response. Open Agent on OPPO, enable USB tethering and try again.'}
Write-Output "Created $transfer\SimLink-PC-Private.zip"
Write-Output "PRIVATE: only copy to computers you trust. This includes the USB control key for your phone."
Write-Output "Agent is the default. Use optional ADB only on trusted PCs. Reactivate here after an Android restart."
