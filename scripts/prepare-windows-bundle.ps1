# Genera la carpeta `entregables` con los ejecutables Windows y el WebView2Loader.dll.
# Ejecutar desde la raíz del workspace:
#   powershell -ExecutionPolicy Bypass -File .\scripts\prepare-windows-bundle.ps1

param(
    [string]$FakeLibDir = "$env:LOCALAPPDATA\Temp\opencode\mingw-fake-lib",
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

if (-not $SkipBuild) {
    if (Test-Path $FakeLibDir) {
        $env:RUSTFLAGS = "-L native=$FakeLibDir"
    } else {
        Write-Warning "No existe $FakeLibDir; compilando sin RUSTFLAGS (necesitarás un MinGW completo con libgcc)."
    }
    cargo build -p onvif-viewer
    if ($LASTEXITCODE -ne 0) { throw "Falló el build debug" }
    cargo build -p onvif-viewer --release
    if ($LASTEXITCODE -ne 0) { throw "Falló el build release" }
}

$dest = Join-Path $root "entregables"
New-Item -ItemType Directory -Force $dest | Out-Null

Copy-Item (Join-Path $root "target\debug\onvif-viewer.exe") (Join-Path $dest "onvif-viewer-windows-x86_64-debug.exe") -Force
Copy-Item (Join-Path $root "target\release\onvif-viewer.exe") (Join-Path $dest "onvif-viewer-windows-x86_64-release.exe") -Force

# webview2-com-sys descarga el SDK y deja el loader en out/x64. Tomamos el de release.
$loader = Get-ChildItem -Path (Join-Path $root "target\release\build\webview2-com-sys") `
    -Filter "WebView2Loader.dll" -Recurse -File |
    Where-Object { $_.FullName -replace '\\', '/' -match '/x64/WebView2Loader\.dll$' } |
    Select-Object -First 1

if (-not $loader) {
    throw "No se encontró WebView2Loader.dll en target/release/build/webview2-com-sys"
}

Copy-Item $loader.FullName (Join-Path $dest "WebView2Loader.dll") -Force
Copy-Item $loader.FullName (Join-Path $root "target\debug\WebView2Loader.dll") -Force
Copy-Item $loader.FullName (Join-Path $root "target\release\WebView2Loader.dll") -Force

Write-Host "Bundle generado en $dest"
Get-ChildItem $dest | Select-Object Name, Length
Get-ChildItem (Join-Path $dest "*.exe"), (Join-Path $dest "*.dll") | ForEach-Object {
    "{0}  {1}" -f (Get-FileHash $_.FullName -Algorithm SHA256).Hash, $_.Name
}
