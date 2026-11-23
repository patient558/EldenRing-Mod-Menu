# Собирает релиз для передачи: dist\ER-ModMenu-v<версия>.zip
#   ER-ModMenu-Setup.exe — установщик (DLL внутри)
#   manual\dinput8.dll   — та же DLL для ручной установки
#   README.txt
# Использование: powershell -ExecutionPolicy Bypass -File tools\build_release.ps1
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$env:Path = [Environment]::GetEnvironmentVariable('Path','Machine') + ';' + [Environment]::GetEnvironmentVariable('Path','User')

$version = (Select-String -Path "menu\Cargo.toml" -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
Write-Host "== building mod menu v$version (release)"
cargo build --release -p er-menu
if ($LASTEXITCODE -ne 0) { throw "menu build failed" }

$dll = Join-Path $root "target\release\dinput8.dll"
$env:ER_MENU_DLL = $dll
Write-Host "== building installer"
cargo build --release -p er-installer
if ($LASTEXITCODE -ne 0) { throw "installer build failed" }

$name = "ER-ModMenu-v$version"
$dist = Join-Path $root "dist\$name"
if (Test-Path $dist) { Remove-Item -Recurse -Force $dist }
New-Item -ItemType Directory -Force "$dist\manual" | Out-Null
Copy-Item "target\release\ER-ModMenu-Setup.exe" $dist
Copy-Item $dll "$dist\manual\dinput8.dll"
Copy-Item "release\README.txt" $dist
Copy-Item "crates\er-style\assets\fonts\OFL-*.txt", "crates\er-style\assets\fonts\LICENSE-Phosphor.txt" "$dist\manual"
Copy-Item "crates\libeldenring\LICENSE" "$dist\manual\LICENSE-AGPL.txt"

$zip = Join-Path $root "dist\$name.zip"
if (Test-Path $zip) { Remove-Item -Force $zip }
Compress-Archive -Path "$dist\*" -DestinationPath $zip
Write-Host "== done: $zip"
Get-ChildItem $dist -Recurse | Select-Object @{n='file';e={$_.FullName.Substring($dist.Length + 1)}}, Length | Format-Table -AutoSize
