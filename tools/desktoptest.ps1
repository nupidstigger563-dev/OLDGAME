param([string]$Dir = "$env:TEMP\opencode\desktopgame")
. "$PSScriptRoot\drive.ps1"
New-Item -ItemType Directory -Force $Dir | Out-Null
$env:GALLIUM_DRIVER="llvmpipe"; $env:LIBGL_ALWAYS_SOFTWARE="1"
Start-Process -FilePath "$env:USERPROFILE\Desktop\OLDGAME\PLAY OLDGAME.bat"
Start-Sleep -Seconds 7
Shot "$Dir\d01_menu.png"
ClickV 200 342
Start-Sleep -Seconds 2
Shot "$Dir\d02_game.png"
Key 0x57 700
Start-Sleep -Milliseconds 500
ClickV 780 380
Start-Sleep -Milliseconds 450
ClickV 780 380
Start-Sleep -Milliseconds 450
Shot "$Dir\d03_harvest.png"
Key 0x09
Start-Sleep -Milliseconds 500
Shot "$Dir\d04_craft.png"
Key 0x09
Start-Sleep -Milliseconds 300
Key 0x33
Start-Sleep -Milliseconds 300
Shot "$Dir\d05_ghost.png"
ClickV 800 380
Start-Sleep -Milliseconds 700
Shot "$Dir\d06_placed.png"
$p = Get-Process -Name OLDGAME -ErrorAction SilentlyContinue
Write-Output "alive=$([bool]$p)"
$p | Stop-Process -Force -ErrorAction SilentlyContinue
