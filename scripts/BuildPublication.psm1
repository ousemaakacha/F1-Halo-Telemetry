Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$script:ShortcutName = 'Avvia F1 ZEBBILEMETRY - Latest.lnk'

function Get-Field($Value, [string]$Name, $Default = $null) {
    if ($null -ne $Value -and $null -ne $Value.PSObject.Properties[$Name]) { return $Value.$Name }
    return $Default
}

function Get-Json([string]$Path) {
    return (Get-Content -LiteralPath $Path -Raw -Encoding UTF8 | ConvertFrom-Json)
}

function Get-Sha([string]$Path) {
    # Hashing must also work in a clean Windows PowerShell module scope.
    $stream = [IO.File]::OpenRead($Path)
    $algorithm = [Security.Cryptography.SHA256]::Create()
    try { return ([BitConverter]::ToString($algorithm.ComputeHash($stream))).Replace('-', '').ToLowerInvariant() }
    finally { $algorithm.Dispose(); $stream.Dispose() }
}

function Get-Leaf([string]$Path) {
    $item = Get-Item -LiteralPath $Path -Force -ErrorAction Stop
    if ($item.PSIsContainer) { throw "Atteso un file: $Path" }
    return $item.FullName
}

function Write-DurableJson([string]$Path, $Value) {
    $bytes = [Text.UTF8Encoding]::new($false).GetBytes(($Value | ConvertTo-Json -Depth 64))
    $stream = [IO.FileStream]::new($Path, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::None, 4096, [IO.FileOptions]::WriteThrough)
    try { $stream.Write($bytes, 0, $bytes.Length); $stream.Flush($true) } finally { $stream.Dispose() }
}

function Set-AtomicFile([string]$Staged, [string]$Destination) {
    if ([IO.File]::Exists($Destination)) { [IO.File]::Replace($Staged, $Destination, [NullString]::Value) }
    else { [IO.File]::Move($Staged, $Destination) }
}

function Get-Paths([string]$RepositoryRoot) {
    $item = Get-Item -LiteralPath $RepositoryRoot -ErrorAction Stop
    if (-not $item.PSIsContainer) { throw 'RepositoryRoot deve essere una directory.' }
    $root = $item.FullName
    $state = Join-Path $root 'builds\local'
    [IO.Directory]::CreateDirectory($state) | Out-Null
    return [pscustomobject]@{
        Root = $root; State = $state; Registry = Join-Path $state 'registry.json'
        Shortcut = Join-Path $root $script:ShortcutName
        Pending = Join-Path $state 'pending.json'; Lock = Join-Path $state 'publication.lock'
    }
}

function Get-PublicationLock($Paths) {
    try { return [IO.File]::Open($Paths.Lock, [IO.FileMode]::OpenOrCreate, [IO.FileAccess]::ReadWrite, [IO.FileShare]::None) }
    catch { throw "Pubblicazione gia in corso o registro non accessibile: $($Paths.State)" }
}

function Get-Shortcut([string]$Path) {
    $shell = New-Object -ComObject WScript.Shell
    $link = $null
    try {
        $link = $shell.CreateShortcut($Path)
        return [pscustomobject]@{
            target = $link.TargetPath; arguments = $link.Arguments
            working_directory = $link.WorkingDirectory; description = $link.Description
        }
    } finally {
        if ($null -ne $link) { [Runtime.InteropServices.Marshal]::FinalReleaseComObject($link) | Out-Null }
        [Runtime.InteropServices.Marshal]::FinalReleaseComObject($shell) | Out-Null
    }
}

function New-Shortcut([string]$Path, $Record) {
    $shell = New-Object -ComObject WScript.Shell
    $link = $null
    try {
        $link = $shell.CreateShortcut($Path)
        $link.TargetPath = $Record.executable
        $link.WorkingDirectory = $Record.launch.working_directory
        $link.Arguments = $Record.launch.arguments
        $link.Description = "F1 ZEBBILEMETRY Latest | $($Record.build_id) | $($Record.publication_id)"
        $link.IconLocation = "$($Record.executable),0"
        $link.WindowStyle = 1
        $link.Save()
    } finally {
        if ($null -ne $link) { [Runtime.InteropServices.Marshal]::FinalReleaseComObject($link) | Out-Null }
        [Runtime.InteropServices.Marshal]::FinalReleaseComObject($shell) | Out-Null
    }
    $actual = Get-Shortcut $Path
    if ($actual.target -ne $Record.executable -or $actual.arguments -ne $Record.launch.arguments -or
        $actual.working_directory -ne $Record.launch.working_directory) { throw 'Verifica del collegamento staging fallita.' }
}

