[CmdletBinding()]
param([Parameter(Mandatory)][string]$Executable)

$ErrorActionPreference = 'Stop'
$workspace = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$rie = (Resolve-Path -LiteralPath $Executable).Path
$directory = Join-Path $workspace ('.cache/rie-validation-test-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $directory | Out-Null
function Invoke-Rie {
    param([string[]]$Arguments)
    & $rie @Arguments | Out-Host
    if ($LASTEXITCODE -ne 0) { throw 'Synthetic validation CLI self-check failed.' }
}
function Assert-Rejected {
    param([scriptblock]$Action, [string]$Message)
    $rejected = $false
    try { & $Action | Out-Host } catch {
        if ($_.Exception.Message -notlike "*$Message*") { throw }
        $rejected = $true
    }
    if (-not $rejected) { throw "Expected rejection: $Message" }
}

$capture = Join-Path $directory 'synthetic.f1rie'
$labelsPath = Join-Path $directory 'annotations.json'
$timeline = Join-Path $directory 'timeline.csv'
Invoke-Rie -Arguments @('demo', $capture, (Join-Path $directory 'demo.json'))
Invoke-Rie -Arguments @('prepare', $capture, $labelsPath)
Invoke-Rie -Arguments @('timeline', $capture, $timeline)
if (@(Import-Csv -LiteralPath $timeline).Count -ne 801) { throw 'Timeline must contain 801 synthetic observations.' }
$emptyPath = Join-Path $directory 'empty-evaluation.json'
Invoke-Rie -Arguments @('evaluate', $capture, $labelsPath, $emptyPath)
$empty = Get-Content -Raw -LiteralPath $emptyPath | ConvertFrom-Json
if ($empty.reviewed_laps -ne 0 -or $null -ne $empty.lap_rejection.precision -or -not $empty.contains_synthetic) {
    throw 'Empty synthetic labels must never become real-session accuracy.'
}

$labels = Get-Content -Raw -LiteralPath $labelsPath | ConvertFrom-Json
$labels.session_group = 'synthetic-self-check'; $labels.split = 'Evaluation'
$labels.reviewer = 'Synthetic fixture'; $labels.evidence = 'Known synthetic construction; not real-session validation'
$times = @(20000, 21000, 19500, 20500)
for ($index = 0; $index -lt 4; $index++) {
    $labels.laps[$index].reviewed = $true
    $labels.laps[$index].expected_eligible = $true
    $labels.laps[$index].expected_total_ms = $times[$index]
}
$labels | ConvertTo-Json -Depth 20 | Set-Content -LiteralPath $labelsPath -Encoding utf8NoBOM
$manifest = Join-Path $directory 'dataset.json'
@{ schema_version = 1; captures = @(@{ id = 'synthetic'; capture = 'synthetic.f1rie'; annotations = 'annotations.json' }) } |
    ConvertTo-Json -Depth 8 | Set-Content -LiteralPath $manifest -Encoding utf8NoBOM
$baseline = Join-Path $directory 'baseline'
$repeat = Join-Path $directory 'repeat'
& (Join-Path $PSScriptRoot 'Validate-Rie.ps1') -Manifest $manifest -OutputDirectory $baseline -Executable $rie
& (Join-Path $PSScriptRoot 'Validate-Rie.ps1') -Manifest $manifest -OutputDirectory $repeat -PreviousDirectory $baseline -Executable $rie
$result = Get-Content -Raw -LiteralPath (Join-Path $repeat 'synthetic.json') | ConvertFrom-Json
$comparison = Get-Content -Raw -LiteralPath (Join-Path $repeat 'synthetic-comparison.json') | ConvertFrom-Json
if ($result.reviewed_laps -ne 4 -or $result.lap_time_error.mean_absolute_ms -ne 0 -or $result.lap_rejection.counts.true_negative -ne 4 -or
    @($comparison.changed_laps).Count -ne 0 -or @(Import-Csv -LiteralPath (Join-Path $repeat 'summary.csv')).Count -ne 1) {
    throw 'Synthetic known-answer or repeatability check failed.'
}
Assert-Rejected -Action {
    & (Join-Path $PSScriptRoot 'Validate-Rie.ps1') -Manifest $manifest -OutputDirectory $baseline -Executable $rie
} -Message 'must be new'

$labels.split = 'Calibration'
$labels | ConvertTo-Json -Depth 20 | Set-Content -LiteralPath (Join-Path $directory 'calibration-annotations.json') -Encoding utf8NoBOM
@{ schema_version = 1; captures = @(
    @{ id = 'calibration'; capture = 'synthetic.f1rie'; annotations = 'calibration-annotations.json' },
    @{ id = 'evaluation'; capture = 'synthetic.f1rie'; annotations = 'annotations.json' }
) } | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath (Join-Path $directory 'leakage.json') -Encoding utf8NoBOM
Assert-Rejected -Action {
    & (Join-Path $PSScriptRoot 'Validate-Rie.ps1') -Manifest (Join-Path $directory 'leakage.json') -OutputDirectory (Join-Path $directory 'leakage-result') -Executable $rie
} -Message 'separate complete sessions'

# Different file fingerprints and group names must still be rejected when the session UID is shared.
$secondCapture = Join-Path $directory 'second-synthetic.f1rie'
$secondLabelsPath = Join-Path $directory 'second-annotations.json'
Invoke-Rie -Arguments @('demo', $secondCapture, (Join-Path $directory 'second-demo.json'))
Invoke-Rie -Arguments @('prepare', $secondCapture, $secondLabelsPath)
$secondLabels = Get-Content -Raw -LiteralPath $secondLabelsPath | ConvertFrom-Json
if ($secondLabels.capture.fnv1a64 -eq $labels.capture.fnv1a64) { throw 'UID leakage fixture needs different capture fingerprints.' }
$secondLabels.session_group = 'different-group-same-uid'; $secondLabels.split = 'Evaluation'
$secondLabels.reviewer = 'Synthetic fixture'; $secondLabels.evidence = 'Known synthetic construction'
for ($index = 0; $index -lt 4; $index++) {
    $secondLabels.laps[$index].reviewed = $true
    $secondLabels.laps[$index].expected_eligible = $true
    $secondLabels.laps[$index].expected_total_ms = $times[$index]
}
$secondLabels | ConvertTo-Json -Depth 20 | Set-Content -LiteralPath $secondLabelsPath -Encoding utf8NoBOM
@{ schema_version = 1; captures = @(
    @{ id = 'calibration'; capture = 'synthetic.f1rie'; annotations = 'calibration-annotations.json' },
    @{ id = 'evaluation'; capture = 'second-synthetic.f1rie'; annotations = 'second-annotations.json' }
) } | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath (Join-Path $directory 'uid-leakage.json') -Encoding utf8NoBOM
Assert-Rejected -Action {
    & (Join-Path $PSScriptRoot 'Validate-Rie.ps1') -Manifest (Join-Path $directory 'uid-leakage.json') -OutputDirectory (Join-Path $directory 'uid-leakage-result') -Executable $rie
} -Message 'occurs in both calibration and evaluation'
Write-Output "Synthetic CLI/batch self-check passed. Artifacts retained in $directory. No real-session accuracy measured."
