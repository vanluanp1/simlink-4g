$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath (Split-Path $PSScriptRoot -Parent)
if (Test-Path -LiteralPath '.tools\cargo\bin\cargo.exe') {
    $env:CARGO_HOME = "$pwd\.tools\cargo"
    $env:RUSTUP_HOME = "$pwd\.tools\rustup"
    $env:PATH = "$env:CARGO_HOME\bin;$env:PATH"
}
if (Test-Path '.tools\w64devkit\bin\windres.exe') {
    $env:PATH = "$pwd\.tools\w64devkit\bin;$env:PATH"
}
$sysroot = rustc --print sysroot
$gnu = "$sysroot\lib\rustlib\x86_64-pc-windows-gnu"
if (Test-Path "$gnu\bin\self-contained\x86_64-w64-mingw32-gcc.exe") {
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "$gnu\bin\self-contained\x86_64-w64-mingw32-gcc.exe"
    $env:LIBRARY_PATH = "$gnu\lib\self-contained"
    $env:PATH = "$env:PATH;$gnu\bin;$gnu\bin\self-contained"
}
if(Test-Path '.tools\platform-tools\adb.exe') { $env:PATH = "$pwd\.tools\platform-tools;$env:PATH" }
