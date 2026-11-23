# Клик в окне по координатам относительно окна. Окно — главное окно процесса или хэндл (-Handle).
param([int]$ProcessId, [int]$X, [int]$Y, [long]$Handle = 0)

Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class Mouse {
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint x, uint y, uint d, UIntPtr e);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
}
"@
$h = if ($Handle -ne 0) { [IntPtr]$Handle } else { (Get-Process -Id $ProcessId).MainWindowHandle }
[Mouse]::SetForegroundWindow($h) | Out-Null
$r = New-Object Mouse+RECT
[Mouse]::GetWindowRect($h, [ref]$r) | Out-Null
[Mouse]::SetCursorPos($r.L + $X, $r.T + $Y) | Out-Null
Start-Sleep -Milliseconds 150
[Mouse]::mouse_event(0x2, 0, 0, 0, [UIntPtr]::Zero)
Start-Sleep -Milliseconds 60
[Mouse]::mouse_event(0x4, 0, 0, 0, [UIntPtr]::Zero)
