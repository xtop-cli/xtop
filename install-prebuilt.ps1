# xtop prebuilt installer for Windows
#
# Downloads the precompiled Windows binary from GitHub Releases, verifies its
# SHA256 checksum and installs it in a per-user directory.
#
# Usage:
#   irm https://raw.githubusercontent.com/xtop-cli/xtop/main/install-prebuilt.ps1 | iex
#   .\install-prebuilt.ps1 -Version 0.1.0 -BinDir C:\tools\bin
#   .\install-prebuilt.ps1 -NoChecksum -NoPath

param(
    [string]$Version = "",
    [string]$BinDir = "",
    [switch]$NoChecksum,
    [switch]$NoPath
)

$ErrorActionPreference = "Stop"
$HelperDir = ""
$LocalLib = ""
if ($PSScriptRoot) {
    $LocalLib = Join-Path $PSScriptRoot "scripts/install/ps1"
}
if ($LocalLib -and (Test-Path (Join-Path $LocalLib "common.ps1"))) {
    $Ps1Lib = $LocalLib
} else {
    $Ps1Lib = Join-Path ([System.IO.Path]::GetTempPath()) ("xtop-install-" + [guid]::NewGuid().ToString("N"))
    New-Item -ItemType Directory -Path $Ps1Lib | Out-Null
    $HelperDir = $Ps1Lib
    try {
        foreach ($name in @("common.ps1", "release.ps1", "verify.ps1", "install.ps1")) {
            Invoke-WebRequest -Uri "https://raw.githubusercontent.com/xtop-cli/xtop/main/scripts/install/ps1/$name" -OutFile (Join-Path $Ps1Lib $name) -UseBasicParsing -TimeoutSec 30
        }
    } catch {
        Remove-Item -Path $Ps1Lib -Recurse -Force -ErrorAction SilentlyContinue
        Write-Host "[xtop] error: cannot download installer helpers: $($_.Exception.Message)" -ForegroundColor Red
        exit 1
    }
}

. (Join-Path $Ps1Lib "common.ps1")
. (Join-Path $Ps1Lib "release.ps1")
. (Join-Path $Ps1Lib "verify.ps1")
. (Join-Path $Ps1Lib "install.ps1")

try {
    $Version = Resolve-ReleaseVersion -Version $Version
    $Asset = "$Project-$Version-$Target.zip"
    $BaseUrl = "https://github.com/$Repo/releases/download/v$Version"
    $AssetUrl = "$BaseUrl/$Asset"
    $SumsUrl = "$BaseUrl/SHA256SUMS"
    $BinDir = Resolve-BinDir -BinDir $BinDir

    $TempDir = Join-Path ([System.IO.Path]::GetTempPath()) ("$Project-" + [guid]::NewGuid().ToString("N"))
    New-Item -ItemType Directory -Path $TempDir | Out-Null

    try {
        $archivePath = Get-VerifiedArchive -Asset $Asset -AssetUrl $AssetUrl -SumsUrl $SumsUrl -TempDir $TempDir -NoChecksum:$NoChecksum
        Install-PrebuiltBinary -ArchivePath $archivePath -TempDir $TempDir -BinDir $BinDir -NoPath:$NoPath
    } finally {
        Remove-Item -Path $TempDir -Recurse -Force -ErrorAction SilentlyContinue
    }

    Write-Ok "Installation complete. Run '$Project' to start."
} finally {
    if ($HelperDir) {
        Remove-Item -Path $HelperDir -Recurse -Force -ErrorAction SilentlyContinue
    }
}
