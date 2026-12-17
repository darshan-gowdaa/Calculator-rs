#Requires -Version 5.1
[CmdletBinding()]
param([string]$OutputDirectory = '', [string]$Binary = '', [string]$InstallerCompiler = '', [switch]$SkipSetup, [switch]$UseInnoSetup)
$ErrorActionPreference = 'Stop'
$repoRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
if (-not $OutputDirectory) { $OutputDirectory = Join-Path $repoRoot 'dist' }
if (-not $Binary) { $Binary = Join-Path $repoRoot 'target\release\calculator-rs.exe' }
$OutputDirectory = [IO.Path]::GetFullPath($OutputDirectory)
$Binary = [IO.Path]::GetFullPath($Binary)

if (-not $UseInnoSetup) {
    $pkgArgs = @('run', '--release', '--manifest-path', (Join-Path $repoRoot 'tools\packager\Cargo.toml'), '--', '--output', $OutputDirectory, '--binary', $Binary)
    if ($SkipSetup) { $pkgArgs += '--skip-setup' }
    & cargo @pkgArgs
    if ($LASTEXITCODE) { throw "Rust packager failed ($LASTEXITCODE)." }
    exit 0
}

$cargo = Get-Content -LiteralPath (Join-Path $repoRoot 'Cargo.toml') -Raw
$version = [regex]::Match($cargo, '(?m)^version\s*=\s*"([0-9]+\.[0-9]+\.[0-9]+)"').Groups[1].Value
if (-not $version) { throw 'Could not determine the package version.' }
if (-not (Test-Path -LiteralPath $Binary)) { throw 'Build first: cargo build --release --locked' }
if ((Get-Item -LiteralPath $Binary).Length -gt 64MB) { throw 'The executable exceeds the self-update size limit.' }
$bytes = [IO.File]::ReadAllBytes($Binary)
$machine = [BitConverter]::ToUInt16($bytes, [BitConverter]::ToInt32($bytes, 0x3C) + 4)
$architecture = switch ($machine) { 0x8664 { 'x86_64' } 0xAA64 { 'aarch64' } default { throw ('Unsupported executable machine 0x{0:X4}.' -f $machine) } }
New-Item -ItemType Directory -Path $OutputDirectory -Force | Out-Null
$asset = Join-Path $OutputDirectory "calculator-rs-windows-$architecture.exe"
Copy-Item -LiteralPath $Binary -Destination $asset -Force
foreach ($name in @('README.md', 'LICENSE', 'CHANGELOG.md')) { Copy-Item -LiteralPath (Join-Path $repoRoot $name) -Destination (Join-Path $OutputDirectory $name) -Force }
$licensesDest = Join-Path $OutputDirectory 'licenses'
if (Test-Path -LiteralPath $licensesDest) { Remove-Item -LiteralPath $licensesDest -Recurse -Force }
Copy-Item -LiteralPath (Join-Path $repoRoot 'licenses') -Destination $licensesDest -Recurse -Force
$zip = Join-Path $OutputDirectory "calculator-rs-v$version-windows-$architecture.zip"
Compress-Archive -LiteralPath $asset,(Join-Path $OutputDirectory 'README.md'),(Join-Path $OutputDirectory 'LICENSE'),$licensesDest,(Join-Path $OutputDirectory 'CHANGELOG.md') -DestinationPath $zip -Force
$files = @($asset, $zip)
if (-not $SkipSetup) {
    if (-not $InstallerCompiler) { $InstallerCompiler = & (Join-Path $PSScriptRoot 'setup-compiler.ps1') }
    & $InstallerCompiler '/Qp' "/O$OutputDirectory" "/DAppVersion=$version" "/DTargetArch=$architecture" "/DAppBinary=$asset" (Join-Path $repoRoot 'installer/windows.iss')
    if ($LASTEXITCODE) { throw "Inno Setup failed ($LASTEXITCODE)." }
    $files += Join-Path $OutputDirectory "calculator-rs-v$version-windows-$architecture-setup.exe"
}
$lines = foreach ($file in $files) { '{0}  {1}' -f (Microsoft.PowerShell.Utility\Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant(),[IO.Path]::GetFileName($file) }
[IO.File]::WriteAllText((Join-Path $OutputDirectory 'SHA256SUMS'), (($lines -join "`n") + "`n"), (New-Object Text.UTF8Encoding($false)))
Write-Host "Packaged calculator-rs v$version for Windows $architecture in $OutputDirectory"
