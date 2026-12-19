[CmdletBinding()]
param(
    [ValidateRange(5, 120)][int]$Seconds = 10,
    [switch]$SkipBuild,
    [string]$Executable
)
$ErrorActionPreference = 'Stop'
$workspace = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
if (-not $SkipBuild) {
    $buildResult = Join-Path $workspace ('.cache\measure-sources-build-' + [guid]::NewGuid().ToString('N') + '.json')
    & (Join-Path $PSScriptRoot 'Build.ps1') -Examples -Purpose 'synthetic source measurement' -ResultPath $buildResult
    $Executable = (Get-Content -LiteralPath $buildResult -Raw | ConvertFrom-Json).executable
} elseif ([string]::IsNullOrWhiteSpace($Executable)) { throw '-SkipBuild richiede -Executable: specificare la build da misurare.' }
$executable = (Resolve-Path -LiteralPath $Executable).Path
$releaseDirectory = Split-Path -Path $executable -Parent
$directory = Join-Path $workspace '.cache\swofty-engine-measure'
New-Item -ItemType Directory -Force -Path $directory | Out-Null
# The application has a single-instance mutex. Do not disturb a user's running HUD.
try {
    $existing = [System.Threading.Mutex]::OpenExisting('Local\F1HaloTelemetry.SingleInstance')
    $existing.Dispose()
    throw 'Chiudere F1 Halo Telemetry prima della misura sintetica.'
} catch [System.Threading.WaitHandleCannotBeOpenedException] { }
$results = foreach ($case in @('Waiting', 'Udp', 'Swofty', 'Mixed')) {
    $probe = [System.Net.Sockets.UdpClient]::new(0)
    $port = $probe.Client.LocalEndPoint.Port
    $probe.Dispose()
    $config = Join-Path $directory "$case-settings.json"
    $reportPath = Join-Path $directory "$case.json"
    @{ bind_ip = '127.0.0.1'; port = $port; hotkey = 'Ctrl+Shift+F24' } | ConvertTo-Json | Set-Content -LiteralPath $config -Encoding utf8NoBOM
    $sender = $null
    $app = $null
    try {
        if ($case -ne 'Waiting') {
            if ($case -eq 'Udp') {
                $senderPath = Join-Path $releaseDirectory 'examples\udp_demo.exe'
                $senderArguments = @("127.0.0.1:$port", '60', ($Seconds + 3).ToString())
            } else {
                $senderPath = Join-Path $releaseDirectory 'examples\swofty_demo.exe'
                $senderArguments = @(($Seconds + 3).ToString())
                if ($case -eq 'Mixed') { $senderArguments += "127.0.0.1:$port" }
            }
            $sender = Start-Process -FilePath $senderPath -WorkingDirectory $workspace -ArgumentList $senderArguments -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $directory "$case-sender.log") -RedirectStandardError (Join-Path $directory "$case-sender-error.log")
            Start-Sleep -Milliseconds 150
            if ($sender.HasExited) { throw "Simulatore non disponibile: $case. Vedere il log; non sovrascrive un feed Swofty esistente." }
        }
        $arguments = @('--no-settings', '--config', "`"$config`"", '--quit-after', $Seconds.ToString(), '--fps', '60', '--diagnostics', "`"$reportPath`"")
        $app = Start-Process -FilePath $executable -WorkingDirectory $workspace -ArgumentList $arguments -WindowStyle Hidden -PassThru
        $clock = [System.Diagnostics.Stopwatch]::StartNew()
        $deadline = [DateTime]::UtcNow.AddSeconds($Seconds + 20)
        $peakMemory = 0L
        $peakCpu = 0.0
        $lastTime = 0.0
        $lastCpu = 0.0
        while (-not $app.WaitForExit(250)) {
            if ([DateTime]::UtcNow -gt $deadline) { throw "Timeout: $case" }
            $app.Refresh()
            if ($app.HasExited) { break }
            $peakMemory = [Math]::Max($peakMemory, $app.WorkingSet64)
            $currentCpu = $app.TotalProcessorTime.TotalSeconds
            $currentTime = $clock.Elapsed.TotalSeconds
            $peakCpu = [Math]::Max($peakCpu, 100 * ($currentCpu - $lastCpu) / ($currentTime - $lastTime) / [Environment]::ProcessorCount)
            $lastCpu = $currentCpu
            $lastTime = $currentTime
        }
        if ($app.ExitCode -ne 0) { throw "Errore applicazione: $case, $($app.ExitCode)" }
        $report = Get-Content -LiteralPath $reportPath -Raw | ConvertFrom-Json
        if ($report.telemetry_sources.active -ne $case) { throw "Sorgente attesa $case; rilevata $($report.telemetry_sources.active)" }
        if ($report.metrics.presentation_failures -ne 0) { throw "Presentazioni fallite: $case" }
        if ($case -ne 'Waiting' -and $report.metrics.unique_telemetry_frames -eq 0) { throw "Nessun frame presentato: $case" }
        [pscustomobject]@{
            Case = $case; Seconds = $Seconds
            AverageCpuPercent = $report.metrics.process_cpu_percent; PeakCpuPercent = $peakCpu
            PeakWorkingSetMB = $peakMemory / 1MB
            RenderHz = $report.metrics.effective_render_hz
            ReceiveToSubmitP95ms = $report.metrics.receive_to_present_submit_ms_p95
            ReceiveToSubmitMeanMs = $report.metrics.receive_to_present_submit_ms_mean
            ReceiveToSubmitP99ms = $report.metrics.receive_to_present_submit_ms_p99
            FrameIntervalP95ms = $report.metrics.frame_interval_ms_p95
            FrameIntervalP99ms = $report.metrics.frame_interval_ms_p99
            LiveHz = $report.telemetry_sources.live_hz
            Frames = $report.metrics.total_rendered_frames
            Rejected = $report.telemetry_sources.rejected
        }
    } finally {
        if ($app -and -not $app.HasExited) { Stop-Process -Id $app.Id }
        if ($sender -and -not $sender.HasExited) { Stop-Process -Id $sender.Id }
    }
}
$results | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $directory 'summary.json') -Encoding utf8NoBOM
$results | Format-Table -AutoSize
Write-Output 'Misure sintetiche Windows con simulatori a 60 Hz. Nessuna sessione F1 25, latenza ottica o impatto sugli FPS del gioco misurato.'
