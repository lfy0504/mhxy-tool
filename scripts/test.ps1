$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'toolchain.ps1')
Initialize-MhxyToolchain
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    & npm run build
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    & cargo test --manifest-path src-tauri\Cargo.toml
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    & cargo clippy --manifest-path src-tauri\Cargo.toml --all-targets -- -D warnings
    exit $LASTEXITCODE
}
finally {
    Pop-Location
}
