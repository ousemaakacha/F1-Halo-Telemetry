@echo off
setlocal
set "RIE_V73_EXE=%~dp0.cache\rie-v7-3-20261210-6a1e\target\release\f1-halo-telemetry.exe"
set "RIE_V73_CLI=%~dp0.cache\rie-v7-3-20261210-6a1e\target\release\race-intelligence.exe"
echo RIE v7.3 - Build ID: rie-07bcea3df586-0.2.0-a50540438087317f-release
powershell.exe -NoProfile -NonInteractive -Command "$ErrorActionPreference='Stop'; if (-not (Test-Path -LiteralPath $env:RIE_V73_EXE -PathType Leaf) -or -not (Test-Path -LiteralPath $env:RIE_V73_CLI -PathType Leaf)) { Write-Host 'Release RIE v7.3 incompleta. Consultare docs/RIE_V7_3_RECORDER_STORAGE_REPORT.md.'; exit 1 }; try { $rieMutex = [System.Threading.Mutex]::OpenExisting('Local\F1HaloTelemetry.SingleInstance'); $rieMutex.Dispose(); Write-Host 'Chiudi normalmente la precedente istanza di F1 Halo Telemetry, poi riavvia questo script.'; exit 2 } catch [System.Threading.WaitHandleCannotBeOpenedException] {}; if ((Get-FileHash -LiteralPath $env:RIE_V73_EXE -Algorithm SHA256).Hash -ne '690568e9fc7d0421db30f32241fb099d83ec18e8f2ec6f0ab3fd5fbcccf2f22c' -or (Get-FileHash -LiteralPath $env:RIE_V73_CLI -Algorithm SHA256).Hash -ne '153ca90478435f9b85a669bc0d107641c7cd673a11639653ca275aa15a5c5a10') { Write-Host 'Hash RIE v7.3 diverso dalla Release verificata. Avvio interrotto.'; exit 3 }; $rieBuild = & $env:RIE_V73_CLI build-info | ConvertFrom-Json; if ($LASTEXITCODE -ne 0 -or $rieBuild.build_id -ne 'rie-07bcea3df586-0.2.0-a50540438087317f-release' -or $rieBuild.application_version -ne '0.2.0' -or $rieBuild.algorithm_version -ne 'rie-deterministic-7.3' -or $rieBuild.schema_version -ne 2 -or $rieBuild.configuration -ne 'release' -or $rieBuild.target -ne 'x86_64-pc-windows-gnu' -or $rieBuild.test_sources -ne $false -or $null -ne $rieBuild.fingerprint_error) { Write-Host 'Identita Release RIE v7.3 non valida. Avvio interrotto.'; exit 4 }; exit 0"
if errorlevel 1 (
  pause
  exit /b 1
)
pushd "%~dp0"
start "RIE v7.3" "%RIE_V73_EXE%"
popd
endlocal
