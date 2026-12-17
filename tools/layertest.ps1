$env:GALLIUM_DRIVER="llvmpipe"; $env:LIBGL_ALWAYS_SOFTWARE="1"; $env:OLDGAME_AUTO="game"; $env:OLDGAME_CAP="2"; $env:OLDGAME_STARTPOS="-64,9,-31,0.44,-0.3"
foreach ($l in 685,686,694,695,696) {
  Get-Process -Name OLDGAME -ErrorAction SilentlyContinue | Stop-Process -Force
  $env:OLDGAME_TUFTHARD = "$l"
  $p = Start-Process -FilePath "OLDGAME_RUST\target\debug\OLDGAME.exe" -WorkingDirectory "OLDGAME_RUST" -PassThru
  Start-Sleep -Seconds 5
  & powershell -NoProfile -ExecutionPolicy Bypass -File OLDGAME_RUST\tools\winshot.ps1 -Out "$env:TEMP\opencode\layer_$l.png" -Proc OLDGAME | Out-Null
  $p | Stop-Process -Force -ErrorAction SilentlyContinue
}
