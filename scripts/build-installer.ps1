param(
    [switch]$SkipCargoBuild
)

$ErrorActionPreference = "Stop"

$RepoRoot = Split-Path -Parent $PSScriptRoot
$CargoToml = Join-Path $RepoRoot "Cargo.toml"
$VersionLine = Select-String -Path $CargoToml -Pattern '^\s*version\s*=\s*"([^"]+)"' | Select-Object -First 1
if (-not $VersionLine) {
    throw "Could not read version from Cargo.toml"
}
$Version = $VersionLine.Matches[0].Groups[1].Value

if (-not $SkipCargoBuild) {
    Write-Host "Building ImageViewer v$Version (release)..." -ForegroundColor Cyan
    Push-Location $RepoRoot
    try {
        cargo build --release
        if ($LASTEXITCODE -ne 0) {
            throw "cargo build --release failed with exit code $LASTEXITCODE"
        }
    } finally {
        Pop-Location
    }
}

$ExePath = Join-Path $RepoRoot "target\release\ImageViewer.exe"
if (-not (Test-Path $ExePath)) {
    throw "Release binary not found at $ExePath"
}

$IsccCandidates = @(
    (Get-Command iscc -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source -ErrorAction SilentlyContinue),
    (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 6\ISCC.exe"),
    "C:\Program Files (x86)\Inno Setup 6\ISCC.exe",
    "C:\Program Files\Inno Setup 6\ISCC.exe"
) | Where-Object { $_ -and (Test-Path $_) }

$Iscc = $IsccCandidates | Select-Object -First 1
if (-not $Iscc) {
    throw "Inno Setup 6 (ISCC.exe) not found. Install it with: winget install -e --id JRSoftware.InnoSetup"
}

$IconFile = Get-ChildItem (Join-Path $RepoRoot "target\release\build\image-viewer-*") -Filter "app_icon.ico" -Recurse -ErrorAction SilentlyContinue |
    Sort-Object LastWriteTime -Descending |
    Select-Object -First 1

$DistDir = Join-Path $RepoRoot "dist"
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null

$IssPath = Join-Path $RepoRoot "installer\ImageViewer.iss"
$IsccArgs = @(
    "/DAppVersion=$Version",
    "/DExePath=$ExePath",
    "/DOutputDir=$DistDir"
)
if ($IconFile) {
    $IsccArgs += "/DAppIcon=$($IconFile.FullName)"
}
$IsccArgs += $IssPath

Write-Host "Building Inno Setup installer..." -ForegroundColor Cyan
& $Iscc @IsccArgs
if ($LASTEXITCODE -ne 0) {
    throw "ISCC failed with exit code $LASTEXITCODE"
}

$InstallerPath = Join-Path $DistDir "ImageViewer-Setup-$Version.exe"
Write-Host "Done! Installer created at: $InstallerPath" -ForegroundColor Green
