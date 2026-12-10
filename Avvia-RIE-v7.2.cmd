@echo off
setlocal
set "RIE_V72_EXE=%~dp0.cache\rie-v7-2-sdk10-20261210\target\release\f1-halo-telemetry.exe"
echo RIE v7.2 - Build ID: rie-00f6a6f8079e-0.2.0-6fde12e158bcf2d1-release
powershell.exe -NoProfile -NonInteractive -Command "$ErrorActionPreference='Stop'; if (-not (Test-Path -LiteralPath $env:RIE_V72_EXE -PathType Leaf)) { Write-Host 'Release RIE v7.2 non trovata. Consultare docs/RIE_V7_2_SDK_COMPATIBILITY_REPORT.md.'; exit 1 }; try { $rieMutex = [System.Threading.Mutex]::OpenExisting('Local\F1HaloTelemetry.SingleInstance'); $rieMutex.Dispose(); Write-Host 'Chiudi normalmente la precedente istanza di F1 Halo Telemetry, poi riavvia questo script.'; exit 2 } catch [System.Threading.WaitHandleCannotBeOpenedException] {}; if ((Get-FileHash -LiteralPath $env:RIE_V72_EXE -Algorithm SHA256).Hash -ne '4c2a08206029a53a59441577291b2ad6251b8d887e59d7ed48023b590fbfc3a4') { Write-Host 'Hash RIE v7.2 diverso dalla Release verificata. Avvio interrotto.'; exit 3 }; exit 0"
if errorlevel 1 (
  pause
  exit /b 1
)
pushd "%~dp0"
start "RIE v7.2" "%RIE_V72_EXE%"
popd
endlocal
