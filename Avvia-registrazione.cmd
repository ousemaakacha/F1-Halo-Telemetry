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
tasklist /FI "IMAGENAME eq f1-halo-telemetry.exe" /NH 2>nul | find /I "f1-halo-telemetry.exe" >nul
if not errorlevel 1 (
    echo Chiudi prima F1 Halo Telemetry con Exit. Il gioco puo restare aperto.
    pause
    exit /b 1
)
if not exist "exports\" mkdir "exports"
for /f %%T in ('powershell -NoLogo -NoProfile -Command "Get-Date -Format yyyyMMdd-HHmmss-fff"') do set "RIE_SESSION=%%T"
if not defined RIE_SESSION (
    echo Impossibile creare il nome della registrazione.
    pause
    exit /b 1
)
start "" "%RIE_EXE%" --record-telemetry "exports\sessione-%RIE_SESSION%.f1rie" --intelligence-report "exports\sessione-%RIE_SESSION%.json"
