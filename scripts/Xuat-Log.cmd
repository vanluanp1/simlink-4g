@echo off
setlocal
cd /d "%~dp0"
title SimLink - Xuat log ho tro
if not exist "%~dp0SimLink.exe" (
  echo Khong tim thay SimLink.exe. Hay giai nen toan bo goi truoc.
  pause
  exit /b 1
)
start "" /wait "%~dp0SimLink.exe" --export-log --open
if errorlevel 1 (
  echo Khong tao duoc bao cao. Kiem tra quyen ghi, dung luong va SimLink.exe.
  pause
  exit /b 1
)
endlocal
