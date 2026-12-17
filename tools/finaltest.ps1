param([string]$Dir = "$env:TEMP\opencode\final")
. "$PSScriptRoot\drive.ps1"
New-Item -ItemType Directory -Force $Dir | Out-Null
$env:OLDGAME_AUTO = "game"
$env:OLDGAME_CAP = "2"
$env:GALLIUM_DRIVER = "llvmpipe"
$env:LIBGL_ALWAYS_SOFTWARE = "1"
$env:OLDGAME_STARTPOS = "-63,9.2,-30,0.9,-0.05"
$env:OLDGAME_TIME = "0.33"
$env:OLDGAME_GIVE = "rifle.ak=1,ammo.rifle=90,stonehatchet=1,metal.fragments=400,wood=600,stones=400,furnace=1,campfire=1,sleepingbag=1"
$exe = Join-Path (Split-Path $PSScriptRoot -Parent) "target\debug\OLDGAME.exe"
$p = Start-Process -FilePath $exe -WorkingDirectory (Split-Path $PSScriptRoot -Parent) -PassThru
Start-Sleep -Seconds 6
Shot "$Dir\f01_world.png"
# harvest a nearby tree with slot 1 rock
ClickV 800 400
Start-Sleep -Milliseconds 700
ClickV 800 400
Start-Sleep -Milliseconds 700
Shot "$Dir\f02_harvest.png"
# planner -> place foundation then wall
Key 0x33
Start-Sleep -Milliseconds 300
ClickV 800 380
Start-Sleep -Milliseconds 600
ClickV 640 360
Key 0x52  # rotate piece with planner = next piece? (we use RMB; try R? no) 
Start-Sleep -Milliseconds 200
ClickV 640 360
Start-Sleep -Milliseconds 400
Shot "$Dir\f03_build.png"
# deploy campfire: switch to inventory I, find campfire by clicking? simpler: give in bar not set
Key 0x09
Start-Sleep -Milliseconds 500
Shot "$Dir\f04_craft.png"
Key 0x09
# walk forward
KeyDown 0x57
Start-Sleep -Milliseconds 1200
KeyUp 0x57
Shot "$Dir\f05_walk.png"
# AK test
Key 0x36
Start-Sleep -Milliseconds 250
HoldV 800 360
Start-Sleep -Milliseconds 1200
Shot "$Dir\f06_fire.png"
ReleaseV 800 360
Start-Sleep -Milliseconds 500
Shot "$Dir\f07_after.png"
Write-Output "alive=$(-not $p.HasExited)"
$p | Stop-Process -Force -ErrorAction SilentlyContinue
