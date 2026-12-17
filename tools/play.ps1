param([string]$Dir = "$env:TEMP\opencode\shots", [string]$EnvMode = "game", [string]$Extra = "")
. "$PSScriptRoot\drive.ps1"
New-Item -ItemType Directory -Force $Dir | Out-Null
$env:OLDGAME_AUTO = $EnvMode
$env:OLDGAME_CAP = "2"
$env:GALLIUM_DRIVER = "llvmpipe"
$env:LIBGL_ALWAYS_SOFTWARE = "1"
$exe = Join-Path (Split-Path $PSScriptRoot -Parent) "target\debug\OLDGAME.exe"
$env:OLDGAME_STARTPOS = "12,14,-10,0.6,-0.05"
$p = Start-Process -FilePath $exe -WorkingDirectory (Split-Path $PSScriptRoot -Parent) -PassThru
Start-Sleep -Seconds 6
Shot "$Dir\p01_start.png"
# look around a bit via WM_MOUSEMOVE deltas
for ($i = 0; $i -lt 10; $i++) {
  $h = Get-GameWindow
  [Win2]::SendMessage($h, 0x0200, [IntPtr]0, [IntPtr]0) | Out-Null
  [Win2]::SendMessage($h, 0x0200, [IntPtr]0, [IntPtr]((40 -shl 16) -bor 0)) | Out-Null
  Start-Sleep -Milliseconds 40
}
Shot "$Dir\p02_look.png"
Key 0x57 500
Shot "$Dir\p03_walk.png"
Key 0x09
Shot "$Dir\p04_craft.png"
Key 0x1B
Key 0x49
Shot "$Dir\p05_inv.png"
Key 0x1B
Key 0x4D
Shot "$Dir\p06_map.png"
Key 0x1B
Key 0x70
Shot "$Dir\p07_help.png"
Key 0x1B
$p | Stop-Process -Force -ErrorAction SilentlyContinue
