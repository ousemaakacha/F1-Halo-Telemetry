[CmdletBinding()]
param(
    [switch]$Bootstrap,
    [switch]$Test,
    [switch]$Examples,
    [switch]$Bench,
    [switch]$PublishLatest,
    [string]$Purpose = 'release',
    [string]$WorkingDirectory,
    [string]$ConfigPath,
    [string]$TargetDirectory,
    [string]$ResultPath
)

$ErrorActionPreference = 'Stop'
$workspace = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$previousPath = $env:Path
$previousFlags = $env:RUSTFLAGS
$previousTarget = $env:CARGO_TARGET_DIR
$candidateId = [DateTime]::UtcNow.ToString('yyyyMMddTHHmmssfffZ') + '-' + [guid]::NewGuid().ToString('N').Substring(0, 8)
if ([string]::IsNullOrWhiteSpace($TargetDirectory)) {
    $base = if ([string]::IsNullOrWhiteSpace($previousTarget)) { Join-Path $workspace '.cache\candidate-builds' } else { $previousTarget }
    $TargetDirectory = Join-Path $base "$candidateId\target"
}
$TargetDirectory = [IO.Path]::GetFullPath($TargetDirectory)
if (Test-Path -LiteralPath $TargetDirectory) { throw 'Usare una nuova TargetDirectory: nessun binario esistente viene sovrascritto.' }
[IO.Directory]::CreateDirectory($TargetDirectory) | Out-Null
$env:CARGO_TARGET_DIR = $TargetDirectory
$qaDirectory = Join-Path ([IO.Path]::GetDirectoryName($TargetDirectory)) 'qa'
[IO.Directory]::CreateDirectory($qaDirectory) | Out-Null
$checks = [Collections.Generic.List[object]]::new()
if ($PublishLatest) { $Test = $true; $Bench = $true }

