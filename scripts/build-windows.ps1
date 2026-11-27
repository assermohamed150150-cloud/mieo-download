# One-command Windows build for mieo Download.
# Produces: NSIS installer, MSI, and a portable folder. Requires:
#   - Rust (rustup.rs)  - Node is NOT required (UI is prebuilt in src-ui/dist)
#   - Tauri CLI: cargo install tauri-cli --version "^2"
param([switch]$PortableOnly)

$ErrorActionPreference = "Stop"
$root = Resolve-Path "$PSScriptRoot\.."
Set-Location $root

Write-Host "==> Building engine CLI (release)"
cargo build --release -p mieo-cli

if ($PortableOnly) {
  Write-Host "==> Portable build only"
} else {
  Write-Host "==> Building Tauri app (installer + MSI)"
  cargo tauri build
}

$out = "releases"
New-Item -ItemType Directory -Force "$out\Portable", "$out\Installer" | Out-Null

# Portable: exe + cli + extension + docs, no installation needed.
Copy-Item "src-tauri\target\release\mieo-download-app.exe" "$out\Portable\mieo Download.exe" -ErrorAction SilentlyContinue
Copy-Item "target\release\mieo-cli.exe" "$out\Portable\" -ErrorAction SilentlyContinue
Copy-Item "browser-extension" "$out\Portable\browser-extension" -Recurse -Force
Copy-Item "scripts\register-host.ps1" "$out\Portable\"

Get-ChildItem "src-tauri\target\release\bundle\nsis\*.exe" -ErrorAction SilentlyContinue |
  Copy-Item -Destination "$out\Installer\"
Get-ChildItem "src-tauri\target\release\bundle\msi\*.msi" -ErrorAction SilentlyContinue |
  Copy-Item -Destination "$out\Installer\"

Write-Host ""
Write-Host "Done. Installer in $out\Installer, portable in $out\Portable"
Write-Host "Windows SmartScreen may warn because the exe is unsigned; choose 'More info' -> 'Run anyway'."
