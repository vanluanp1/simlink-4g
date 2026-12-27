@echo off
setlocal
cd /d "%~dp0"
title SimLink Agent - OPPO
echo SimLink Agent - Trusted PC activation
echo Unlock the OPPO, keep the screen on and allow SimLink Agent installation if prompted.
echo Existing USB debugging permission is required on this computer only.
echo.
powershell.exe -NoProfile -File "%~dp0Activate-Agent.ps1"
if errorlevel 1 (
  echo Activation failed. Check the OPPO screen and USB connection.
) else (
  echo Copy PC-KHAC\SimLink-PC-Private.zip only to trusted PCs.
)
pause
