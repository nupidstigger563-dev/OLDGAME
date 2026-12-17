param([string]$Dir = "$env:TEMP\opencode\shots")
. "$PSScriptRoot\drive.ps1"
New-Item -ItemType Directory -Force $Dir | Out-Null
Shot "$Dir\01_menu.png"
ClickV 200 342
Start-Sleep -Milliseconds 1800
Shot "$Dir\02_game.png"
Key 0x1B
Start-Sleep -Milliseconds 500
Shot "$Dir\03_pause.png"
Key 0x1B
Start-Sleep -Milliseconds 300
Key 0x09
Start-Sleep -Milliseconds 500
Shot "$Dir\04_craft.png"
Key 0x09
Start-Sleep -Milliseconds 300
Key 0x49
Start-Sleep -Milliseconds 500
Shot "$Dir\05_inv.png"
Key 0x49
Start-Sleep -Milliseconds 300
Key 0x4D
Start-Sleep -Milliseconds 500
Shot "$Dir\06_map.png"
Key 0x4D
Start-Sleep -Milliseconds 200
Key 0x70
Start-Sleep -Milliseconds 500
Shot "$Dir\07_help.png"
Key 0x70
