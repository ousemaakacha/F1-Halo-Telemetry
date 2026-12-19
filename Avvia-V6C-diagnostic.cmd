@echo off
powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "%~dp0scripts\Start-V6cDiagnostic.ps1" %*
exit /b %errorlevel%
