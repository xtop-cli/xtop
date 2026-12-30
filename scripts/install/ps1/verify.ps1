function Get-VerifiedArchive {
    param(
        [string]$Asset,
        [string]$AssetUrl,
        [string]$SumsUrl,
        [string]$TempDir,
        [switch]$NoChecksum
    )

    $archivePath = Join-Path $TempDir $Asset

    Write-Step "Downloading $Asset..."
    try {
        Invoke-WebRequest -Uri $AssetUrl -OutFile $archivePath -Headers @{ "User-Agent" = $UserAgent } -UseBasicParsing -TimeoutSec 300
    } catch {
        Fail "Download failed: $($_.Exception.Message)"
    }

    if (-not $NoChecksum) {
        Write-Step "Verifying SHA256..."
        $sumsPath = Join-Path $TempDir "SHA256SUMS"
        try {
            Invoke-WebRequest -Uri $SumsUrl -OutFile $sumsPath -Headers @{ "User-Agent" = $UserAgent } -UseBasicParsing -TimeoutSec 30
        } catch {
            Fail "Cannot download SHA256SUMS: $($_.Exception.Message)"
        }

        $expected = $null
        foreach ($line in Get-Content $sumsPath) {
            if ($line -match [regex]::Escape($Asset)) {
                $expected = ($line -split '\s+')[0]
                break
            }
        }
        if (-not $expected) {
            Fail "SHA256SUMS does not list $Asset; refusing to install an unverified binary."
        }

        $actual = (Get-FileHash -Algorithm SHA256 -Path $archivePath).Hash.ToLower()
        if ($actual -ne $expected.ToLower()) {
            Fail "Checksum mismatch for $Asset (expected $expected, got $actual)."
        }
        Write-Ok "Checksum verified."
    } else {
        Write-Warn "Skipping checksum verification (-NoChecksum)."
    }

    return $archivePath
}
