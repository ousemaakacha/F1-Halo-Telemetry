[CmdletBinding()]
param(
    [string]$SwoftyRoot = (Join-Path $PSScriptRoot '..\.cache\swofty-reference'),
    [string]$Compiler = 'clang',
    [switch]$Fixtures
)
$ErrorActionPreference = 'Stop'
$workspace = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$sdkInclude = Join-Path (Resolve-Path -LiteralPath $SwoftyRoot).Path 'packages\sdk\include'
if (-not (Test-Path -LiteralPath (Join-Path $sdkInclude 'swofty_api.h'))) { throw 'SDK pubblico Swofty non trovato.' }
$sourceDirectory = Join-Path $workspace 'addons\swofty-telemetry'
$packageDirectory = Join-Path $workspace '.cache\swofty-addon\package'
$nativeDirectory = Join-Path $packageDirectory 'native'
New-Item -ItemType Directory -Force -Path $nativeDirectory | Out-Null
& $Compiler -std=c11 -O2 -Wall -Wextra -Werror -I $sdkInclude -shared (Join-Path $sourceDirectory 'bridge.c') -o (Join-Path $nativeDirectory 'telemetry_bridge.dll')
if ($LASTEXITCODE -ne 0) { throw 'Build addon o verifica ABI fallita.' }
Copy-Item -LiteralPath (Join-Path $sourceDirectory 'swofty.json') -Destination $packageDirectory -Force
Copy-Item -LiteralPath (Join-Path $sourceDirectory 'README.md') -Destination $packageDirectory -Force
Copy-Item -LiteralPath (Join-Path $workspace 'LICENSE') -Destination $packageDirectory -Force
Copy-Item -LiteralPath (Join-Path $SwoftyRoot 'packages\sdk\LICENSE') -Destination (Join-Path $packageDirectory 'SWOFTY-SDK-LICENSE') -Force
if ($Fixtures) {
    $fixtureDirectory = Join-Path $workspace 'tests\fixtures'
    New-Item -ItemType Directory -Force -Path $fixtureDirectory | Out-Null
    $fixtureExe = Join-Path $workspace '.cache\swofty-addon\abi-fixture.exe'
    & $Compiler -std=c11 -O2 -Wall -Wextra -Werror -I $sdkInclude (Join-Path $sourceDirectory 'abi_fixture.c') -o $fixtureExe
    if ($LASTEXITCODE -ne 0) { throw 'Build fixture ABI fallita.' }
    & $fixtureExe (Join-Path $fixtureDirectory 'swofty-v2.bin') (Join-Path $fixtureDirectory 'swofty-live-v1.bin')
    if ($LASTEXITCODE -ne 0) { throw 'Generazione fixture fallita.' }
}
$archivePath = Join-Path $workspace '.cache\swofty-addon\f1-halo-telemetry.swoftyaddon'
$zipPath = Join-Path $workspace '.cache\swofty-addon\f1-halo-telemetry.zip'
Compress-Archive -Path (Join-Path $packageDirectory '*') -DestinationPath $zipPath -Force
Copy-Item -LiteralPath $zipPath -Destination $archivePath -Force
Write-Output $archivePath
