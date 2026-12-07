@echo off
setlocal
cd /d "%~dp0"
set "GATEWAY_EXE=target\release\f1-telemetry-gateway.exe"
if exist "f1-telemetry-gateway.exe" set "GATEWAY_EXE=f1-telemetry-gateway.exe"
if not exist "%GATEWAY_EXE%" (
    echo Eseguibile mancante: %GATEWAY_EXE%
    echo Compilare con scripts\Build.ps1 oppure usare il pacchetto aggiornato.
    pause
    exit /b 1
)
"%GATEWAY_EXE%" --config "%~dp0gateway.json"
if errorlevel 1 (
    echo Controllare gateway.json e che la porta di ingresso sia libera.
    pause
    exit /b 1
)
