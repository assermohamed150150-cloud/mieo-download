# Registers the mieo Download native messaging host for Chrome and Edge (current user only).
# The host is mieo-cli.exe directly: it detects the browser's origin argument and enters
# native-host mode by itself, so no wrapper file is involved.
param([string]$InstallDir = "$PSScriptRoot\..")

$cli = Join-Path (Resolve-Path $InstallDir) "mieo-cli.exe"
$dest = Join-Path $env:LOCALAPPDATA "mieo-download"
New-Item -ItemType Directory -Force $dest | Out-Null
$manifest = Get-Content (Join-Path $PSScriptRoot "..\browser-extension\native-host-manifest.json") -Raw | ConvertFrom-Json
$manifest.path = "$cli"
$manifestFile = Join-Path $dest "com.mieo.download.json"
$manifest | ConvertTo-Json -Depth 5 | Set-Content $manifestFile -Encoding UTF8

foreach ($k in @(
  "HKCU:\Software\Google\Chrome\NativeMessagingHosts\com.mieo.download",
  "HKCU:\Software\Microsoft\Edge\NativeMessagingHosts\com.mieo.download")) {
  New-Item -Path $k -Force | Out-Null
  Set-ItemProperty -Path $k -Name "(Default)" -Value $manifestFile
}
Write-Host "mieo Download native host registered -> $manifestFile (host: $cli)"
