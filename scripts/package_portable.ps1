param(
    [string]$Version = '',
    [string]$Executable = '',
    [string]$OutputDirectory = ''
)

$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent

if (-not $Version) {
    $conf = Get-Content (Join-Path $root 'src-tauri\tauri.conf.json') -Raw -Encoding UTF8 | ConvertFrom-Json
    $Version = [string]$conf.version
}
if (-not $Executable) {
    $Executable = Join-Path $root 'src-tauri\target\release\mhxy-growth-ledger.exe'
}
if (-not $OutputDirectory) {
    $OutputDirectory = Join-Path $root 'release-artifacts'
}
if (-not (Test-Path -LiteralPath $Executable)) {
    throw "没有找到发布版可执行文件：$Executable。请先运行 scripts\build.ps1。"
}

$OutputDirectory = [System.IO.Path]::GetFullPath($OutputDirectory)
New-Item -ItemType Directory -Force -Path $OutputDirectory | Out-Null
$bundleName = "mhxy-growth-ledger_${Version}_windows-x64"
$stage = Join-Path $OutputDirectory $bundleName
$zipPath = Join-Path $OutputDirectory "$bundleName-portable.zip"
$checksumPath = "$zipPath.sha256"

if (Test-Path -LiteralPath $stage) {
    Remove-Item -LiteralPath $stage -Recurse -Force
}
if (Test-Path -LiteralPath $zipPath) {
    Remove-Item -LiteralPath $zipPath -Force
}
New-Item -ItemType Directory -Force -Path $stage | Out-Null

Copy-Item -LiteralPath $Executable -Destination (Join-Path $stage 'mhxy-growth-ledger.exe')
$webviewLoader = Join-Path (Split-Path $Executable -Parent) 'WebView2Loader.dll'
if (Test-Path -LiteralPath $webviewLoader) {
    Copy-Item -LiteralPath $webviewLoader -Destination (Join-Path $stage 'WebView2Loader.dll')
}
Copy-Item -LiteralPath (Join-Path $root 'docs\portable-readme.txt') -Destination (Join-Path $stage 'README.txt')

Compress-Archive -LiteralPath $stage -DestinationPath $zipPath -CompressionLevel Optimal
$hash = (Get-FileHash -LiteralPath $zipPath -Algorithm SHA256).Hash.ToLowerInvariant()
Set-Content -LiteralPath $checksumPath -Value "$hash  $bundleName-portable.zip" -Encoding ASCII
Remove-Item -LiteralPath $stage -Recurse -Force

$zip = Get-Item -LiteralPath $zipPath
Write-Output ("portable zip: {0}" -f $zip.FullName)
Write-Output ("size: {0} bytes" -f $zip.Length)
Write-Output ("sha256: {0}" -f $hash)
