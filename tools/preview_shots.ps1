# Снимает скриншоты всех вкладок меню в режиме предпросмотра.
# Использование: powershell -File tools\preview_shots.ps1 <папка_для_png> [вкладки, напр. "0,1"]
param([string]$OutDir, [string]$Tabs = "0,1,2,3,4,5")

$root = Split-Path -Parent $PSScriptRoot
$exe = Join-Path $root "target\debug\er-menu-preview.exe"
New-Item -ItemType Directory -Force $OutDir | Out-Null
foreach ($t in $Tabs.Split(",")) {
    $env:ER_MENU_TAB = $t
    $p = Start-Process -FilePath $exe -WorkingDirectory $OutDir -PassThru
    for ($i = 0; $i -lt 40 -and (Get-Process -Id $p.Id).MainWindowHandle -eq 0; $i++) { Start-Sleep -Milliseconds 250 }
    Start-Sleep -Milliseconds 1500
    & powershell -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot "screenshot_window.ps1") $p.Id (Join-Path $OutDir "tab$t.png")
    Stop-Process -Id $p.Id -Force
}
