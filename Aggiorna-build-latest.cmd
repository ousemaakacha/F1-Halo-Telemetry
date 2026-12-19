@echo off
setlocal
if "%~1"=="" (
  echo Uso: Aggiorna-build-latest.cmd "C:\percorso\f1-halo-telemetry.exe" [opzioni]
  echo Oppure: -Status, -List, -Rollback, -RestorePublicationId ID
  exit /b 2
)
powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "%~dp0scripts\Publish-Build.ps1" %*
exit /b %errorlevel%
