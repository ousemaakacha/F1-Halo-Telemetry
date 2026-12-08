@echo off
setlocal
cd /d "%~dp0"
set "RIE_EXE=target\release\f1-halo-telemetry.exe"
if exist "f1-halo-telemetry.exe" set "RIE_EXE=f1-halo-telemetry.exe"
if not exist "%RIE_EXE%" (
    echo Eseguibile mancante: %RIE_EXE%
    pause
    exit /b 1
)
start "" "%RIE_EXE%" --recorder-panel
