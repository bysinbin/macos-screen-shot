param(
    [switch]$Install,
    [switch]$AutoStart,
    [switch]$Run
)

$ErrorActionPreference = "Stop"

$RootDir = Split-Path -Parent $PSScriptRoot
Set-Location $RootDir

Write-Host "🎨 Windows uygulama ikonu üretiliyor..." -ForegroundColor Cyan
cargo run --release --bin generate_icon

Write-Host "🔨 Release derlemesi yapılıyor..." -ForegroundColor Cyan
cargo build --release --bin macos_screenshot

$DistDir = Join-Path $RootDir "dist"
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null

$BuiltExe = Join-Path $RootDir "target\release\macos_screenshot.exe"
$OutExe = Join-Path $DistDir "ScreenShot.exe"
Copy-Item -Force $BuiltExe $OutExe

Write-Host "✓ Derleme tamamlandı: $OutExe" -ForegroundColor Green

$TargetExe = $OutExe

if ($Install) {
    $InstallDir = Join-Path $env:LOCALAPPDATA "Programs\ScreenShot"
    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    $InstalledExe = Join-Path $InstallDir "ScreenShot.exe"

    # Çalışan eski örnek varsa kapat
    Get-Process -Name "ScreenShot" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 300

    Copy-Item -Force $OutExe $InstalledExe
    $TargetExe = $InstalledExe

    # Başlat Menüsü kısayolu oluştur
    $StartMenuDir = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"
    $ShortcutPath = Join-Path $StartMenuDir "ScreenShot.lnk"
    $WshShell = New-Object -ComObject WScript.Shell
    $Shortcut = $WshShell.CreateShortcut($ShortcutPath)
    $Shortcut.TargetPath = $InstalledExe
    $Shortcut.WorkingDirectory = $InstallDir
    $Shortcut.Description = "ScreenShot - Ekran Alıntısı ve İşaretleme Aracı"
    $Shortcut.IconLocation = "$InstalledExe,0"
    $Shortcut.Save()

    Write-Host "📲 Yüklendi: $InstalledExe" -ForegroundColor Green
    Write-Host "✓ Başlat Menüsü kısayolu oluşturuldu: $ShortcutPath" -ForegroundColor Green
}

if ($AutoStart) {
    $StartupDir = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\Startup"
    $StartupShortcut = Join-Path $StartupDir "ScreenShot.lnk"
    $WshShell = New-Object -ComObject WScript.Shell
    $Shortcut = $WshShell.CreateShortcut($StartupShortcut)
    $Shortcut.TargetPath = $TargetExe
    $Shortcut.WorkingDirectory = Split-Path -Parent $TargetExe
    $Shortcut.Description = "ScreenShot - Otomatik Başlatma"
    $Shortcut.IconLocation = "$TargetExe,0"
    $Shortcut.Save()

    Write-Host "🚀 Windows başlangıcına eklendi: $StartupShortcut" -ForegroundColor Green
}

if ($Run) {
    Write-Host "▶️ ScreenShot başlatılıyor..." -ForegroundColor Cyan
    Start-Process -FilePath $TargetExe
}
