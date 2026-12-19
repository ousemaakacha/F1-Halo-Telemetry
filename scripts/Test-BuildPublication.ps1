[CmdletBinding()]
param([Parameter(Mandatory)][string]$CandidateReceipt, [string]$ResultPath)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$workspace = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
Import-Module (Join-Path $PSScriptRoot 'BuildPublication.psm1') -Force
$receipt = Get-Content -LiteralPath $CandidateReceipt -Raw | ConvertFrom-Json
$directory = Join-Path $workspace ('.cache\build-publication-tests\' + [guid]::NewGuid().ToString('N'))
[IO.Directory]::CreateDirectory($directory) | Out-Null
$root = Join-Path $directory 'workspace con spazi'
[IO.Directory]::CreateDirectory($root) | Out-Null
$results = [Collections.Generic.List[object]]::new()

function Sha([string]$Path) {
    if (Test-Path -LiteralPath $Path -PathType Leaf) { return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash }
    return $null
}
function Assert([bool]$Condition, [string]$Name) {
    if (-not $Condition) { throw "FAIL: $Name" }
    $results.Add([pscustomobject]@{ test = $Name; pass = $true })
    Write-Output "PASS: $Name"
}
function Save($Value, [string]$Path) { [IO.File]::WriteAllText($Path, ($Value | ConvertTo-Json -Depth 64), [Text.UTF8Encoding]::new($false)) }
function Copy-Receipt([string]$BuildDirectory) {
    $value = $receipt | ConvertTo-Json -Depth 64 | ConvertFrom-Json
    foreach ($name in @('f1-halo-telemetry.exe','race-intelligence.exe')) { $value.binaries.$name.path = Join-Path $BuildDirectory $name }
    return $value
}
function Reject([scriptblock]$Action, [string]$Name) {
    $beforeLink = Sha $shortcut; $beforeRegistry = Sha $registryPath
    $rejected = $false
    try { & $Action | Out-Null } catch { $rejected = $true }
    Assert $rejected $Name
    Assert ((Sha $shortcut) -eq $beforeLink -and (Sha $registryPath) -eq $beforeRegistry) "$Name preserves Latest and registry bytes"
}

$officialLink = Join-Path $workspace 'Avvia F1 ZEBBILEMETRY - Latest.lnk'
$officialRegistry = Join-Path $workspace 'builds\local\registry.json'
$officialBefore = @(Sha $officialLink; Sha $officialRegistry)
$originalApp = $receipt.binaries.'f1-halo-telemetry.exe'.path
$originalCli = $receipt.binaries.'race-intelligence.exe'.path
$originalHashes = @(Sha $originalApp; Sha $originalCli)
$shortcut = Join-Path $root 'Avvia F1 ZEBBILEMETRY - Latest.lnk'
$registryPath = Join-Path $root 'builds\local\registry.json'
$buildA = Join-Path $directory 'build A con spazi'; $buildB = Join-Path $directory 'build B con spazi'
foreach ($build in @($buildA,$buildB)) {
    [IO.Directory]::CreateDirectory($build) | Out-Null
    foreach ($name in @('f1-halo-telemetry.exe','race-intelligence.exe')) { Copy-Item -LiteralPath $receipt.binaries.$name.path -Destination (Join-Path $build $name) }
    Save (Copy-Receipt $build) (Join-Path $build 'candidate-build.json')
}
$exeA = Join-Path $buildA 'f1-halo-telemetry.exe'; $exeB = Join-Path $buildB 'f1-halo-telemetry.exe'
$receiptA = Join-Path $buildA 'candidate-build.json'; $receiptB = Join-Path $buildB 'candidate-build.json'
$configA = Join-Path $directory 'config A con spazi.json'; $configB = Join-Path $directory 'config B con spazi.json'
Save @{ recording_mode = 'Disabled'; synthetic_launcher_test = $true } $configA
Save @{ recording_mode = 'Disabled'; synthetic_launcher_test = $true } $configB

Reject { Publish-F1Build -RepositoryRoot $root -Executable (Join-Path $directory 'missing.exe') -ValidationReceipt $receiptA -Purpose Test -WorkingDirectory $root } 'Missing executable rejected'
$registered = Publish-F1Build -RepositoryRoot $root -Executable $exeA -ValidationReceipt $receiptA -Purpose 'Test registration' -RegisterOnly
Assert (-not (Test-Path -LiteralPath $shortcut)) 'Register-only never creates Latest'
Assert ($registered.build_id -eq $receipt.identity_from_candidate_cli.build_id) 'Build ID taken from verified paired CLI'
Reject { Restore-F1Build -RepositoryRoot $root } 'First publication has no implicit rollback target'
$a = Publish-F1Build -RepositoryRoot $root -Executable $exeA -ValidationReceipt $receiptA -Purpose 'Test A' -WorkingDirectory $buildA -ConfigPath $configA
$state = Get-F1PublicationState -RepositoryRoot $root
Assert ($state.shortcut.target -eq $exeA) 'Real Windows shortcut targets exact executable with spaces'
Assert ($state.shortcut.working_directory -eq $buildA) 'Working directory is exact, including spaces'
Assert ($state.shortcut.arguments -eq ('--config "' + $configA + '"')) 'Config argument with spaces remains quoted'
Assert ($state.selected.sha256 -eq $receipt.binaries.'f1-halo-telemetry.exe'.sha256) 'Registered SHA matches original executable'
Assert ($state.selected.git_commit -eq $receipt.identity_from_candidate_cli.git_revision -and $state.selected.compiled_utc -and $state.selected.purpose -and $state.selected.application_version) 'Commit, compilation date, purpose and version recorded'
$b = Publish-F1Build -RepositoryRoot $root -Executable $exeB -ValidationReceipt $receiptB -Purpose 'Test B'
$state = Get-F1PublicationState -RepositoryRoot $root
Assert ($state.shortcut.target -eq $exeB -and $state.shortcut.working_directory -eq $buildA -and $state.shortcut.arguments -eq ('--config "' + $configA + '"')) 'New build inherits launch context without changing storage directory'
$rolledBack = Restore-F1Build -RepositoryRoot $root
$state = Get-F1PublicationState -RepositoryRoot $root
Assert ($rolledBack.publication_id -eq $a.publication_id -and $state.shortcut.target -eq $exeA) 'Rollback restores previous executable'
$restored = Restore-F1Build -RepositoryRoot $root -PublicationId $b.publication_id
Assert ($restored.publication_id -eq $b.publication_id) 'Restore by publication ID works'
$context = Publish-F1Build -RepositoryRoot $root -Executable $exeB -ValidationReceipt $receiptB -Purpose 'Test changed context' -WorkingDirectory $buildB -ConfigPath $configB
Restore-F1Build -RepositoryRoot $root -PublicationId $a.publication_id | Out-Null
$state = Get-F1PublicationState -RepositoryRoot $root
Assert ($state.shortcut.working_directory -eq $buildA -and $state.shortcut.arguments -eq ('--config "' + $configA + '"')) 'Rollback restores working directory and config, not only EXE'

Reject { Publish-F1Build -RepositoryRoot $root -Executable $exeB -Purpose Test } 'Missing validation receipt rejected without directory scanning'
$bad = Copy-Receipt $buildB
$bad.checks | Where-Object { $_.phase -eq 'tests' } | ForEach-Object { $_.exit_code = 1 }
$badReceipt = Join-Path $directory 'failed-receipt.json'; Save $bad $badReceipt
Reject { Publish-F1Build -RepositoryRoot $root -Executable $exeB -ValidationReceipt $badReceipt -Purpose Test } 'Failed tests never update Latest'
$bad = Copy-Receipt $buildB; $bad.checks = @($bad.checks | Where-Object { $_.phase -ne 'benchmark' }); Save $bad $badReceipt
Reject { Publish-F1Build -RepositoryRoot $root -Executable $exeB -ValidationReceipt $badReceipt -Purpose Test } 'Incomplete QA never updates Latest'
$bad = Copy-Receipt $buildB; $bad.binaries.'f1-halo-telemetry.exe'.sha256 = '0' * 64; Save $bad $badReceipt
Reject { Publish-F1Build -RepositoryRoot $root -Executable $exeB -ValidationReceipt $badReceipt -Purpose Test } 'Wrong executable hash rejected'
$bad = Copy-Receipt $buildB; $bad.identity_from_candidate_cli.build_id = 'wrong-build-id'; Save $bad $badReceipt
Reject { Publish-F1Build -RepositoryRoot $root -Executable $exeB -ValidationReceipt $badReceipt -Purpose Test } 'Mismatched CLI identity rejected'
$bad = Copy-Receipt $buildB; $bad.identity_from_candidate_cli.test_sources = $true; Save $bad $badReceipt
Reject { Publish-F1Build -RepositoryRoot $root -Executable $exeB -ValidationReceipt $badReceipt -Purpose Test } 'Test-source build not accepted as ordinary Release'
Reject { Publish-F1Build -RepositoryRoot $root -Executable $exeB -ValidationReceipt $receiptB -Purpose Test -WorkingDirectory (Join-Path $directory 'missing directory') } 'Missing working directory rejected'
Reject { Publish-F1Build -RepositoryRoot $root -Executable $exeB -ValidationReceipt $receiptB -Purpose Test -ConfigPath (Join-Path $directory 'missing config.json') } 'Missing explicit config rejected'
Reject { Publish-F1Build -RepositoryRoot $root -Executable $exeB -ValidationReceipt $receiptB -Purpose Test -ConfigPath $configB -UseDefaultConfig } 'Conflicting config options rejected'

# Real filesystem fault after the shortcut swap: the registry refuses replacement.
$registryLock = [IO.File]::Open($registryPath, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::Read)
try { Reject { Publish-F1Build -RepositoryRoot $root -Executable $exeB -ValidationReceipt $receiptB -Purpose 'Injected disk failure' } 'Registry write failure restores the original shortcut byte-for-byte' }
finally { $registryLock.Dispose() }
Assert (-not (Test-Path -LiteralPath (Join-Path $root 'builds\local\pending.json'))) 'Failed transaction leaves no pending selection'

# Simulate termination between the shortcut and registry swaps, then recover via public API.
$crashId = [guid]::NewGuid().ToString('N')
$crashDirectory = Join-Path $root "builds\local\transactions\$crashId"
[IO.Directory]::CreateDirectory($crashDirectory) | Out-Null
$oldShortcut = Sha $shortcut; $oldRegistry = Sha $registryPath
Copy-Item -LiteralPath $shortcut -Destination (Join-Path $crashDirectory 'before-shortcut.bin')
Copy-Item -LiteralPath $registryPath -Destination (Join-Path $crashDirectory 'before-registry.bin')
$interrupted = Join-Path $crashDirectory 'interrupted.lnk'
$shell = New-Object -ComObject WScript.Shell
$link = $shell.CreateShortcut($interrupted)
$link.TargetPath = $exeB; $link.WorkingDirectory = $buildB; $link.Arguments = '--config "' + $configB + '"'; $link.Save()
[Runtime.InteropServices.Marshal]::FinalReleaseComObject($link) | Out-Null
[Runtime.InteropServices.Marshal]::FinalReleaseComObject($shell) | Out-Null
Save @{ transaction_id = $crashId; registry_before = $oldRegistry.ToLowerInvariant(); registry_after = '0' * 64; shortcut_before = $oldShortcut.ToLowerInvariant(); shortcut_after = (Sha $interrupted).ToLowerInvariant() } (Join-Path $crashDirectory 'transaction.json')
Save @{ transaction_id = $crashId } (Join-Path $root 'builds\local\pending.json')
[IO.File]::Replace($interrupted, $shortcut, [NullString]::Value)
Get-F1PublicationState -RepositoryRoot $root | Out-Null
Assert ((Sha $shortcut) -eq $oldShortcut -and (Sha $registryPath) -eq $oldRegistry) 'Interrupted two-file transaction recovers previous shortcut and registry'
Assert (-not (Test-Path -LiteralPath (Join-Path $root 'builds\local\pending.json'))) 'Crash recovery clears pending transaction'

$stateBeforeLock = Sha $shortcut
$publicationLock = [IO.File]::Open((Join-Path $root 'builds\local\publication.lock'), [IO.FileMode]::Open, [IO.FileAccess]::ReadWrite, [IO.FileShare]::None)
try { Reject { Publish-F1Build -RepositoryRoot $root -Executable $exeB -ValidationReceipt $receiptB -Purpose Concurrent } 'Concurrent publication rejected' }
finally { $publicationLock.Dispose() }

# Exercise new workflow receipt schema as well as the imported UI receipt.
$nativeReceipt = [pscustomobject]@{
    schema_version = 1; kind = 'f1_candidate_validation'; status = 'passed'; purpose = 'New workflow schema'
    compiled_utc = ($receipt.checks | Where-Object { $_.phase -eq 'release' }).end
    identity = $receipt.identity_from_candidate_cli; binaries = (Copy-Receipt $buildB).binaries; checks = $receipt.checks
}
$nativePath = Join-Path $buildB 'f1-halo-telemetry.validation.json'; Save $nativeReceipt $nativePath
$native = Publish-F1Build -RepositoryRoot $root -Executable $exeB
Assert ($native.purpose -eq 'New workflow schema') 'Generated receipt next to explicit EXE supported'
$nativeReceipt.status = 'built_not_validated'; Save $nativeReceipt $nativePath
Reject { Publish-F1Build -RepositoryRoot $root -Executable $exeB } 'Build without full validation never changes Latest'

# A completely fresh CMD/PowerShell process must publish without module preloading.
[IO.Directory]::CreateDirectory((Join-Path $root 'scripts')) | Out-Null
foreach ($name in @('Publish-Build.ps1','BuildPublication.psm1')) { Copy-Item -LiteralPath (Join-Path $PSScriptRoot $name) -Destination (Join-Path $root "scripts\$name") }
Copy-Item -LiteralPath (Join-Path $workspace 'Aggiorna-build-latest.cmd') -Destination $root
$cmdStart = [Diagnostics.ProcessStartInfo]::new()
$cmdStart.FileName = $env:ComSpec
$cmdStart.Arguments = '/d /s /c ""' + (Join-Path $root 'Aggiorna-build-latest.cmd') + '" "' + $exeA + '" -ValidationReceipt "' + $receiptA + '" -Purpose "Fresh CMD" -WorkingDirectory "' + $buildA + '" -ConfigPath "' + $configA + '""'
$cmdStart.WorkingDirectory = $directory; $cmdStart.UseShellExecute = $false; $cmdStart.CreateNoWindow = $true
$cmdStart.RedirectStandardOutput = $true; $cmdStart.RedirectStandardError = $true
foreach ($iteration in @(1,2)) {
    $beforeRepeatedLink = Sha $shortcut; $beforeRepeatedRegistry = Sha $registryPath
    $process = [Diagnostics.Process]::new(); $process.StartInfo = $cmdStart
    try {
        $process.Start() | Out-Null; $output = $process.StandardOutput.ReadToEndAsync(); $errors = $process.StandardError.ReadToEndAsync()
        if (-not $process.WaitForExit(10000)) { $process.Kill(); throw 'Fresh CMD publication timeout' }
        $text = $output.GetAwaiter().GetResult() + $errors.GetAwaiter().GetResult()
        Assert ($process.ExitCode -eq 0) "Fresh CMD publication $iteration works with quoted EXE, receipt, config and working directory"
        if ($iteration -eq 2) { Assert ((Sha $shortcut) -eq $beforeRepeatedLink -and (Sha $registryPath) -eq $beforeRepeatedRegistry) 'Identical explicit selection is idempotent and creates no duplicate history' }
    } finally { $process.Dispose() }
}
$freshState = Get-F1PublicationState -RepositoryRoot $root
Assert ($freshState.shortcut.target -eq $exeA -and $freshState.shortcut.working_directory -eq $buildA) 'Fresh CMD selects the intended executable and working directory'

$after = @(Sha $originalApp; Sha $originalCli)
Assert ($after[0] -eq $originalHashes[0] -and $after[1] -eq $originalHashes[1]) 'Original app and CLI never modified'
$officialAfter = @(Sha $officialLink; Sha $officialRegistry)
Assert ((ConvertTo-Json -InputObject $officialBefore -Compress) -eq (ConvertTo-Json -InputObject $officialAfter -Compress)) 'Real project Latest and registry untouched by sandbox tests'
Assert (@(Get-ChildItem -LiteralPath $root -Filter '*Latest*.lnk').Count -eq 1) 'Exactly one official Latest shortcut in sandbox root'

$report = [ordered]@{
    utc = [DateTime]::UtcNow.ToString('o'); passed = $results.Count; failed = 0
    candidate_receipt = (Resolve-Path -LiteralPath $CandidateReceipt).Path
    sandbox = $directory; application_started = $false; datasets_accessed = $false
    tests = @($results.ToArray())
}
if ([string]::IsNullOrWhiteSpace($ResultPath)) { $ResultPath = Join-Path $directory 'results.json' }
Save $report $ResultPath
Write-Output "$($results.Count) publication checks PASS. Result: $ResultPath"
