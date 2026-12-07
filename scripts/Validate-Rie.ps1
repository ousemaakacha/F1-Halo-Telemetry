[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Manifest,
    [Parameter(Mandatory)][string]$OutputDirectory,
    [string]$Calibration,
    [string]$PreviousDirectory,
    [string]$Executable
)

$ErrorActionPreference = 'Stop'
$workspace = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
if (-not $Executable) { $Executable = Join-Path $workspace 'target/release/race-intelligence.exe' }
$executablePath = (Resolve-Path -LiteralPath $Executable).Path
$manifestPath = (Resolve-Path -LiteralPath $Manifest).Path
$manifestDirectory = Split-Path -LiteralPath $manifestPath
$dataset = Get-Content -Raw -LiteralPath $manifestPath | ConvertFrom-Json
if ($dataset.schema_version -ne 1 -or @($dataset.captures).Count -eq 0) {
    throw 'Manifest v1 requires at least one real or explicitly synthetic capture.'
}
if (Test-Path -LiteralPath $OutputDirectory) { throw 'OutputDirectory must be new; results are never overwritten.' }
$ids = @{}
$groups = @{}
$fingerprints = @{}
$prepared = foreach ($capture in $dataset.captures) {
    if ($capture.id -notmatch '^[A-Za-z0-9][A-Za-z0-9_-]{0,79}$' -or $ids.ContainsKey($capture.id)) {
        throw 'Capture IDs must be unique, portable filenames.'
    }
    $ids[$capture.id] = $true
    $annotationPath = (Resolve-Path -LiteralPath (Join-Path $manifestDirectory $capture.annotations)).Path
    $labels = Get-Content -Raw -LiteralPath $annotationPath | ConvertFrom-Json
    foreach ($pair in @(@{ Map = $groups; Key = $labels.session_group }, @{ Map = $fingerprints; Key = $labels.capture.fnv1a64 })) {
        if ($pair.Key -and $labels.split -ne 'Unassigned') {
            if ($pair.Map.ContainsKey($pair.Key) -and $pair.Map[$pair.Key] -ne $labels.split) {
                throw 'Calibration and evaluation must use separate complete sessions and captures.'
            }
            $pair.Map[$pair.Key] = $labels.split
        }
    }
    [pscustomobject]@{
        Id = $capture.id
        Capture = (Resolve-Path -LiteralPath (Join-Path $manifestDirectory $capture.capture)).Path
        Annotations = $annotationPath
    }
}
if ($Calibration) { $Calibration = (Resolve-Path -LiteralPath $Calibration).Path }
if ($PreviousDirectory) { $PreviousDirectory = (Resolve-Path -LiteralPath $PreviousDirectory).Path }
New-Item -ItemType Directory -Path $OutputDirectory | Out-Null
$outputPath = (Resolve-Path -LiteralPath $OutputDirectory).Path
$sessionSplits = @{}
$runs = foreach ($capture in $prepared) {
    $result = Join-Path $outputPath ($capture.Id + '.json')
    $arguments = @('evaluate', $capture.Capture, $capture.Annotations, $result)
    if ($Calibration) { $arguments += $Calibration }
    & $executablePath @arguments | Out-Host
    if ($LASTEXITCODE -ne 0) { throw "Evaluation failed: $($capture.Id)" }
    if ($PreviousDirectory) {
        & $executablePath compare (Join-Path $PreviousDirectory ($capture.Id + '.json')) $result (Join-Path $outputPath ($capture.Id + '-comparison.json')) | Out-Host
        if ($LASTEXITCODE -ne 0) { throw "Comparison failed: $($capture.Id)" }
    }
    $report = Get-Content -Raw -LiteralPath $result | ConvertFrom-Json
    foreach ($uid in $report.session_uids) {
        $key = [string]$uid
        if ($report.split -ne 'Unassigned') {
            if ($sessionSplits.ContainsKey($key) -and $sessionSplits[$key] -ne $report.split) {
                throw "Session UID $key occurs in both calibration and evaluation."
            }
            $sessionSplits[$key] = $report.split
        }
    }
    [pscustomobject]@{
        Id = $capture.Id; Algorithm = $report.algorithm_version; Profile = $report.calibration.id
        Revision = $report.calibration.revision; Split = $report.split; ReviewedLaps = $report.reviewed_laps
        Synthetic = $report.contains_synthetic; Complete = $report.capture_complete
        Precision = $report.lap_rejection.precision; Recall = $report.lap_rejection.recall
        F1 = $report.lap_rejection.f1; LapTimeMAEms = $report.lap_time_error.mean_absolute_ms
    }
}
$runs | Export-Csv -LiteralPath (Join-Path $outputPath 'summary.csv') -NoTypeInformation -Encoding utf8NoBOM
Write-Output "Saved evaluations and summary.csv in $outputPath. Empty metrics mean unavailable evidence."
