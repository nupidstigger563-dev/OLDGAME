@echo off
setlocal
cd /d "%~dp0"
rem remove the "downloaded from the internet" flag that makes SmartScreen block the exe
powershell -NoProfile -ExecutionPolicy Bypass -Command "Get-ChildItem -Recurse -File -Path '%~dp0' -ErrorAction SilentlyContinue | Unblock-File -ErrorAction SilentlyContinue" >nul 2>nul
set GALLIUM_DRIVER=llvmpipe
set LIBGL_ALWAYS_SOFTWARE=1
start "" "%~dp0OLDGAME.exe"