function Get-BuildInputDigest {
    $files = foreach ($name in @('src','tests','examples','benches','scripts','addons','assets','build.rs','Cargo.toml','Cargo.lock','validation/protected-datasets-v7.3.json')) {
        $path = Join-Path $workspace $name
        if (Test-Path -LiteralPath $path -PathType Leaf) { Get-Item -LiteralPath $path }
        elseif (Test-Path -LiteralPath $path -PathType Container) { Get-ChildItem -LiteralPath $path -File -Recurse | Where-Object { -not ($_.Attributes -band [IO.FileAttributes]::ReparsePoint) } }
    }
    $lines = @($files | Sort-Object FullName | ForEach-Object { $_.FullName.Substring($workspace.Length) + ':' + (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash })
    $algorithm = [Security.Cryptography.SHA256]::Create()
    try { return ([BitConverter]::ToString($algorithm.ComputeHash([Text.Encoding]::UTF8.GetBytes(($lines -join "`n"))))).Replace('-', '').ToLowerInvariant() }
    finally { $algorithm.Dispose() }
}

function Invoke-CheckedCargo([string]$Phase, [string[]]$Arguments) {
    $start = [Diagnostics.ProcessStartInfo]::new()
    $start.FileName = (Get-Command cargo -ErrorAction Stop).Source
    $start.Arguments = (@("+$toolchain") + $Arguments | ForEach-Object { '"' + $_.Replace('"', '\"') + '"' }) -join ' '
    $start.WorkingDirectory = $workspace; $start.UseShellExecute = $false; $start.CreateNoWindow = $true
    $start.RedirectStandardOutput = $true; $start.RedirectStandardError = $true
    $process = [Diagnostics.Process]::new(); $process.StartInfo = $start
    $started = [DateTime]::UtcNow
    try {
        if (-not $process.Start()) { throw "Cargo non avviato: $Phase" }
        $stdout = $process.StandardOutput.ReadToEndAsync(); $stderr = $process.StandardError.ReadToEndAsync()
        $process.WaitForExit()
        $output = $stdout.GetAwaiter().GetResult() + $stderr.GetAwaiter().GetResult()
        $log = Join-Path $qaDirectory ($Phase.Replace(':', '-') + '.log')
        [IO.File]::WriteAllText($log, $output, [Text.UTF8Encoding]::new($false))
        if ($output.Length) { Write-Host $output }
        $checks.Add([pscustomobject]@{ phase = $Phase; exit_code = $process.ExitCode; start = $started.ToString('o'); end = [DateTime]::UtcNow.ToString('o'); command = @('cargo', "+$toolchain") + $Arguments; log = $log })
        if ($process.ExitCode -ne 0) { throw "Cargo $Phase fallito. Latest non pubblicato." }
    } finally { $process.Dispose() }
}

Push-Location -LiteralPath $workspace
try {
    $inputDigest = Get-BuildInputDigest
    $cargoDirectory = Join-Path $env:USERPROFILE '.cargo\bin'
    $env:Path = $cargoDirectory + ';' + $env:Path
    $cacheDirectory = Join-Path $workspace '.cache'
    New-Item -ItemType Directory -Force -Path $cacheDirectory | Out-Null
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        if (-not $Bootstrap) { throw 'Rust assente. Rieseguire con -Bootstrap oppure installare Rust da https://rust-lang.org/tools/install/.' }
        $installer = Join-Path $cacheDirectory 'rustup-init.exe'
        Invoke-WebRequest -Uri 'https://win.rustup.rs/x86_64' -OutFile $installer
        & $installer -y --no-modify-path --profile minimal --default-toolchain stable-x86_64-pc-windows-gnu
        if ($LASTEXITCODE -ne 0) { throw 'Installazione Rust fallita.' }
    }
    $toolchain = 'stable-x86_64-pc-windows-gnu'
    & rustup run $toolchain rustc --version
    if ($LASTEXITCODE -ne 0) {
        if (-not $Bootstrap) { throw 'Toolchain GNU assente. Usare -Bootstrap. È anche possibile compilare manualmente con Rust MSVC e Windows SDK.' }
        & rustup toolchain install $toolchain --profile minimal
        if ($LASTEXITCODE -ne 0) { throw 'Installazione toolchain GNU fallita.' }
    }
    $toolsDirectory = Join-Path $cacheDirectory 'build-tools'
    $dlltool = Join-Path $toolsDirectory 'dlltool.exe'
    $resourceCompiler = Join-Path $toolsDirectory 'llvm-rc.exe'
    $resourceConverter = Join-Path $toolsDirectory 'llvm-cvtres.exe'
    if (-not ((Test-Path -LiteralPath $dlltool) -and (Test-Path -LiteralPath $resourceCompiler) -and (Test-Path -LiteralPath $resourceConverter))) {
        if (-not $Bootstrap) { throw 'Strumenti LLVM assenti. Rieseguire con -Bootstrap per scaricare LLVM-MinGW verificato.' }
        $archivePath = Join-Path $cacheDirectory 'llvm-mingw.zip'
        $archiveUri = 'https://github.com/mstorsjo/llvm-mingw/releases/download/20261104/llvm-mingw-20261104-ucrt-x86_64.zip'
        $expectedHash = '552191B5754C49A5A20723276A6FC56541EA1922C4C50B7B669022333FC1B40F'
        if (-not (Test-Path -LiteralPath $archivePath)) { Invoke-WebRequest -Uri $archiveUri -OutFile $archivePath }
        if ((Get-FileHash -Algorithm SHA256 -LiteralPath $archivePath).Hash -ne $expectedHash) {
            throw 'SHA256 LLVM-MinGW non valido. Nessun file estratto è stato eseguito.'
        }
        New-Item -ItemType Directory -Force -Path $toolsDirectory | Out-Null
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        $archive = [System.IO.Compression.ZipFile]::OpenRead($archivePath)
        try {
            foreach ($entry in $archive.Entries) {
                if ($entry.FullName -match '^llvm-mingw-[^/]+/bin/(llvm-(dlltool|rc|cvtres)\.exe|[^/]+\.dll)$') {
                    [System.IO.Compression.ZipFileExtensions]::ExtractToFile($entry, (Join-Path $toolsDirectory $entry.Name), $true)
                }
            }
        } finally { $archive.Dispose() }
        Copy-Item -LiteralPath (Join-Path $toolsDirectory 'llvm-dlltool.exe') -Destination $dlltool -Force
    }
    $env:Path = $toolsDirectory + ';' + $env:Path
    $env:RUSTFLAGS = '-C linker=rust-lld -C linker-flavor=ld.lld'
    if ($Test) {
        & rustup component add --toolchain $toolchain rustfmt clippy
        if ($LASTEXITCODE -ne 0) { throw 'Componenti di controllo Rust non disponibili.' }
        Invoke-CheckedCargo 'format' @('fmt', '--', '--check')
        Invoke-CheckedCargo 'check' @('check', '--locked', '--all-targets')
        # Win32/GDI tests share process and desktop state; run every case without overlap.
        Invoke-CheckedCargo 'tests' @('test', '--locked', '--features', 'test-sources', '--', '--test-threads=1')
        Invoke-CheckedCargo 'clippy' @('clippy', '--locked', '--all-targets', '--all-features', '--', '-D', 'warnings')
    }
    Invoke-CheckedCargo 'release' @('build', '--locked', '--release')
    $compiledUtc = [DateTime]::UtcNow.ToString('o')
    if ($Examples) {
        Invoke-CheckedCargo 'examples' @('build', '--locked', '--release', '--examples')
    }
    if ($Bench) {
        foreach ($benchmark in @('intelligence', 'intelligence_allocations', 'recording', 'sources', 'parser', 'gateway', 'storage')) {
            Invoke-CheckedCargo "benchmark:$benchmark" @('bench', '--locked', '--bench', $benchmark)
        }
        $checks.Add([pscustomobject]@{ phase = 'benchmark'; exit_code = 0; end = [DateTime]::UtcNow.ToString('o'); benchmarks = @('intelligence','intelligence_allocations','recording','sources','parser','gateway','storage') })
    }
    if ((Get-BuildInputDigest) -ne $inputDigest) { throw 'Input compilati cambiati durante la QA. Latest non pubblicato.' }
    $releaseDirectory = Join-Path $TargetDirectory 'release'
    $releaseExecutable = Join-Path $releaseDirectory 'f1-halo-telemetry.exe'
    if (-not (Test-Path -LiteralPath $releaseExecutable)) { throw "Eseguibile Release non trovato: $releaseExecutable" }
    $cli = Join-Path $releaseDirectory 'race-intelligence.exe'
    $identityJson = & $cli build-info
    if ($LASTEXITCODE -ne 0) { throw 'Identita build non disponibile. Latest non pubblicato.' }
    $identity = $identityJson | ConvertFrom-Json
    $binaries = [ordered]@{}
    foreach ($name in @('f1-halo-telemetry.exe','race-intelligence.exe','f1-telemetry-gateway.exe')) {
        $binary = Join-Path $releaseDirectory $name
        $binaries[$name] = [ordered]@{ path = $binary; sha256 = (Get-FileHash -LiteralPath $binary -Algorithm SHA256).Hash.ToLowerInvariant(); bytes = (Get-Item -LiteralPath $binary).Length }
    }
    $validated = $Test -and $Bench
    $receipt = [ordered]@{
        schema_version = 1; kind = 'f1_candidate_validation'; status = if ($validated) { 'passed' } else { 'built_not_validated' }
        purpose = $Purpose; compiled_utc = $compiledUtc; identity = $identity; binaries = $binaries
        checks = @($checks.ToArray()); source_content_sha256 = $inputDigest
    }
    $receiptPath = Join-Path $releaseDirectory 'f1-halo-telemetry.validation.json'
    [IO.File]::WriteAllText($receiptPath, ($receipt | ConvertTo-Json -Depth 32), [Text.UTF8Encoding]::new($false))
    $buildResult = [ordered]@{ status = $receipt.status; executable = $releaseExecutable; validation_receipt = $receiptPath; target_directory = $TargetDirectory; publication_requested = [bool]$PublishLatest }
    $buildResultPath = Join-Path $qaDirectory 'build-result.json'
    [IO.File]::WriteAllText($buildResultPath, ($buildResult | ConvertTo-Json -Depth 8), [Text.UTF8Encoding]::new($false))
    if (-not [string]::IsNullOrWhiteSpace($ResultPath)) {
        $ResultPath = [IO.Path]::GetFullPath($ResultPath)
        [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($ResultPath)) | Out-Null
        [IO.File]::WriteAllText($ResultPath, ($buildResult | ConvertTo-Json -Depth 8), [Text.UTF8Encoding]::new($false))
    }
    if ($validated) {
        Import-Module (Join-Path $PSScriptRoot 'BuildPublication.psm1') -Force
        $publication = @{ RepositoryRoot = $workspace; Executable = $releaseExecutable; ValidationReceipt = $receiptPath; Purpose = $Purpose; RegisterOnly = (-not $PublishLatest) }
        if ($PSBoundParameters.ContainsKey('WorkingDirectory')) { $publication.WorkingDirectory = $WorkingDirectory }
        if ($PSBoundParameters.ContainsKey('ConfigPath')) { $publication.ConfigPath = $ConfigPath }
        $record = Publish-F1Build @publication
        Write-Host "Build registrata: $($record.build_id). Latest aggiornato: $PublishLatest"
    }
    Write-Output $releaseExecutable
} catch {
    [IO.File]::WriteAllText((Join-Path $qaDirectory 'build-failed.json'), (@{ status = 'failed'; error = $_.Exception.Message; utc = [DateTime]::UtcNow.ToString('o'); latest_not_selected_by_build = $true } | ConvertTo-Json), [Text.UTF8Encoding]::new($false))
    throw
} finally {
    $env:Path = $previousPath
    $env:RUSTFLAGS = $previousFlags
    $env:CARGO_TARGET_DIR = $previousTarget
    Pop-Location
}
