[CmdletBinding()]
param([Parameter(Mandatory)][string]$CandidateReceipt, [string]$ResultPath)

$ErrorActionPreference = 'Stop'
if ($PSVersionTable.PSEdition -eq 'Core') {
    # The disposable native compiler shim uses .NET Framework's console compiler.
    $parameters = @('-NoProfile','-NonInteractive','-ExecutionPolicy','Bypass','-File',$PSCommandPath,'-CandidateReceipt',$CandidateReceipt)
    if ($ResultPath) { $parameters += @('-ResultPath',$ResultPath) }
    & (Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe') @parameters
    if ($LASTEXITCODE -ne 0) { throw 'Build workflow tests failed in Windows PowerShell.' }
    return
}
Set-StrictMode -Version Latest
$workspace = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
Import-Module (Join-Path $PSScriptRoot 'BuildPublication.psm1') -Force
$receipt = Get-Content -LiteralPath $CandidateReceipt -Raw | ConvertFrom-Json
$directory = Join-Path $workspace ('.cache\build-workflow-tests\' + [guid]::NewGuid().ToString('N'))
$root = Join-Path $directory 'workflow root con spazi'
[IO.Directory]::CreateDirectory((Join-Path $root 'scripts')) | Out-Null
$tools = Join-Path $root '.cache\build-tools'; [IO.Directory]::CreateDirectory($tools) | Out-Null
foreach ($name in @('dlltool.exe','llvm-rc.exe','llvm-cvtres.exe')) { [IO.File]::WriteAllText((Join-Path $tools $name), 'not executed: workflow fixture') }
foreach ($name in @('Build.ps1','BuildPublication.psm1','Publish-Build.ps1')) { Copy-Item -LiteralPath (Join-Path $PSScriptRoot $name) -Destination (Join-Path $root "scripts\$name") }
Copy-Item -LiteralPath (Join-Path $workspace 'Aggiorna-build-latest.cmd') -Destination $root
$results = [Collections.Generic.List[object]]::new()
function Assert([bool]$Condition, [string]$Name) {
    if (-not $Condition) { throw "FAIL: $Name" }
    $results.Add([pscustomobject]@{ test = $Name; pass = $true }); Write-Output "PASS: $Name"
}
function Sha([string]$Path) { if (Test-Path -LiteralPath $Path -PathType Leaf) { return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash }; return $null }
$officialLink = Join-Path $workspace 'Avvia F1 ZEBBILEMETRY - Latest.lnk'
$officialRegistry = Join-Path $workspace 'builds\local\registry.json'
$officialBefore = @(Sha $officialLink; Sha $officialRegistry)

# Native helper exercises real exit codes; it does not compile or test Rust.
$stubPath = Join-Path $directory 'WorkflowCargoStub.exe'
$stub = @'
using System;
using System.IO;
public static class WorkflowCargoStub {
    public static int Main(string[] args) {
        string trace = Environment.GetEnvironmentVariable("F1_WORKFLOW_TRACE");
        File.AppendAllText(trace, String.Join(" ", args) + Environment.NewLine);
        Console.WriteLine("WORKFLOW TEST COMPILER STUB: no Rust compilation or game validation");
        string phase = Array.IndexOf(args, "fmt") >= 0 ? "format" :
            Array.IndexOf(args, "check") >= 0 ? "check" :
            Array.IndexOf(args, "test") >= 0 ? "tests" :
            Array.IndexOf(args, "clippy") >= 0 ? "clippy" :
            Array.IndexOf(args, "build") >= 0 ? "release" : "benchmark";
        string failure = Environment.GetEnvironmentVariable("F1_WORKFLOW_FAILURE");
        int bench = Array.IndexOf(args, "--bench");
        if (phase == failure || (bench >= 0 && args[bench + 1] == failure)) return 23;
        if (phase == "release") {
            string release = Path.Combine(Environment.GetEnvironmentVariable("CARGO_TARGET_DIR"), "release");
            Directory.CreateDirectory(release);
            foreach (string name in new string[] {"f1-halo-telemetry.exe", "race-intelligence.exe", "f1-telemetry-gateway.exe"})
                File.Copy(Path.Combine(Environment.GetEnvironmentVariable("F1_WORKFLOW_SOURCE_BINARIES"), name), Path.Combine(release, name), false);
            if (failure == "input_changed") {
                string path = Path.Combine(Environment.CurrentDirectory, "src"); Directory.CreateDirectory(path);
                File.WriteAllText(Path.Combine(path, "changed_only_in_test.rs"), "// workflow fixture source change");
            }
        }
        return 0;
    }
}
'@
Add-Type -TypeDefinition $stub -Language CSharp -OutputAssembly $stubPath -OutputType ConsoleApplication
$harness = Join-Path $root 'workflow-harness.ps1'
@'
param([string]$Target, [string]$Failure, [string]$Mode, [string]$Stub, [string]$SourceBinaries, [string]$Result)
$ErrorActionPreference = 'Stop'
$env:F1_WORKFLOW_FAILURE = $Failure; $env:F1_WORKFLOW_SOURCE_BINARIES = $SourceBinaries
$env:F1_WORKFLOW_TRACE = $Target + '.commands.log'; $env:F1_WORKFLOW_CARGO = $Stub
function rustup { $global:LASTEXITCODE = 0; Write-Host 'WORKFLOW TEST rustup stub; no tools installed' }
function Get-Command {
    [CmdletBinding()]param([string]$Name)
    if ($Name -eq 'cargo') { return [pscustomobject]@{ Source = $env:F1_WORKFLOW_CARGO } }
    return Microsoft.PowerShell.Core\Get-Command @PSBoundParameters
}
$before = @($env:Path, $env:RUSTFLAGS, $env:CARGO_TARGET_DIR)
$exitCode = 0
try {
    $parameters = @{ TargetDirectory = $Target; Purpose = 'workflow test fixture'; WorkingDirectory = $PSScriptRoot; ResultPath = $Result }
    if ($Mode -eq 'publish') { $parameters.PublishLatest = $true }
    elseif ($Mode -eq 'register') { $parameters.Test = $true; $parameters.Bench = $true }
    else { $parameters.Test = $true }
    & (Join-Path $PSScriptRoot 'scripts\Build.ps1') @parameters | Out-Host
} catch { Write-Host $_; $exitCode = 7 }
$after = @($env:Path, $env:RUSTFLAGS, $env:CARGO_TARGET_DIR)
@{ environment_restored = (($before | ConvertTo-Json -Compress) -eq ($after | ConvertTo-Json -Compress)); exit_code = $exitCode } | ConvertTo-Json | Set-Content -LiteralPath ($Result + '.harness.json') -Encoding UTF8
exit $exitCode
'@ | Set-Content -LiteralPath $harness -Encoding utf8
$sourceBinaries = Split-Path -Path $receipt.binaries.'f1-halo-telemetry.exe'.path -Parent
$powershell = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
function Run-Case([string]$Name, [string]$Failure, [string]$Mode = 'publish', [string]$ExistingTarget = '') {
    $target = if ($ExistingTarget) { $ExistingTarget } else { Join-Path $directory ("target $Name") }
    $resultFile = Join-Path $directory ("result-$Name.json")
    $start = [Diagnostics.ProcessStartInfo]::new()
    $start.FileName = $powershell
    $start.Arguments = '-NoProfile -NonInteractive -ExecutionPolicy Bypass -File "' + $harness + '" -Target "' + $target + '" -Failure "' + $Failure + '" -Mode ' + $Mode + ' -Stub "' + $stubPath + '" -SourceBinaries "' + $sourceBinaries + '" -Result "' + $resultFile + '"'
    $start.WorkingDirectory = $root; $start.UseShellExecute = $false; $start.CreateNoWindow = $true
    $start.RedirectStandardOutput = $true; $start.RedirectStandardError = $true
    $process = [Diagnostics.Process]::new(); $process.StartInfo = $start
    try {
        $process.Start() | Out-Null; $stdout = $process.StandardOutput.ReadToEndAsync(); $stderr = $process.StandardError.ReadToEndAsync()
        if (-not $process.WaitForExit(30000)) { $process.Kill(); throw "Workflow fixture timeout: $Name" }
        [IO.File]::WriteAllText((Join-Path $directory ($Name + '.log')), $stdout.GetAwaiter().GetResult() + $stderr.GetAwaiter().GetResult())
        return [pscustomobject]@{ exit_code = $process.ExitCode; target = $target; result = $resultFile }
    } finally { $process.Dispose() }
}

$successful = Run-Case 'passed' ''
Assert ($successful.exit_code -eq 0) 'PublishLatest completes only the full successful workflow fixture'
$state = Get-F1PublicationState -RepositoryRoot $root
Assert ($state.shortcut.target -eq (Join-Path $successful.target 'release\f1-halo-telemetry.exe')) 'Build workflow publishes its exact isolated result, never an old target'
$trace = Get-Content -LiteralPath ($successful.target + '.commands.log')
Assert (@($trace | Where-Object { $_ -match '"?test"? --locked' }).Count -eq 1) 'PublishLatest enables tests without needing -Test'
Assert (@($trace | Where-Object { $_ -match 'bench --locked' }).Count -eq 7) 'PublishLatest requires all seven benchmarks'
$linkPath = Join-Path $root 'Avvia F1 ZEBBILEMETRY - Latest.lnk'; $registryPath = Join-Path $root 'builds\local\registry.json'
$linkHash = Sha $linkPath; $registryHash = Sha $registryPath
foreach ($failure in @('format','check','tests','clippy','release','storage','input_changed')) {
    $failed = Run-Case $failure $failure
    Assert ($failed.exit_code -ne 0) "Build workflow stops on $failure"
    Assert ((Sha $linkPath) -eq $linkHash -and (Sha $registryPath) -eq $registryHash) "$failure preserves published Latest and registry byte-for-byte"
    Assert (-not (Test-Path -LiteralPath (Join-Path $failed.target 'release\f1-halo-telemetry.validation.json'))) "$failure produces no promotable validation receipt"
    $environment = Get-Content -LiteralPath ($failed.result + '.harness.json') -Raw | ConvertFrom-Json
    Assert $environment.environment_restored "$failure restores build environment"
}
$reuse = Run-Case 'reuse' '' 'publish' $successful.target
Assert ($reuse.exit_code -ne 0 -and (Sha $linkPath) -eq $linkHash) 'Existing target directory cannot overwrite an original published EXE'
$registered = Run-Case 'register-only' '' 'register'
Assert ($registered.exit_code -eq 0 -and (Sha $linkPath) -eq $linkHash) 'Validated build is registered without implicit Latest promotion'
$state = Get-F1PublicationState -RepositoryRoot $root
Assert (@($state.registry.publications).Count -eq 2) 'All valid workflow builds are registered'
$partial = Run-Case 'partial' '' 'partial'
Assert ($partial.exit_code -eq 0 -and (Sha $linkPath) -eq $linkHash) 'Build without benchmarks remains unselected'
$partialResult = Get-Content -LiteralPath $partial.result -Raw | ConvertFrom-Json
Assert ($partialResult.status -eq 'built_not_validated') 'Partial build receipt cannot claim passed validation'

# Exercise the actual root CMD wrapper under a path with spaces; never open a .lnk.
$cmd = [Diagnostics.ProcessStartInfo]::new()
$cmd.FileName = $env:ComSpec
$cmd.Arguments = '/d /s /c ""' + (Join-Path $root 'Aggiorna-build-latest.cmd') + '" -Status"'
$cmd.WorkingDirectory = $directory; $cmd.UseShellExecute = $false; $cmd.CreateNoWindow = $true
$cmd.RedirectStandardOutput = $true; $cmd.RedirectStandardError = $true
$process = [Diagnostics.Process]::new(); $process.StartInfo = $cmd
try {
    $process.Start() | Out-Null; $stdout = $process.StandardOutput.ReadToEndAsync(); $stderr = $process.StandardError.ReadToEndAsync()
    if (-not $process.WaitForExit(10000)) { $process.Kill(); throw 'CMD wrapper timeout' }
    $statusText = $stdout.GetAwaiter().GetResult(); $errors = $stderr.GetAwaiter().GetResult()
    [IO.File]::WriteAllText((Join-Path $directory 'cmd-status.log'), $statusText + $errors)
    Assert ($process.ExitCode -eq 0 -and $statusText.Contains($receipt.identity_from_candidate_cli.build_id)) 'CMD wrapper works from another working directory with spaces in all paths'
} finally { $process.Dispose() }
$officialAfter = @(Sha $officialLink; Sha $officialRegistry)
Assert ((ConvertTo-Json -InputObject $officialBefore -Compress) -eq (ConvertTo-Json -InputObject $officialAfter -Compress)) 'Workflow fixtures never change real project Latest or registry'
Assert ((Sha (Join-Path $successful.target 'release\f1-halo-telemetry.exe')) -eq $receipt.binaries.'f1-halo-telemetry.exe'.sha256) 'First published executable remains byte-identical after all failed builds'
$report = [ordered]@{
    utc = [DateTime]::UtcNow.ToString('o'); passed = $results.Count; failed = 0; sandbox = $directory
    compiler_stubs_used = $true; rust_recompiled = $false; application_started = $false; datasets_accessed = $false
    tests = @($results.ToArray())
}
if ([string]::IsNullOrWhiteSpace($ResultPath)) { $ResultPath = Join-Path $directory 'results.json' }
[IO.File]::WriteAllText($ResultPath, ($report | ConvertTo-Json -Depth 16), [Text.UTF8Encoding]::new($false))
Write-Output "$($results.Count) build workflow checks PASS. Result: $ResultPath"
