$ErrorActionPreference = "Stop"
$Repo = "xtop-cli/xtop"
$Project = "xtop"
$Target = "x86_64-pc-windows-msvc"
$UserAgent = "xtop-installer"

function Write-Step($Message) { Write-Host "[$Project] $Message" -ForegroundColor Cyan }
function Write-Ok($Message)   { Write-Host "[$Project] $Message" -ForegroundColor Green }
function Write-Warn($Message) { Write-Host "[$Project] $Message" -ForegroundColor Yellow }
function Fail($Message) {
    Write-Host "[$Project] error: $Message" -ForegroundColor Red
    exit 1
}

# Windows PowerShell 5.1 defaults to older TLS versions; GitHub needs 1.2.
if ($PSVersionTable.PSVersion.Major -lt 6) {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
}
