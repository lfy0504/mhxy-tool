$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'toolchain.ps1')
Initialize-MhxyToolchain
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    & npm run tauri dev @args
    exit $LASTEXITCODE
}
finally {
    Pop-Location
}