function Restore-Transaction($Paths) {
    if (-not [IO.File]::Exists($Paths.Pending)) { return }
    $pending = Get-Json $Paths.Pending
    $id = [guid]::Parse($pending.transaction_id).ToString('N')
    $transaction = Join-Path $Paths.State "transactions\$id"
    $info = Get-Json (Join-Path $transaction 'transaction.json')
    foreach ($entry in @(
        @{ destination = $Paths.Shortcut; name = 'shortcut'; before = $info.shortcut_before; after = $info.shortcut_after },
        @{ destination = $Paths.Registry; name = 'registry'; before = $info.registry_before; after = $info.registry_after }
    )) {
        $current = if ([IO.File]::Exists($entry.destination)) { Get-Sha $entry.destination } else { $null }
        if ($current -eq $entry.before) { continue }
        if ($null -ne $current -and $current -ne $entry.after) { throw "File launcher modificato esternamente durante la transazione: $($entry.destination)" }
        if ($null -eq $entry.before) {
            if ($null -ne $current) { [IO.File]::Delete($entry.destination) }
        } else {
            $backup = Join-Path $transaction ("before-" + $entry.name + '.bin')
            if ((Get-Sha $backup) -ne $entry.before) { throw 'Backup della pubblicazione non integro.' }
            $restore = Join-Path $transaction ([guid]::NewGuid().ToString('N') + '.restore')
            [IO.File]::Copy($backup, $restore, $false)
            Set-AtomicFile $restore $entry.destination
        }
    }
    [IO.File]::Delete($Paths.Pending)
    Write-DurableJson (Join-Path $transaction ([guid]::NewGuid().ToString('N') + '.recovered.json')) @{
        outcome = 'rolled_back'; utc = [DateTime]::UtcNow.ToString('o')
    }
}

function Get-Registry($Paths) {
    if (-not [IO.File]::Exists($Paths.Registry)) {
        if ([IO.File]::Exists($Paths.Shortcut)) { throw 'Latest esiste senza registro: non viene sovrascritto automaticamente.' }
        return [pscustomobject]@{ schema_version = 1; current_publication_id = $null; publications = @(); history = @() }
    }
    $registry = Get-Json $Paths.Registry
    if ($registry.schema_version -ne 1) { throw 'Versione registro build non supportata.' }
    return $registry
}

function Invoke-OfflineBuildInfo([string]$Cli) {
    $start = [Diagnostics.ProcessStartInfo]::new()
    $start.FileName = $Cli; $start.Arguments = 'build-info'
    $start.WorkingDirectory = [IO.Path]::GetDirectoryName($Cli)
    $start.UseShellExecute = $false; $start.CreateNoWindow = $true
    $start.RedirectStandardOutput = $true; $start.RedirectStandardError = $true
    $process = [Diagnostics.Process]::new(); $process.StartInfo = $start
    try {
        if (-not $process.Start()) { throw 'CLI build-info non avviata.' }
        $output = $process.StandardOutput.ReadToEndAsync(); $errors = $process.StandardError.ReadToEndAsync()
        if (-not $process.WaitForExit(10000)) { $process.Kill(); throw 'Timeout CLI build-info.' }
        $stdout = $output.GetAwaiter().GetResult(); $stderr = $errors.GetAwaiter().GetResult()
        if ($process.ExitCode -ne 0) { throw "CLI build-info fallita: $stderr" }
        return ($stdout | ConvertFrom-Json)
    } finally { $process.Dispose() }
}

