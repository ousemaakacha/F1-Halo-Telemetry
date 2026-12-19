[CmdletBinding()]
param([switch]$SkipBuild, [string]$Executable)

$ErrorActionPreference = 'Stop'
$workspace = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
if (-not $SkipBuild) {
    $buildResult = Join-Path $workspace ('.cache\package-build-' + [guid]::NewGuid().ToString('N') + '.json')
    & (Join-Path $PSScriptRoot 'Build.ps1') -Test -Bench -Purpose 'release packaging' -ResultPath $buildResult
    $Executable = (Get-Content -LiteralPath $buildResult -Raw | ConvertFrom-Json).executable
} elseif ([string]::IsNullOrWhiteSpace($Executable)) { throw '-SkipBuild richiede -Executable: nessuna selezione implicita di un vecchio target.' }
$releaseDirectory = Split-Path -Path (Resolve-Path -LiteralPath $Executable).Path -Parent
$destination = Join-Path $workspace 'dist\F1-Halo-Telemetry'
New-Item -ItemType Directory -Force -Path $destination | Out-Null
Copy-Item -LiteralPath (Join-Path $releaseDirectory 'f1-halo-telemetry.exe') -Destination $destination -Force
Copy-Item -LiteralPath (Join-Path $releaseDirectory 'race-intelligence.exe') -Destination $destination -Force
Copy-Item -LiteralPath (Join-Path $releaseDirectory 'f1-telemetry-gateway.exe') -Destination $destination -Force
Copy-Item -LiteralPath (Join-Path $workspace 'README.md') -Destination $destination -Force
Copy-Item -LiteralPath (Join-Path $workspace 'LICENSE') -Destination $destination -Force
Copy-Item -LiteralPath (Join-Path $workspace 'Avvia-registrazione.cmd') -Destination $destination -Force
Copy-Item -LiteralPath (Join-Path $workspace 'Esporta-sessione.cmd') -Destination $destination -Force
$scripts = Join-Path $destination 'scripts'
New-Item -ItemType Directory -Force -Path $scripts | Out-Null
Copy-Item -LiteralPath (Join-Path $workspace 'scripts\Export-RieSession.ps1') -Destination $scripts -Force
$validation = Join-Path $destination 'validation'
New-Item -ItemType Directory -Force -Path $validation | Out-Null
Copy-Item -LiteralPath (Join-Path $workspace 'validation\recording-pilot-v2.json') -Destination $validation -Force
Copy-Item -LiteralPath (Join-Path $workspace 'Avvia-gateway.cmd') -Destination $destination -Force
Copy-Item -LiteralPath (Join-Path $workspace 'gateway.json') -Destination $destination -Force
$docs = Join-Path $destination 'docs'
New-Item -ItemType Directory -Force -Path $docs | Out-Null
Get-ChildItem -LiteralPath (Join-Path $workspace 'docs') -File | ForEach-Object {
    Copy-Item -LiteralPath $_.FullName -Destination $docs -Force
}
$binaryHashes = @('f1-halo-telemetry.exe', 'race-intelligence.exe', 'f1-telemetry-gateway.exe') | ForEach-Object {
    $hash = (Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $destination $_)).Hash
    "$hash  $_"
}
if (Test-Path -LiteralPath (Join-Path $workspace 'artifacts')) {
    $reports = Join-Path $destination 'artifacts'
    New-Item -ItemType Directory -Force -Path $reports | Out-Null
    Get-ChildItem -LiteralPath (Join-Path $workspace 'artifacts') -File | Where-Object { $_.Extension -in @('.json', '.csv') } | ForEach-Object {
        Copy-Item -LiteralPath $_.FullName -Destination $reports -Force
    }
}
$binaryHashes | Set-Content -LiteralPath (Join-Path $destination 'SHA256.txt') -Encoding ascii
$archive = Join-Path $workspace 'dist\F1-Halo-Telemetry.zip'
Compress-Archive -LiteralPath $destination -DestinationPath $archive -Force
$sourcePaths = @('AGENTS.md', 'Avvia-registrazione.cmd', 'Esporta-sessione.cmd', 'Avvia-gateway.cmd', 'gateway.json', 'Cargo.toml', 'Cargo.lock', 'build.rs', '.gitignore', 'LICENSE', 'README.md', 'assets', 'src', 'tests', 'benches', 'examples', 'scripts', 'docs', 'validation', 'artifacts') | ForEach-Object { Join-Path $workspace $_ }
$sourceArchive = Join-Path $workspace 'dist\F1-Halo-Telemetry-source.zip'
Compress-Archive -LiteralPath $sourcePaths -DestinationPath $sourceArchive -Force
Add-Type -AssemblyName System.IO.Compression.FileSystem
$sourceZip = [System.IO.Compression.ZipFile]::Open($sourceArchive, [System.IO.Compression.ZipArchiveMode]::Update)
try {
    # Local telemetry captures do not belong in a distributable source archive.
    foreach ($entry in @($sourceZip.Entries | Where-Object { $_.FullName.EndsWith('.f1rie', [System.StringComparison]::OrdinalIgnoreCase) })) {
        $entry.Delete()
    }
} finally { $sourceZip.Dispose() }
Write-Output $archive
Write-Output $sourceArchive
