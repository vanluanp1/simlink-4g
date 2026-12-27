$ErrorActionPreference='Stop'
Set-Location -LiteralPath (Split-Path $PSScriptRoot -Parent)
$jdk=Get-ChildItem -LiteralPath .tools\android -Directory | Where-Object Name -like 'jdk-17*' | Select-Object -First 1
if($jdk){$env:JAVA_HOME=$jdk.FullName}
$java="$env:JAVA_HOME\bin"
$tools="$pwd\.tools\android\android-14"
$api="$pwd\.tools\android\android-10\android.jar"
$src="$pwd\android"
$out="$pwd\android\out"
$signing="$pwd\.tools\android"
$keyfile="$signing\simlink-release.p12"
$pass="$signing\signing.pass"
New-Item -ItemType Directory -Force -Path "$out\gen","$out\classes","$out\dex","$pwd\dist" | Out-Null
$apk="$pwd\dist\SimLink-Agent-1.1.0.apk"
function Assert-SimLinkStage([string]$stage) {if($LASTEXITCODE -ne 0){throw "Agent build failed at $stage"}}
& "$tools\aapt.exe" package -f -M "$src\AndroidManifest.xml" -I $api -S "$src\res" -J "$out\gen" -F "$out\raw.apk"
Assert-SimLinkStage 'aapt'
$files=(Get-ChildItem -LiteralPath "$src\src","$out\gen" -Recurse -File -Filter '*.java').FullName
& "$java\javac.exe" -encoding UTF-8 --release 8 -cp $api -d "$out\classes" $files
Assert-SimLinkStage 'javac'
& "$java\jar.exe" cf "$out\agent.jar" -C "$out\classes" .
Assert-SimLinkStage 'jar'
& "$java\java.exe" -cp "$tools\lib\d8.jar" com.android.tools.r8.D8 --min-api 26 --lib $api --output "$out\dex" "$out\agent.jar"
Assert-SimLinkStage 'd8'
& "$java\jar.exe" uf "$out\raw.apk" -C "$out\dex" classes.dex
Assert-SimLinkStage 'classes'
& "$tools\zipalign.exe" -f 4 "$out\raw.apk" "$out\aligned.apk"
Assert-SimLinkStage 'zipalign'
if(!(Test-Path $pass) -and !(Test-Path $keyfile)){
    $bytes=New-Object byte[] 32
    [Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($bytes)
    [IO.File]::WriteAllText($pass,[Convert]::ToBase64String($bytes))
}
$env:SIMLINK_SIGN=[IO.File]::ReadAllText($pass)
try{
    if(!(Test-Path $keyfile)){
        & "$java\keytool.exe" -genkeypair -keystore $keyfile -alias simlink -storepass:env SIMLINK_SIGN -keyalg RSA -keysize 3072 -validity 10000 -dname "CN=SimLink Agent"
        Assert-SimLinkStage 'keytool'
    }
    & "$java\java.exe" -jar "$tools\lib\apksigner.jar" sign --ks $keyfile --ks-pass env:SIMLINK_SIGN --out $apk "$out\aligned.apk"
    Assert-SimLinkStage 'sign'
    & "$java\java.exe" -jar "$tools\lib\apksigner.jar" verify --verbose $apk
    Assert-SimLinkStage 'verify'
}finally{Remove-Item Env:\SIMLINK_SIGN -ErrorAction SilentlyContinue}
Get-Item $apk | Format-List Name,Length
