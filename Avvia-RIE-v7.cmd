@echo off
setlocal
set "RIE_V7_EXE=%~dp0.cache\rie-v7-20261210-1004dc83\target\release\f1-halo-telemetry.exe"
if not exist "%RIE_V7_EXE%" (
  echo Release RIE v7 assente: "%RIE_V7_EXE%"
  pause
  exit /b 1
)
powershell.exe -NoProfile -Command "try { $taskMutex = [System.Threading.Mutex]::OpenExisting('Local\F1HaloTelemetry.SingleInstance'); $taskMutex.Dispose(); Write-Host 'Chiudi normalmente la precedente istanza di F1 Halo Telemetry, poi riavvia questo script.'; exit 2 } catch [System.Threading.WaitHandleCannotBeOpenedException] {} ; if ((Get-FileHash -LiteralPath $env:RIE_V7_EXE -Algorithm SHA256).Hash -ne '787845FC78B44BD56BB4C18B0D3F16DEB41284BFA9129541739F223D7AA6FF20') { Write-Error 'Hash RIE v7 diverso dalla Release verificata'; exit 1 }"
if errorlevel 1 (
  pause
  exit /b 1
)
pushd "%~dp0"
start "RIE v7" "%RIE_V7_EXE%"
popd
endlocal

