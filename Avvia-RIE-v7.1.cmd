@echo off
setlocal
set "RIE_V71_EXE=%~dp0.cache\rie-v7-1-20261210-ccbe16e6\target\release\f1-halo-telemetry.exe"
echo RIE v7.1 - Build ID: rie-00f6a6f8079e-0.2.0-9475d2f1fad6689d-release
powershell.exe -NoProfile -NonInteractive -Command "$ErrorActionPreference='Stop'; if (-not (Test-Path -LiteralPath $env:RIE_V71_EXE -PathType Leaf)) { Write-Host 'Release RIE v7.1 non trovata. Consultare docs/RIE_V7_1_HOTFIX_REPORT.md.'; exit 1 }; try { $rieMutex = [System.Threading.Mutex]::OpenExisting('Local\F1HaloTelemetry.SingleInstance'); $rieMutex.Dispose(); Write-Host 'Chiudi normalmente la precedente istanza di F1 Halo Telemetry, poi riavvia questo script.'; exit 2 } catch [System.Threading.WaitHandleCannotBeOpenedException] {}; if ((Get-FileHash -LiteralPath $env:RIE_V71_EXE -Algorithm SHA256).Hash -ne 'ddef83bbc7fadb79bdaf1197156ae6f9d9de391420f39332b7ffc032ba373e6e') { Write-Host 'Hash RIE v7.1 diverso dalla Release verificata. Avvio interrotto.'; exit 3 }; exit 0"
if errorlevel 1 (
  pause
  exit /b 1
)
pushd "%~dp0"
start "RIE v7.1" "%RIE_V71_EXE%"
popd
endlocal
