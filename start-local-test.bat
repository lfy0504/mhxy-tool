@echo off
chcp 65001 >nul
setlocal EnableExtensions
title 梦幻成长账本 - 本地测试

rem Double-click this file in the project root to start the local Tauri dev app.
cd /d "%~dp0"

echo.
echo ============================================================
echo   梦幻成长账本 - 本地测试启动器
echo ============================================================
echo.

if not exist "package.json" (
    echo [错误] 没有找到 package.json。
    echo        请把本脚本放在项目根目录后再双击运行。
    echo.
    pause
    exit /b 1
)

where npm >nul 2>nul
if errorlevel 1 (
    echo [错误] 未找到 npm。请先安装 Node.js 20.19 或更高版本，并重新打开终端。
    echo.
    pause
    exit /b 1
)

where powershell.exe >nul 2>nul
if errorlevel 1 (
    echo [错误] 未找到 Windows PowerShell。
    echo.
    pause
    exit /b 1
)

rem Vite runs with strictPort, so an occupied 1420 port would make tauri dev exit.
powershell.exe -NoProfile -Command "$c = Get-NetTCPConnection -LocalPort 1420 -State Listen -ErrorAction SilentlyContinue | Select-Object -First 1; if ($c) { exit 0 } else { exit 1 }" >nul 2>nul
if not errorlevel 1 (
    echo [提示] 1420 端口已被占用，本地开发实例可能已经启动。
    tasklist /FI "IMAGENAME eq mhxy-growth-ledger.exe" 2>nul | find /I "mhxy-growth-ledger.exe" >nul
    if not errorlevel 1 (
        echo        应用窗口已在运行，请直接使用；不要重复启动。
        echo.
        pause
        exit /b 0
    )
    echo        请先关闭占用 1420 端口的程序，再重新运行本脚本。
    echo.
    pause
    exit /b 1
)

if not exist "node_modules\" (
    echo [提示] 未找到 node_modules，正在执行 npm install ...
    call npm install
    if errorlevel 1 (
        echo.
        echo [错误] npm install 失败，请检查网络或 Node.js 环境。
        echo.
        pause
        exit /b 1
    )
    echo.
)

echo [信息] 正在启动 Vite 与 Tauri 开发窗口...
echo        窗口打开后请保持本终端运行；按 Ctrl+C 或关闭本窗口可停止。
echo.

powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\dev.ps1"
set "DEV_EXIT=%ERRORLEVEL%"
if not "%DEV_EXIT%"=="0" (
    echo.
    echo [错误] 本地测试启动失败，退出码 %DEV_EXIT%。
    echo        请查看上方日志；如果缺少 Rust / MinGW，请参考 README 的“快速开始”。
    echo.
    pause
    exit /b %DEV_EXIT%
)

echo.
echo [信息] 本地开发实例已退出。
endlocal
exit /b 0
