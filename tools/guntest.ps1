param([string]$Dir = "$env:TEMP\opencode\gun")
. "$PSScriptRoot\drive.ps1"
New-Item -ItemType Directory -Force $Dir | Out-Null
$env:OLDGAME_AUTO = "game"
$env:OLDGAME_CAP = "2"
$env:GALLIUM_DRIVER = "llvmpipe"
$env:LIBGL_ALWAYS_SOFTWARE = "1"
$env:OLDGAME_GIVE = "rifle.ak=1,ammo.rifle=300,stonehatchet=1,metal.fragments=500,wood=500"
$env:OLDGAME_STARTPOS = "-64,9,-31,0.44,0.02"
$env:OLDGAME_TIME = "0.35"
$exe = Join-Path (Split-Path $PSScriptRoot -Parent) "target\debug\OLDGAME.exe"
$p = Start-Process -FilePath $exe -WorkingDirectory (Split-Path $PSScriptRoot -Parent) -PassThru
Start-Sleep -Seconds 6
# select the AK (slot 6 by default after starter? use hotbar wheel to find it) - press 6
Key 0x36
Start-Sleep -Milliseconds 300
Shot "$Dir\g0_before.png"
HoldV 800 360
for ($i = 1; $i -le 4; $i++) {
  Start-Sleep -Milliseconds 320
  Shot "$Dir\g$i.png"
}
ReleaseV 800 360
Start-Sleep -Milliseconds 500
Shot "$Dir\g5_after.png"
Key 0x52
Start-Sleep -Milliseconds 900
Shot "$Dir\g6_reload.png"
Write-Output "alive=$(-not $p.HasExited)"
$p | Stop-Process -Force -ErrorAction SilentlyContinue
