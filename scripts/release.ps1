param([string]$PlatformTools='.tools\platform-tools',[string]$ISCC='.tools\inno\ISCC.exe')
. "$PSScriptRoot\env.ps1"
$version='1.1.2'
cargo fmt --check
if ($LASTEXITCODE) { throw 'Run cargo fmt' }
cargo clippy --locked --release --all-targets -- -D warnings
if ($LASTEXITCODE) { throw 'Lint failed' }
cargo test --locked --release
if ($LASTEXITCODE) { throw 'Tests failed' }
cargo build --locked --release
if ($LASTEXITCODE) { throw 'Build failed' }
$out="$pwd\dist\SimLink-Portable"
$tools="$out\platform-tools"
New-Item -ItemType Directory -Path $tools -Force | Out-Null
Copy-Item -LiteralPath 'target\release\simlink.exe' -Destination "$out\SimLink.exe" -Force
foreach ($f in 'adb.exe','AdbWinApi.dll','AdbWinUsbApi.dll','NOTICE.txt','source.properties') {
    Copy-Item -LiteralPath "$PlatformTools\$f" -Destination $tools -Force
}
Copy-Item -LiteralPath 'README.md','docs\TROUBLESHOOTING.md' -Destination $out -Force
$cmd=[IO.File]::ReadAllText("$pwd\scripts\Xuat-Log.cmd") -replace "\r?\n",[Environment]::NewLine
[IO.File]::WriteAllText("$out\Xuat-Log.cmd",$cmd,[Text.Encoding]::ASCII)
Set-Content -LiteralPath "$out\portable.flag" -Value 'Keep data in runtime' -Encoding ascii
$meta = (cargo metadata --offline --locked --format-version=1 --filter-platform x86_64-pc-windows-gnu) -join [Environment]::NewLine | ConvertFrom-Json
if ($LASTEXITCODE) { throw 'Missing package metadata' }
$utf8 = [Text.UTF8Encoding]::new($false)
$writer = [IO.StreamWriter]::new("$out\THIRD_PARTY.txt",$false,$utf8)
try {
    $writer.WriteLine('SimLink dependencies. For Android Platform Tools, see platform-tools/NOTICE.txt.')
    foreach ($pkg in $meta.packages) {
        if ($pkg.name -eq 'simlink') { continue }
        $writer.WriteLine("----- $($pkg.name) $($pkg.version) | $($pkg.license) | $($pkg.repository) -----")
        $root = Split-Path -Parent $pkg.manifest_path
        $licenses = Get-ChildItem -LiteralPath $root -File | Where-Object Name -Match '^(LICENSE|LICENCE|COPYING|NOTICE)([.-].*)?$'
        foreach ($license in $licenses) { $writer.WriteLine([IO.File]::ReadAllText($license.FullName)) }
    }
} finally { $writer.Dispose() }
# Whitelist payload paths. Do not package runtime, logs, ADB keys or personal settings.
$payload=@('SimLink.exe','Xuat-Log.cmd','README.md','TROUBLESHOOTING.md','portable.flag','THIRD_PARTY.txt','platform-tools\adb.exe','platform-tools\AdbWinApi.dll','platform-tools\AdbWinUsbApi.dll','platform-tools\NOTICE.txt','platform-tools\source.properties')
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zipPath="$pwd\dist\SimLink-Portable-$version-x64.zip"
$fs=[IO.File]::Open($zipPath,[IO.FileMode]::Create)
$zip=[IO.Compression.ZipArchive]::new($fs,[IO.Compression.ZipArchiveMode]::Create)
try {
    foreach ($name in $payload) {
        [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip,"$out\$name","SimLink-Portable/"+$name.Replace('\','/')) | Out-Null
    }
} finally { $zip.Dispose();$fs.Dispose() }
& $ISCC /Q "installer\SimLink.iss"
if ($LASTEXITCODE) { throw 'Setup failed' }
$hashes=Get-FileHash -Algorithm SHA256 -LiteralPath $zipPath,"$pwd\dist\SimLink-Setup-$version-x64.exe","$out\SimLink.exe"
$hashes | ForEach-Object { "$($_.Hash)  $(Split-Path -Leaf $_.Path)" } | Set-Content -LiteralPath 'dist\SHA256SUMS.txt' -Encoding ascii
Get-Content 'dist\SHA256SUMS.txt'