function Get-VerifiedCandidate([string]$Executable, $Evidence) {
    $exe = Get-Leaf $Executable
    if ([IO.Path]::GetFileName($exe) -ne 'f1-halo-telemetry.exe') { throw 'Selezionare esplicitamente f1-halo-telemetry.exe.' }
    if ((Get-Field $Evidence 'kind') -eq 'f1_candidate_validation') {
        if ($Evidence.schema_version -ne 1 -or $Evidence.status -ne 'passed') { throw 'Validazione della candidata incompleta o fallita.' }
        $identity = $Evidence.identity; $compiled = $Evidence.compiled_utc
    } elseif ($null -ne (Get-Field $Evidence 'identity_from_candidate_cli')) {
        # Import of the existing UI QA receipt, bound to the exact original binary hashes.
        $identity = $Evidence.identity_from_candidate_cli
        $release = @($Evidence.checks | Where-Object { $_.phase -eq 'release' })
        if ($release.Count -ne 1) { throw 'Ricevuta UI senza un esito Release univoco.' }
        $compiled = $release[0].end
    } else { throw 'Ricevuta QA non riconosciuta. Usare scripts/Build.ps1 -Test -Bench.' }
    $checks = @($Evidence.checks)
    $phases = @($checks | ForEach-Object { $_.phase })
    foreach ($required in @('format', 'check', 'clippy', 'tests', 'release', 'benchmark')) {
        if ($required -notin $phases) { throw "Controllo QA mancante: $required" }
    }
    foreach ($check in $checks) { if ($check.exit_code -ne 0) { throw "Controllo QA fallito: $($check.phase)" } }
    if ($identity.configuration -ne 'release' -or $identity.test_sources -ne $false -or
        $identity.target -ne 'x86_64-pc-windows-gnu' -or $null -ne $identity.fingerprint_error -or
        [string]::IsNullOrWhiteSpace($identity.build_id) -or $identity.git_revision -notmatch '^[0-9a-f]{40}$') {
        throw 'Identita Release ordinaria non valida.'
    }
    $appStamp = $Evidence.binaries.'f1-halo-telemetry.exe'
    $cliStamp = $Evidence.binaries.'race-intelligence.exe'
    if ((Get-Leaf $appStamp.path) -ne $exe) { throw 'Ricevuta QA riferita a un altro eseguibile.' }
    $cli = Get-Leaf (Join-Path ([IO.Path]::GetDirectoryName($exe)) 'race-intelligence.exe')
    if ((Get-Leaf $cliStamp.path) -ne $cli -or (Get-Sha $exe) -ne $appStamp.sha256 -or (Get-Sha $cli) -ne $cliStamp.sha256) {
        throw 'SHA-256 o coppia app/CLI diversi dalla candidata verificata.'
    }
    $actual = Invoke-OfflineBuildInfo $cli
    foreach ($field in @('build_id','git_revision','application_version','algorithm_version','configuration','target','test_sources','schema_version','dirty')) {
        if ($actual.$field -cne $identity.$field) { throw "Identita CLI non corrispondente alla ricevuta: $field" }
    }
    if ($null -ne $actual.fingerprint_error) { throw 'Fingerprint della CLI non disponibile.' }
    # PowerShell 7 can deserialize ISO JSON dates directly; 5.1 leaves strings.
    if ($compiled -is [DateTimeOffset]) { $compiledAt = $compiled.ToUniversalTime().ToString('o') }
    elseif ($compiled -is [DateTime]) { $compiledAt = ([DateTimeOffset]$compiled.ToUniversalTime()).ToString('o') }
    else { $compiledAt = [DateTimeOffset]::Parse([string]$compiled, [Globalization.CultureInfo]::InvariantCulture).ToUniversalTime().ToString('o') }
    return [pscustomobject]@{
        executable = $exe; sha256 = Get-Sha $exe; cli = $cli; cli_sha256 = Get-Sha $cli
        identity = $actual; compiled_utc = $compiledAt
        executable_last_write_utc = (Get-Item -LiteralPath $exe).LastWriteTimeUtc.ToString('o')
        windows_file_version = (Get-Item -LiteralPath $exe).VersionInfo.FileVersion
    }
}

function Set-Publication($Paths, $Registry, $Record, [bool]$UpdateShortcut) {
    $id = [guid]::NewGuid().ToString('N')
    $transaction = Join-Path $Paths.State "transactions\$id"
    [IO.Directory]::CreateDirectory($transaction) | Out-Null
    $stagedRegistry = Join-Path $transaction 'registry.next.json'
    Write-DurableJson $stagedRegistry $Registry
    $beforeRegistry = if ([IO.File]::Exists($Paths.Registry)) { Get-Sha $Paths.Registry } else { $null }
    $beforeShortcut = if ([IO.File]::Exists($Paths.Shortcut)) { Get-Sha $Paths.Shortcut } else { $null }
    if ($null -ne $beforeRegistry) { [IO.File]::Copy($Paths.Registry, (Join-Path $transaction 'before-registry.bin'), $false) }
    if ($null -ne $beforeShortcut) { [IO.File]::Copy($Paths.Shortcut, (Join-Path $transaction 'before-shortcut.bin'), $false) }
    $afterShortcut = $beforeShortcut
    $stagedShortcut = Join-Path $transaction 'shortcut.next.lnk'
    if ($UpdateShortcut) { New-Shortcut $stagedShortcut $Record; $afterShortcut = Get-Sha $stagedShortcut }
    Write-DurableJson (Join-Path $transaction 'transaction.json') @{
        transaction_id = $id; registry_before = $beforeRegistry; registry_after = Get-Sha $stagedRegistry
        shortcut_before = $beforeShortcut; shortcut_after = $afterShortcut
    }
    $pending = Join-Path $transaction 'pending.next.json'
    Write-DurableJson $pending @{ transaction_id = $id }
    [IO.File]::Move($pending, $Paths.Pending)
    try {
        if ($UpdateShortcut) { Set-AtomicFile $stagedShortcut $Paths.Shortcut }
        Set-AtomicFile $stagedRegistry $Paths.Registry
        [IO.File]::Delete($Paths.Pending)
    } catch {
        $failure = $_
        Restore-Transaction $Paths
        throw $failure
    } finally {
        if ([IO.File]::Exists($stagedShortcut)) { [IO.File]::Delete($stagedShortcut) }
    }
}

