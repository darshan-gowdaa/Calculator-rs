#Requires -Version 5.1
<# .SYNOPSIS
Regenerates the README screenshots in docs/images from the release build with
demo data. Saved history and settings are not read or changed.
#>
[CmdletBinding()]
param([string]$Executable = 'target/release/calculator-rs.exe', [string]$OutputDirectory = 'docs/images')
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$repoRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$exe = [IO.Path]::GetFullPath((Join-Path $repoRoot $Executable))
if (-not (Test-Path -LiteralPath $exe)) { throw "Build first: cargo build --release --locked ($exe not found)" }
$images = [IO.Path]::GetFullPath((Join-Path $repoRoot $OutputDirectory))
New-Item -ItemType Directory -Path $images -Force | Out-Null
$shots = [ordered]@{
    'calculator-dark.png'          = @('--expanded')
    'calculator-light.png'         = @('--expanded', '--light')
    'calculator-compact.png'       = @('--compact')
    'calculator-high-contrast.png' = @('--compact', '--high-contrast')
    'welcome-dark.png'             = @('--welcome', '--compact')
    'welcome-light.png'            = @('--welcome', '--compact', '--light')
    'converter.png'                = @('--converter')
    'programmer.png'               = @('--programmer')
    'graph-light.png'              = @('--graph', '--light')
    'formulas-dark.png'            = @('--formulas')
    'notes-dark.png'               = @('--notes')
    'dates-dark.png'               = @('--dates')
    'currency-light.png'           = @('--currency', '--light')
    'settings-dark.png'            = @('--settings')
    'settings-light.png'           = @('--settings', '--light')
}
foreach ($name in $shots.Keys) {
    $out = Join-Path $images $name
    $arguments = @('--screenshot', ('"' + $out + '"'), '--demo') + $shots[$name]
    $process = Start-Process -FilePath $exe -ArgumentList $arguments -PassThru
    if (-not $process.WaitForExit(30000)) { $process.Kill(); throw "Timed out: $name" }
    if ($process.ExitCode -ne 0) { throw "calculator-rs screenshot failed ($($process.ExitCode)): $name" }
    if (-not (Test-Path -LiteralPath $out)) { throw "No screenshot written: $name" }
    Write-Host "Wrote $out"
}
