[CmdletBinding()]
param([switch]$CheckOnly)

$ErrorActionPreference = 'Stop'
function Get-Sha256([string]$Path) {
    $stream = [IO.File]::OpenRead($Path)
    $algorithm = [Security.Cryptography.SHA256]::Create()
    try { return ([BitConverter]::ToString($algorithm.ComputeHash($stream))).Replace('-', '').ToLowerInvariant() }
    finally { $stream.Dispose(); $algorithm.Dispose() }
}
try {
    $workspace = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
    $local = Join-Path $workspace 'builds\local'
    if (Test-Path -LiteralPath (Join-Path $local 'pending.json')) { throw 'Pubblicazione incompleta: risolverla prima di avviare la diagnostica.' }
    $registry = Get-Content -LiteralPath (Join-Path $local 'registry.json') -Raw | ConvertFrom-Json
    $selected = @($registry.publications | Where-Object publication_id -EQ $registry.current_publication_id)
    if ($selected.Count -ne 1) { throw 'Selezione Latest assente o ambigua.' }
    $candidate = $selected[0]
    foreach ($pair in @(@($candidate.executable, $candidate.sha256), @($candidate.cli, $candidate.cli_sha256))) {
        if (-not (Test-Path -LiteralPath $pair[0] -PathType Leaf) -or (Get-Sha256 $pair[0]) -cne $pair[1]) { throw 'Hash del binario Latest non corrispondente al registro.' }
    }
    $shell = New-Object -ComObject WScript.Shell
    $linkPath = Join-Path $workspace 'Avvia F1 ZEBBILEMETRY - Latest.lnk'
    if (-not (Test-Path -LiteralPath $linkPath -PathType Leaf)) { throw 'Collegamento Latest assente.' }
    $link = $shell.CreateShortcut($linkPath) # Read only: never call Save.
    if ($link.TargetPath -ine $candidate.executable -or $link.WorkingDirectory -ine $candidate.launch.working_directory -or $link.Arguments -cne $candidate.launch.arguments) { throw 'Collegamento e registro Latest non corrispondenti.' }
    if (-not (Test-Path -LiteralPath $link.WorkingDirectory -PathType Container)) { throw 'Working directory Latest assente.' }
    if ([string]::IsNullOrWhiteSpace($candidate.launch.config_path) -or -not (Test-Path -LiteralPath $candidate.launch.config_path -PathType Leaf)) { throw 'Serve il profilo esplicito Latest esistente; nessun profilo viene creato.' }
    $settings = Get-Content -LiteralPath $candidate.launch.config_path -Raw | ConvertFrom-Json
    $identity = (& $candidate.cli build-info | Out-String) | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0 -or $identity.build_id -cne $candidate.build_id -or $identity.test_sources -ne $false -or $identity.diagnostic_capabilities -notcontains 'v6c_foreground_auto_export_v1') { throw 'Latest non dichiara la diagnostica V6-C richiesta.' }
    $running = @(Get-Process -Name 'f1-halo-telemetry' -ErrorAction SilentlyContinue)
    $plan = [ordered]@{
        build_id = $candidate.build_id; sha256 = $candidate.sha256; executable = $link.TargetPath
        working_directory = $link.WorkingDirectory; config_path = $candidate.launch.config_path
        recorder_mode = $settings.recording_mode; recording_directory = $settings.recording_directory
        opt_in = '--v6c-auto-export'; existing_process_ids = @($running | Select-Object -ExpandProperty Id)
    }
    if ($CheckOnly) { $plan | ConvertTo-Json -Depth 4; exit 0 }
    if ($running.Count) { throw 'Halo e gia aperto. Chiuderlo normalmente prima di avviare la prova; nessun processo e stato interrotto.' }
    $logs = Join-Path $local 'v6c-diagnostics'
    [IO.Directory]::CreateDirectory($logs) | Out-Null
    $reasonLog = Join-Path $logs (([DateTime]::UtcNow.ToString('yyyyMMddTHHmmssfffZ')) + '-' + [guid]::NewGuid().ToString('N') + '.jsonl')
    $arguments = $link.Arguments + ' --recorder-panel --v6c-auto-export "' + $reasonLog + '"'
    Start-Process -FilePath $link.TargetPath -WorkingDirectory $link.WorkingDirectory -ArgumentList $arguments -WindowStyle Hidden
    Write-Output "V6-C opt-in: $($candidate.build_id)"
    Write-Output "Motivi diagnostici: $reasonLog"
    Write-Output 'Applicare Automatic nel pannello se necessario. Nessuna impostazione e stata modificata dallo script.'
} catch {
    Write-Error -ErrorRecord $_ -ErrorAction Continue
    exit 1
}