function Publish-F1Build {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory)][string]$RepositoryRoot,
        [Parameter(Mandatory)][string]$Executable,
        [string]$ValidationReceipt, [string]$Purpose,
        [string]$WorkingDirectory, [string]$ConfigPath,
        [switch]$UseDefaultConfig, [switch]$RegisterOnly
    )
    if ($UseDefaultConfig -and $PSBoundParameters.ContainsKey('ConfigPath')) { throw 'Scegliere ConfigPath oppure UseDefaultConfig.' }
    $paths = Get-Paths $RepositoryRoot
    $lock = Get-PublicationLock $paths
    $appLock = $null; $cliLock = $null
    try {
        Restore-Transaction $paths
        $registry = Get-Registry $paths
        $exe = Get-Leaf $Executable
        if ([string]::IsNullOrWhiteSpace($ValidationReceipt)) { $ValidationReceipt = Join-Path ([IO.Path]::GetDirectoryName($exe)) 'f1-halo-telemetry.validation.json' }
        $receiptPath = Get-Leaf $ValidationReceipt
        $evidence = Get-Json $receiptPath
        $candidate = Get-VerifiedCandidate $exe $evidence
        if ([string]::IsNullOrWhiteSpace($Purpose)) { $Purpose = Get-Field $evidence 'purpose' }
        if ([string]::IsNullOrWhiteSpace($Purpose)) { throw 'Specificare lo scopo con -Purpose.' }
        $current = @($registry.publications | Where-Object { $_.publication_id -eq $registry.current_publication_id })
        if (-not $RegisterOnly) {
            if ([string]::IsNullOrWhiteSpace($WorkingDirectory) -and $current.Count -eq 1) { $WorkingDirectory = $current[0].launch.working_directory }
            if ([string]::IsNullOrWhiteSpace($WorkingDirectory)) { throw 'Prima pubblicazione: specificare -WorkingDirectory per conservare il contesto storage.' }
            $WorkingDirectory = (Get-Item -LiteralPath $WorkingDirectory -ErrorAction Stop).FullName
            if (-not [IO.Directory]::Exists($WorkingDirectory)) { throw 'Working directory non valida.' }
            if (-not $PSBoundParameters.ContainsKey('ConfigPath') -and -not $UseDefaultConfig -and $current.Count -eq 1) { $ConfigPath = $current[0].launch.config_path }
            if (-not [string]::IsNullOrWhiteSpace($ConfigPath)) { $ConfigPath = Get-Leaf $ConfigPath }
        }
        $arguments = if ([string]::IsNullOrWhiteSpace($ConfigPath)) { '' } else { '--config "' + $ConfigPath + '"' }
        if (-not $RegisterOnly -and $current.Count -eq 1 -and
            $current[0].executable -eq $candidate.executable -and $current[0].sha256 -eq $candidate.sha256 -and
            $current[0].cli_sha256 -eq $candidate.cli_sha256 -and $current[0].purpose -eq $Purpose -and
            $current[0].launch.working_directory -eq $WorkingDirectory -and $current[0].launch.arguments -eq $arguments -and
            $current[0].validation_receipt_sha256 -eq (Get-Sha $receiptPath) -and [IO.File]::Exists($paths.Shortcut)) {
            $existingLink = Get-Shortcut $paths.Shortcut
            if ($existingLink.target -eq $candidate.executable -and $existingLink.working_directory -eq $WorkingDirectory -and $existingLink.arguments -eq $arguments) {
                return $current[0]
            }
        }
        $record = [pscustomobject][ordered]@{
            publication_id = [guid]::NewGuid().ToString('N'); registered_utc = [DateTime]::UtcNow.ToString('o')
            build_id = $candidate.identity.build_id; application_version = $candidate.identity.application_version
            git_commit = $candidate.identity.git_revision; git_dirty = $candidate.identity.dirty
            executable = $candidate.executable; sha256 = $candidate.sha256
            cli = $candidate.cli; cli_sha256 = $candidate.cli_sha256
            compiled_utc = $candidate.compiled_utc; executable_last_write_utc = $candidate.executable_last_write_utc
            purpose = $Purpose; windows_file_version = $candidate.windows_file_version
            launch = [pscustomobject]@{ working_directory = $WorkingDirectory; config_path = $ConfigPath; arguments = $arguments }
            validation_receipt = $receiptPath; validation_receipt_sha256 = Get-Sha $receiptPath
            validation_evidence = $evidence
        }
        # Keep the original binary paths immutable while the two launcher files are committed.
        $appLock = [IO.File]::Open($candidate.executable, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::Read)
        $cliLock = [IO.File]::Open($candidate.cli, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::Read)
        if ((Get-Sha $candidate.executable) -ne $candidate.sha256 -or (Get-Sha $candidate.cli) -ne $candidate.cli_sha256) { throw 'Binari cambiati durante la verifica.' }
        $registry.publications = @($registry.publications) + @($record)
        if (-not $RegisterOnly) {
            $registry.history = @($registry.history) + @([pscustomobject]@{
                action = 'promote'; utc = [DateTime]::UtcNow.ToString('o')
                previous = $registry.current_publication_id; selected = $record.publication_id
            })
            $registry.current_publication_id = $record.publication_id
        }
        Set-Publication $paths $registry $record (-not $RegisterOnly)
        return $record
    } finally {
        if ($null -ne $cliLock) { $cliLock.Dispose() }; if ($null -ne $appLock) { $appLock.Dispose() }; $lock.Dispose()
    }
}

