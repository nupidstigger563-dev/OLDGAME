param([string]$Dir = "$env:TEMP\opencode\shots6")
. "$PSScriptRoot\drive.ps1"
New-Item -ItemType Directory -Force $Dir | Out-Null
$env:OLDGAME_AUTO = "game"
$env:OLDGAME_CAP = "2"
$env:GALLIUM_DRIVER = "llvmpipe"
$env:LIBGL_ALWAYS_SOFTWARE = "1"
$env:OLDGAME_STARTPOS = "18,12,-22,0.9,-0.03"
$env:OLDGAME_TIME = "0.34"
$env:OLDGAME_GIVE = "rifle.ak=1,ammo.rifle=120,stonehatchet=1,apple=5,bandage=3,furnace=1,campfire=1,wood=500,stones=300,metal.fragments=200"
$exe = Join-Path (Split-Path $PSScriptRoot -Parent) "target\debug\OLDGAME.exe"
$p = Start-Process -FilePath $exe -WorkingDirectory (Split-Path $PSScriptRoot -Parent) -PassThru
Start-Sleep -Seconds 6
Shot "$Dir\a1_world.png"
Key 0x33   # slot 3? (bar assignments: 1 rock,2 torch,3 planner,4 hammer from starter; give shifted?) 
Start-Sleep -Milliseconds 400
Shot "$Dir\a2_planner.png"
ClickV 800 360
Start-Sleep -Milliseconds 700
Shot "$Dir\a3_placed.png"
Key 0x31
Start-Sleep -Milliseconds 200
for ($i = 0; $i -lt 3; $i++) { ClickV 800 360; Start-Sleep -Milliseconds 300 }
Shot "$Dir\a4_swing.png"
Key 0x09
Start-Sleep -Milliseconds 500
Shot "$Dir\a5_craft.png"
Key 0x1B
Key 0x49
Start-Sleep -Milliseconds 500
Shot "$Dir\a6_inv.png"
Key 0x1B
Key 0x4D
Start-Sleep -Milliseconds 500
Shot "$Dir\a7_map.png"
Key 0x1B
Write-Output "alive=$(-not $p.HasExited)"
$p | Stop-Process -Force -ErrorAction SilentlyContinue
