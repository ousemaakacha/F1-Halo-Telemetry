@echo off
setlocal
cd /d "%~dp0"
if "%~1"=="" (
    powershell -NoLogo -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\Export-RieSession.ps1"
) else (
    powershell -NoLogo -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\Export-RieSession.ps1" -Capture "%~1"
)
if errorlevel 1 (
    echo Esportazione non completata. Leggere il messaggio precedente.
    pause
    exit /b 1
)
pause
