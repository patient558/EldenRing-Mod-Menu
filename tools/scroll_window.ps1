# Прокрутка колесом мыши в окне (по хэндлу) в точке X,Y относительно окна. Ticks < 0 — вниз.
param([long]$Handle, [int]$X, [int]$Y, [int]$Ticks = -5)
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class Wheel {
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint x, uint y, int d, UIntPtr e);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
}
"@
$h = [IntPtr]$Handle
[Wheel]::SetForegroundWindow($h) | Out-Null
$r = New-Object Wheel+RECT
[Wheel]::GetWindowRect($h, [ref]$r) | Out-Null
[Wheel]::SetCursorPos($r.L + $X, $r.T + $Y) | Out-Null
Start-Sleep -Milliseconds 150
$dir = [Math]::Sign($Ticks)
for ($i = 0; $i -lt [Math]::Abs($Ticks); $i++) {
    [Wheel]::mouse_event(0x800, 0, 0, 120 * $dir, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 40
}
