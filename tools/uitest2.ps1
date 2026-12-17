param([string]$Dir = "$env:TEMP\opencode\shots")
. "$PSScriptRoot\drive.ps1"
$h = Get-GameWindow
Write-Output "handle $h"
[Win2]::SetForegroundWindow($h) | Out-Null
Start-Sleep -Milliseconds 300
ClickClient 200 342
Start-Sleep -Milliseconds 300
ClickClient 200 342
Start-Sleep -Milliseconds 2000
Shot "$Dir\02_game.png"
