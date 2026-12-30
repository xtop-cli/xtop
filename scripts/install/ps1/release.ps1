function Resolve-ReleaseVersion {
    param([string]$Version)

    # Resolve the release version (latest when not pinned).
    if (-not $Version) {
        Write-Step "Resolving the latest release..."
        try {
            $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ "User-Agent" = $UserAgent } -TimeoutSec 30
            $Version = $release.tag_name -replace '^v', ''
        } catch {
            Fail "Cannot reach GitHub: $($_.Exception.Message)"
        }
    }
    if (-not $Version) {
        Fail "Could not determine the release version."
    }
    return $Version
}

function Resolve-BinDir {
    param([string]$BinDir)

    # Default install directory: a per-user location, never Program Files.
    if (-not $BinDir) {
        if ($env:LOCALAPPDATA) {
            $BinDir = Join-Path $env:LOCALAPPDATA "Programs\$Project\bin"
        } elseif ($env:USERPROFILE) {
            $BinDir = Join-Path $env:USERPROFILE ".local\bin"
        } else {
            Fail "Cannot determine an install directory; pass -BinDir."
        }
    }
    return $BinDir
}
