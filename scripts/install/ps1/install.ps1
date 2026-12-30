function Install-PrebuiltBinary {
    param(
        [string]$ArchivePath,
        [string]$TempDir,
        [string]$BinDir,
        [switch]$NoPath
    )

    Write-Step "Extracting..."
    $stageDir = Join-Path $TempDir "stage"
    Expand-Archive -Path $ArchivePath -DestinationPath $stageDir -Force

    $binary = Get-ChildItem -Path $stageDir -Recurse -Filter "$Project.exe" | Select-Object -First 1
    if (-not $binary) {
        Fail "The archive does not contain $Project.exe."
    }

    New-Item -ItemType Directory -Path $BinDir -Force | Out-Null
    $installPath = Join-Path $BinDir "$Project.exe"
    # Stage next to the destination and move: a failed copy must never
    # truncate an existing installation.
    $tempPath = Join-Path $BinDir (".$Project.tmp-" + [guid]::NewGuid().ToString("N"))
    try {
        Copy-Item -Path $binary.FullName -Destination $tempPath -Force
        Move-Item -Path $tempPath -Destination $installPath -Force
    } catch {
        Remove-Item -Path $tempPath -Force -ErrorAction SilentlyContinue
        Fail "Could not install the binary: $($_.Exception.Message)"
    }
    Write-Ok "Installed binary: $installPath"

    if (-not $NoPath -and $env:OS -eq "Windows_NT") {
        $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
        if ($userPath -notlike "*$BinDir*") {
            [Environment]::SetEnvironmentVariable("Path", "$userPath;$BinDir", "User")
            Write-Ok "Added $BinDir to the user PATH (restart your terminal)."
        }
    }
}