function Restore-F1Build {
    [CmdletBinding()]
    param([Parameter(Mandatory)][string]$RepositoryRoot, [string]$PublicationId)
    $paths = Get-Paths $RepositoryRoot; $lock = Get-PublicationLock $paths
    $appLock = $null; $cliLock = $null
    try {
        Restore-Transaction $paths; $registry = Get-Registry $paths
        if ([string]::IsNullOrWhiteSpace($PublicationId)) {
            if (@($registry.history).Count -eq 0) { throw 'Nessuna candidata precedente.' }
            $PublicationId = $registry.history[-1].previous
        }
        if ([string]::IsNullOrWhiteSpace($PublicationId)) { throw 'Nessuna candidata precedente: questa e la prima selezione Latest.' }
        $matches = @($registry.publications | Where-Object { $_.publication_id -eq $PublicationId })
        if ($matches.Count -ne 1) { throw 'Pubblicazione richiesta assente o ambigua.' }
        $record = $matches[0]
        if (-not [IO.Directory]::Exists($record.launch.working_directory)) { throw 'Working directory precedente non disponibile.' }
        if (-not [string]::IsNullOrWhiteSpace($record.launch.config_path)) { Get-Leaf $record.launch.config_path | Out-Null }
        $candidate = Get-VerifiedCandidate $record.executable $record.validation_evidence
        $appLock = [IO.File]::Open($candidate.executable, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::Read)
        $cliLock = [IO.File]::Open($candidate.cli, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::Read)
        if ((Get-Sha $candidate.executable) -ne $record.sha256 -or (Get-Sha $candidate.cli) -ne $record.cli_sha256) { throw 'Binari del rollback cambiati.' }
        $registry.history = @($registry.history) + @([pscustomobject]@{
            action = 'rollback'; utc = [DateTime]::UtcNow.ToString('o')
            previous = $registry.current_publication_id; selected = $record.publication_id
        })
        $registry.current_publication_id = $record.publication_id
        Set-Publication $paths $registry $record $true
        return $record
    } finally {
        if ($null -ne $cliLock) { $cliLock.Dispose() }; if ($null -ne $appLock) { $appLock.Dispose() }; $lock.Dispose()
    }
}

function Get-F1PublicationState {
    [CmdletBinding()]
    param([Parameter(Mandatory)][string]$RepositoryRoot)
    $paths = Get-Paths $RepositoryRoot; $lock = Get-PublicationLock $paths
    try {
        Restore-Transaction $paths; $registry = Get-Registry $paths
        $selected = @($registry.publications | Where-Object { $_.publication_id -eq $registry.current_publication_id })
        return [pscustomobject]@{
            registry = $registry; shortcut_path = $paths.Shortcut
            shortcut = if ([IO.File]::Exists($paths.Shortcut)) { Get-Shortcut $paths.Shortcut } else { $null }
            selected = if ($selected.Count -eq 1) { $selected[0] } else { $null }
        }
    } finally { $lock.Dispose() }
}

Export-ModuleMember -Function Publish-F1Build, Restore-F1Build, Get-F1PublicationState
