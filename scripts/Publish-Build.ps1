[CmdletBinding(DefaultParameterSetName = 'Publish')]
param(
    [Parameter(Mandatory, Position = 0, ParameterSetName = 'Publish')][string]$Executable,
    [Parameter(ParameterSetName = 'Publish')][string]$ValidationReceipt,
    [Parameter(ParameterSetName = 'Publish')][string]$Purpose,
    [Parameter(ParameterSetName = 'Publish')][string]$WorkingDirectory,
    [Parameter(ParameterSetName = 'Publish')][string]$ConfigPath,
    [Parameter(ParameterSetName = 'Publish')][switch]$UseDefaultConfig,
    [Parameter(ParameterSetName = 'Publish')][switch]$RegisterOnly,
    [Parameter(Mandatory, ParameterSetName = 'Rollback')][switch]$Rollback,
    [Parameter(Mandatory, ParameterSetName = 'Restore')][string]$RestorePublicationId,
    [Parameter(Mandatory, ParameterSetName = 'List')][switch]$List,
    [Parameter(Mandatory, ParameterSetName = 'Status')][switch]$Status
)

$ErrorActionPreference = 'Stop'
try {
    Import-Module (Join-Path $PSScriptRoot 'BuildPublication.psm1') -Force
    $workspace = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
    switch ($PSCmdlet.ParameterSetName) {
        'Publish' {
            $parameters = @{ RepositoryRoot = $workspace; Executable = $Executable }
            foreach ($name in @('ValidationReceipt','Purpose','WorkingDirectory','ConfigPath','UseDefaultConfig','RegisterOnly')) {
                if ($PSBoundParameters.ContainsKey($name)) { $parameters[$name] = $PSBoundParameters[$name] }
            }
            $record = Publish-F1Build @parameters
            if ($RegisterOnly) { Write-Output "Registrata: $($record.build_id). Latest invariato." }
            else { Write-Output "Latest: $($record.build_id)" }
            Write-Output "EXE: $($record.executable)"
            Write-Output "SHA-256: $($record.sha256)"
        }
        'Rollback' { $record = Restore-F1Build -RepositoryRoot $workspace; Write-Output "Latest ripristinato: $($record.build_id)" }
        'Restore' { $record = Restore-F1Build -RepositoryRoot $workspace -PublicationId $RestorePublicationId; Write-Output "Latest ripristinato: $($record.build_id)" }
        'Status' { Get-F1PublicationState -RepositoryRoot $workspace | ConvertTo-Json -Depth 64 }
        'List' {
            $state = Get-F1PublicationState -RepositoryRoot $workspace
            $state.registry.publications | Select-Object publication_id, build_id, application_version, purpose, compiled_utc,
                @{ Name = 'latest'; Expression = { $_.publication_id -eq $state.registry.current_publication_id } }, executable | Format-List
        }
    }
    exit 0
} catch {
    Write-Error -ErrorRecord $_ -ErrorAction Continue
    exit 1
}
