param([string]$Out = "$env:TEMP\opencode\shot.png")
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
public class Win2 {
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref POINT p);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint flags);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int cmd);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint msg, IntPtr wp, IntPtr lp);
  [DllImport("user32.dll")] public static extern IntPtr SendMessage(IntPtr h, uint msg, IntPtr wp, IntPtr lp);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint dx, uint dy, uint d, UIntPtr e);
  [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr e);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
}
"@
$script:VW = 1280.0
$script:VH = 720.0
function Get-GameWindow {
  $pr = Get-Process -Name OLDGAME -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowTitle -eq "OLDGAME" } | Select-Object -First 1
  if ($pr) { return $pr.MainWindowHandle }
  return [IntPtr]::Zero
}
function Shot([string]$path) {
  $h = Get-GameWindow
  if ($h -eq [IntPtr]::Zero) { Write-Output "no game window"; return }
  $r = New-Object Win2+RECT
  [Win2]::GetWindowRect($h, [ref]$r) | Out-Null
  $w = $r.R - $r.L; $hh = $r.B - $r.T
  $bmp = New-Object System.Drawing.Bitmap $w, $hh
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $hdc = $g.GetHdc()
  [Win2]::PrintWindow($h, $hdc, 2) | Out-Null
  $g.ReleaseHdc($hdc)
  $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
  Write-Output "shot $path ${w}x${hh}"
}
function ScaleVP([double]$vx, [double]$vy) {
  $h = Get-GameWindow
  $cr = New-Object Win2+RECT
  [Win2]::GetClientRect($h, [ref]$cr) | Out-Null
  $cw = $cr.R; $ch = $cr.B
  $s = $ch / $script:VH
  $vw = $cw / $s
  $offx = ($vw - $script:VW) * 0.5
  if ($offx -lt 0) { $offx = 0 }
  return @([int](($vx + $offx) * $s), [int]($vy * $s))
}
# Virtual-coordinate click: message-based so it works even if the window isn't the OS foreground.
function ClickV([double]$vx, [double]$vy, [int]$right = 0) {
  $h = Get-GameWindow
  $p = ScaleVP $vx $vy
  $lp = [IntPtr](($p[1] -shl 16) -bor ($p[0] -band 0xFFFF))
  [Win2]::SendMessage($h, 0x0200, [IntPtr]0, $lp) | Out-Null   # WM_MOUSEMOVE
  Start-Sleep -Milliseconds 120
  if ($right -eq 0) {
    [Win2]::SendMessage($h, 0x0201, [IntPtr]1, $lp) | Out-Null
    Start-Sleep -Milliseconds 90
    [Win2]::SendMessage($h, 0x0202, [IntPtr]0, $lp) | Out-Null
  } else {
    [Win2]::SendMessage($h, 0x0204, [IntPtr]2, $lp) | Out-Null
    Start-Sleep -Milliseconds 90
    [Win2]::SendMessage($h, 0x0205, [IntPtr]0, $lp) | Out-Null
  }
  Start-Sleep -Milliseconds 160
}
function HoldV([double]$vx, [double]$vy, [int]$right = 0) {
  $h = Get-GameWindow
  $p = ScaleVP $vx $vy
  $lp = [IntPtr](($p[1] -shl 16) -bor ($p[0] -band 0xFFFF))
  [Win2]::SendMessage($h, 0x0200, [IntPtr]0, $lp) | Out-Null
  Start-Sleep -Milliseconds 100
  if ($right -eq 0) { [Win2]::SendMessage($h, 0x0201, [IntPtr]1, $lp) | Out-Null }
  else { [Win2]::SendMessage($h, 0x0204, [IntPtr]2, $lp) | Out-Null }
}
function ReleaseV([double]$vx, [double]$vy, [int]$right = 0) {
  $h = Get-GameWindow
  $p = ScaleVP $vx $vy
  $lp = [IntPtr](($p[1] -shl 16) -bor ($p[0] -band 0xFFFF))
  if ($right -eq 0) { [Win2]::SendMessage($h, 0x0202, [IntPtr]0, $lp) | Out-Null }
  else { [Win2]::SendMessage($h, 0x0205, [IntPtr]0, $lp) | Out-Null }
}
function Key([int]$vk, [int]$holdms = 90) {
  $h = Get-GameWindow
  [Win2]::SendMessage($h, 0x0100, [IntPtr]$vk, [IntPtr]1) | Out-Null
  Start-Sleep -Milliseconds $holdms
  [Win2]::SendMessage($h, 0x0101, [IntPtr]$vk, [IntPtr]0xC0000001) | Out-Null
  Start-Sleep -Milliseconds 120
}
function KeyDown([int]$vk) {
  $h = Get-GameWindow
  [Win2]::SendMessage($h, 0x0100, [IntPtr]$vk, [IntPtr]1) | Out-Null
}
function KeyUp([int]$vk) {
  $h = Get-GameWindow
  [Win2]::SendMessage($h, 0x0101, [IntPtr]$vk, [IntPtr]0xC0000001) | Out-Null
}
function Wheel([int]$delta = 1) {
  $h = Get-GameWindow
  $wp = [IntPtr](([int]($delta * 120)) -shl 16)
  [Win2]::SendMessage($h, 0x020A, $wp, [IntPtr]0) | Out-Null
  Start-Sleep -Milliseconds 120
}
