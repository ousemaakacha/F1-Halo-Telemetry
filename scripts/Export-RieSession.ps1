[CmdletBinding()]
param(
    [string]$Capture,
    [string]$OutputDirectory,
    [string]$Annotations,
    [string]$Executable
)
$ErrorActionPreference = 'Stop'
$workspace = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
if (-not $Executable) {
    $Executable = Join-Path $workspace 'target\release\race-intelligence.exe'
    $packaged = Join-Path $workspace 'race-intelligence.exe'
    if (Test-Path -LiteralPath $packaged) { $Executable = $packaged }
}
if (-not (Test-Path -LiteralPath $Executable -PathType Leaf)) { throw "Eseguibile mancante: $Executable" }
if (-not $Capture) {
    $latest = Get-ChildItem -LiteralPath (Join-Path $workspace 'exports') -File |
        Where-Object { ($_.Name.EndsWith('.f1rie') -and $_.Name -notmatch '\.part\d{6}\.f1rie$') -or $_.Name.EndsWith('.f1rie.manifest.json') } |
        Sort-Object LastWriteTimeUtc -Descending | Select-Object -First 1
    if (-not $latest) { throw 'Nessuna registrazione trovata in exports.' }
    $Capture = $latest.FullName
}
$Capture = (Resolve-Path -LiteralPath $Capture).Path
if (-not $OutputDirectory) { $OutputDirectory = Join-Path $workspace ('exports\bundle-' + (Get-Date -Format 'yyyyMMdd-HHmmss-fff')) }
$arguments = @('bundle', $Capture, $OutputDirectory)
if ($Annotations) { $arguments += (Resolve-Path -LiteralPath $Annotations).Path }
& $Executable @arguments
if ($LASTEXITCODE -ne 0) { throw "Esportazione fallita. Eventuali file parziali restano in $OutputDirectory" }
Write-Output "Bundle locale: $OutputDirectory"
Write-Output 'Controllare REPORT.md e bundle.json. Le annotazioni generate sono inizialmente non revisionate.'
