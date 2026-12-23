param(
    [switch]$NoBundle
)

$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'toolchain.ps1')
Initialize-MhxyToolchain
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    if ($NoBundle) {
        & npm run build
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        & cargo build --release --manifest-path src-tauri\Cargo.toml
    }
    else {
        & npm run tauri build
    }
    exit $LASTEXITCODE
}
finally {
    Pop-Location
}
