# Dot-source this helper from the other PowerShell scripts.
# It only adjusts the current process environment; it does not install anything.

function Initialize-MhxyToolchain {
    param([switch]$RequireGnuTools)

    $cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
    if ((Test-Path (Join-Path $cargoBin 'cargo.exe')) -and ($env:Path -notlike "*$cargoBin*")) {
        $env:Path = "$cargoBin;$env:Path"
    }
    if (-not (Get-Command cargo.exe -ErrorAction SilentlyContinue)) {
        throw '未找到 cargo。请先安装 Rust stable，并把 %USERPROFILE%\.cargo\bin 加入 PATH。'
    }

    $hostLine = (& rustc.exe -vV | Select-String '^host:').Line
    $isGnu = $hostLine -match 'windows-gnu'
    $hasGcc = [bool](Get-Command gcc.exe -ErrorAction SilentlyContinue)
    if ($isGnu -and -not $hasGcc) {
        $candidates = @(
            $env:MHXY_MINGW_BIN,
            (Join-Path $env:USERPROFILE '.workbuddy\toolchain\mingw\mingw64\bin'),
            'C:\msys64\ucrt64\bin',
            'C:\msys64\mingw64\bin'
        )
        foreach ($candidate in $candidates) {
            if ($candidate -and (Test-Path (Join-Path $candidate 'gcc.exe'))) {
                $mingw = (Resolve-Path $candidate).Path
                $env:Path = "$mingw;$env:Path"
                $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = Join-Path $mingw 'gcc.exe'
                $env:CC = Join-Path $mingw 'gcc.exe'
                $env:AR = Join-Path $mingw 'ar.exe'
                $env:WINDRES = Join-Path $mingw 'windres.exe'
                $hasGcc = $true
                break
            }
        }
    }
    if ($isGnu -and -not $hasGcc) {
        throw 'Rust 当前使用 windows-gnu 工具链，但没有找到 gcc/dlltool/windres。请安装 MinGW-w64，并设置 MHXY_MINGW_BIN 为它的 bin 目录；或改用 Rust MSVC 工具链。'
    }

    if (-not (Get-Command npm -ErrorAction SilentlyContinue)) {
        throw '未找到 npm。请先安装 Node.js 20.19+。'
    }
}
