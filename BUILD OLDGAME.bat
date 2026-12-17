@echo off
setlocal
cd /d "%~dp0"
echo Unblocking files (SmartScreen / "downloaded from internet" flag)...
powershell -NoProfile -ExecutionPolicy Bypass -Command "Get-ChildItem -Recurse -File -Path '%~dp0' -ErrorAction SilentlyContinue | Unblock-File -ErrorAction SilentlyContinue" >nul 2>nul
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
where cargo >nul 2>nul
if errorlevel 1 (
  echo.
  echo Rust / cargo was not found.
  echo Install it from https://rustup.rs then run this again.
  echo Or use the GitHub Actions build: Actions tab -^> "build" -^> Run workflow -^> download the artifact.
  pause
  exit /b 1
)
echo Building OLDGAME (release)...
cargo build --release
if errorlevel 1 (
  echo.
  echo BUILD FAILED - scroll up for the compile error.
  pause
  exit /b 1
)
echo.
echo Built: target\release\OLDGAME.exe
echo Run it from this folder (assets\ is picked up automatically), or copy it plus assets\ anywhere.
pause
