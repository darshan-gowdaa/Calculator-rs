#Requires -Version 5.1
<# .SYNOPSIS
Installs calculator-rs on Windows from a GitHub Release or verified offline
release directory, verifying SHA-256 checksums and `--version` output before
updating the target binary.
#>
[CmdletBinding()]
param(
    [string]$Version = '',
    [string]$FromDirectory = '',
    [string]$InstallDir = '',
    [switch]$NoPath,
    [switch]$NoShortcut
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

function Merge-calculator-rsPath([string]$Existing, [string]$Entry) {
    $norm = {
        param([string]$Value)
        ($Value.Trim().TrimEnd('\') -replace '_', '-').ToLowerInvariant()
    }
    $targetNorm = & $norm $Entry
    $items = @()
    $present = $false
    foreach ($part in ($Existing -split ';')) {
        if ([string]::IsNullOrWhiteSpace($part)) { continue }
        $trimmed = $part.Trim()
        if ((& $norm $trimmed) -ceq $targetNorm) { $present = $true }
        $items += $trimmed
    }
    if (-not $present -and -not [string]::IsNullOrWhiteSpace($Entry)) {
        $items += $Entry.Trim().TrimEnd('\')
    }
    return ($items -join ';')
}

$arch = if ([Runtime.InteropServices.RuntimeInformation]::OSArchitecture -eq [Runtime.InteropServices.Architecture]::Arm64) {
    'aarch64'
} else {
    'x86_64'
}
$asset = "calculator-rs-windows-$arch.exe"

if (-not $InstallDir) {
    $InstallDir = Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) 'Programs\calculator-rs'
}
$InstallDir = [IO.Path]::GetFullPath($InstallDir).TrimEnd('\')
$binDir = Join-Path $InstallDir 'bin'
$target = Join-Path $binDir 'calculator-rs.exe'

if ($FromDirectory) {
    if (-not $Version) { throw 'Offline installs require -Version.' }
    $sourceDir = [IO.Path]::GetFullPath($FromDirectory)
    $manifestPath = Join-Path $sourceDir 'SHA256SUMS'
    $binarySource = Join-Path $sourceDir $asset
    $uninstallSource = Join-Path $sourceDir 'uninstall.ps1'
    if (-not (Test-Path -LiteralPath $uninstallSource -PathType Leaf)) {
        $fallback = Join-Path $PSScriptRoot 'uninstall.ps1'
        if (Test-Path -LiteralPath $fallback -PathType Leaf) { $uninstallSource = $fallback }
    }
    if (-not (Test-Path -LiteralPath $manifestPath -PathType Leaf)) { throw 'Missing SHA256SUMS in source directory.' }
    if (-not (Test-Path -LiteralPath $binarySource -PathType Leaf)) { throw "Missing $asset in source directory." }
    $manifest = Get-Content -LiteralPath $manifestPath -Raw
} else {
    $repo = 'darshan-gowdaa/Calculator-rs'
    if (-not $Version) {
        $latest = Invoke-RestMethod -Uri "https://api.github.com/repos/$repo/releases/latest" -Headers @{ 'User-Agent' = 'calculator-rs-installer' }
        $Version = ($latest.tag_name -replace '^v', '')
    }
    if ($Version -cnotmatch '^[0-9]+\.[0-9]+\.[0-9]+$') { throw 'Invalid version format.' }
    $baseUrl = "https://github.com/$repo/releases/download/v$Version"
    $temp = Join-Path ([IO.Path]::GetTempPath()) ('calculator-rs-dl-' + [guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $temp -Force | Out-Null
    try {
        $manifestPath = Join-Path $temp 'SHA256SUMS'
        $binarySource = Join-Path $temp $asset
        $uninstallSource = Join-Path $temp 'uninstall.ps1'
        Invoke-WebRequest -Uri "$baseUrl/SHA256SUMS" -OutFile $manifestPath -UseBasicParsing
        Invoke-WebRequest -Uri "$baseUrl/$asset" -OutFile $binarySource -UseBasicParsing
        try {
            Invoke-WebRequest -Uri "$baseUrl/uninstall.ps1" -OutFile $uninstallSource -UseBasicParsing
        } catch {
            $fallback = Join-Path $PSScriptRoot 'uninstall.ps1'
            if (Test-Path -LiteralPath $fallback -PathType Leaf) { Copy-Item -LiteralPath $fallback -Destination $uninstallSource -Force }
        }
        $manifest = Get-Content -LiteralPath $manifestPath -Raw
    } finally {
        # Cleaned up after verification below if created in temp
    }
}

try {
    $entries = @()
    foreach ($rawLine in ($manifest -split '\r?\n')) {
        $line = $rawLine.Trim()
        if (-not $line) { continue }
        if ($line -match '^([0-9a-fA-F]{64})\s+\*?(.+)$' -and $Matches[2] -ceq $asset) {
            $entries += $Matches[1].ToLowerInvariant()
        }
    }
    if ($entries.Count -ne 1) {
        throw "SHA256SUMS must contain exactly one checksum entry for $asset."
    }
    $actualHash = (Get-FileHash -LiteralPath $binarySource -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actualHash -cne $entries[0]) {
        throw "SHA-256 verification failed for $asset."
    }

    New-Item -ItemType Directory -Path $binDir -Force | Out-Null
    $staged = Join-Path $binDir ("calculator-rs.staging-{0}.exe" -f [guid]::NewGuid().ToString('N'))
    Copy-Item -LiteralPath $binarySource -Destination $staged -Force
    try {
        $probed = (& $staged --version | Out-String).Trim()
        if ($probed -cne "calculator-rs $Version") {
            throw "Installed executable version does not match requested v$Version (got '$probed')."
        }
        Move-Item -LiteralPath $staged -Destination $target -Force
    } finally {
        if (Test-Path -LiteralPath $staged) { Remove-Item -LiteralPath $staged -Force -ErrorAction SilentlyContinue }
    }

    if (Test-Path -LiteralPath $uninstallSource -PathType Leaf) {
        Copy-Item -LiteralPath $uninstallSource -Destination (Join-Path $InstallDir 'uninstall.ps1') -Force
    }
    $marker = @{
        product = 'calculator-rs'
        version = $Version
        installDir = $InstallDir
    } | ConvertTo-Json -Depth 2
    [IO.File]::WriteAllText((Join-Path $InstallDir 'install.json'), $marker, (New-Object Text.UTF8Encoding($false)))

    if (-not $NoPath) {
        $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
        $updatedUser = Merge-calculator-rsPath $userPath $binDir
        if ($updatedUser -cne $userPath) {
            [Environment]::SetEnvironmentVariable('Path', $updatedUser, 'User')
        }
        $env:Path = Merge-calculator-rsPath $env:Path $binDir
    }
    if (-not $NoShortcut) {
        $shortcutPath = Join-Path ([Environment]::GetFolderPath('Programs')) 'calculator-rs.lnk'
        $shell = New-Object -ComObject WScript.Shell
        $shortcut = $shell.CreateShortcut($shortcutPath)
        $shortcut.TargetPath = $target
        $shortcut.WorkingDirectory = $binDir
        $shortcut.IconLocation = "$target,0"
        $shortcut.Save()
    }
    Write-Host "Installed calculator-rs v$Version to $InstallDir"
} finally {
    if (-not $FromDirectory -and $binarySource) {
        $dlDir = Split-Path -Parent $binarySource
        if (Test-Path -LiteralPath $dlDir) { Remove-Item -LiteralPath $dlDir -Recurse -Force -ErrorAction SilentlyContinue }
    }
}
