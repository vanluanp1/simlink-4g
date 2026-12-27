$ErrorActionPreference='Stop'
Set-Location -LiteralPath (Split-Path $PSScriptRoot -Parent)
$out=New-Item -ItemType Directory -Force -Path 'dist\SimLink-Agent-Kit'
$tools=New-Item -ItemType Directory -Force -Path "$out\platform-tools"
foreach($f in 'adb.exe','AdbWinApi.dll','AdbWinUsbApi.dll','source.properties','NOTICE.txt'){
    Copy-Item -LiteralPath "dist\SimLink-Portable\platform-tools\$f" -Destination $tools.FullName -Force
}
foreach($file in 'scripts\Activate-Agent.ps1','dist\SimLink-Portable\SimLink.exe','dist\SimLink-Portable\Xuat-Log.cmd','dist\SimLink-Portable\THIRD_PARTY.txt','dist\SimLink-Agent-1.1.0.apk','docs\AGENT.md'){
    Copy-Item -LiteralPath $file -Destination $out.FullName -Force
}
$text=[IO.File]::ReadAllText("$pwd\scripts\Activate-Agent.cmd") -replace "\r?\n","<NEWLINE>"
[IO.File]::WriteAllText("$out\Activate-Agent.cmd",$text.Replace("<NEWLINE>",[Environment]::NewLine),[Text.Encoding]::ASCII)
$payload=@('Activate-Agent.cmd','Activate-Agent.ps1','SimLink-Agent-1.1.0.apk','SimLink.exe','Xuat-Log.cmd','THIRD_PARTY.txt','AGENT.md','platform-tools\adb.exe','platform-tools\AdbWinApi.dll','platform-tools\AdbWinUsbApi.dll','platform-tools\NOTICE.txt','platform-tools\source.properties')
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zipPath="$pwd\dist\SimLink-Agent-Kit-1.1.2.zip"
$fs=[IO.File]::Open($zipPath,[IO.FileMode]::Create)
$zip=[IO.Compression.ZipArchive]::new($fs,[IO.Compression.ZipArchiveMode]::Create)
try {
  foreach ($file in $payload) {
    [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip,"$out\$file","SimLink-Agent-Kit/"+$file.Replace('\','/')) | Out-Null
  }
} finally { $zip.Dispose();$fs.Dispose() }
Get-Item -LiteralPath $zipPath | Select-Object Name,Length

# Build the source archive only from the project's maintained source tree.
$sourcePath="$pwd\dist\SimLink-Source-1.1.2.zip"
$paths=@('AGENTS.md','README.md','ROADMAP.md','CHANGELOG.md','Cargo.lock','Cargo.toml','build.rs','.gitignore','android\AndroidManifest.xml','assets\app.rc','assets\simlink.ico','installer\SimLink.iss')
$paths+=@(Get-ChildItem -LiteralPath 'src','docs','scripts','android\src','android\res','android\tests' -Recurse -File | Where-Object { $_.Extension -in @('.rs','.java','.xml','.md','.ps1','.cmd') } | ForEach-Object { $_.FullName.Substring($pwd.Path.Length+1) })
$fs=[IO.File]::Open($sourcePath,[IO.FileMode]::Create)
$zip=[IO.Compression.ZipArchive]::new($fs,[IO.Compression.ZipArchiveMode]::Create)
try {
    foreach ($file in $paths) {
        [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip,"$pwd\$file","SimLink/"+$file.Replace('\','/')) | Out-Null
    }
} finally { $zip.Dispose();$fs.Dispose() }
$files=@('SimLink-Portable-1.1.2-x64.zip','SimLink-Setup-1.1.2-x64.exe','SimLink-Portable\SimLink.exe','SimLink-Agent-1.1.0.apk','SimLink-Agent-Kit-1.1.2.zip','SimLink-Source-1.1.2.zip')
$checksums=foreach ($name in $files){
    $digest=(Get-FileHash -Algorithm SHA256 -LiteralPath "dist\$name").Hash
    "$digest  $name"
}
$checksums | Set-Content -LiteralPath 'dist\SHA256SUMS.txt' -Encoding ascii
$checksums | Set-Content -LiteralPath 'dist\SHA256SUMS-1.1.2.txt' -Encoding ascii
Get-Item -LiteralPath $sourcePath | Select-Object Name,Length
