# Construit frython.exe (Rust natif) et Frython-Setup-<version>.exe (Inno Setup).
# À lancer sous Windows depuis n'importe quel dossier :
#   powershell -ExecutionPolicy Bypass -File installer\build_windows.ps1
# Paramètres facultatifs :
#   -Version 2.0.0        Force la version (sinon lue dans frython\__init__.py)
#   -SkipInstaller        Construit seulement frython.exe
#   -SkipExe              Construit seulement l'installateur (frython.exe doit exister)

param(
    [string]$Version = "",
    [switch]$SkipInstaller,
    [switch]$SkipExe
)

$ErrorActionPreference = "Stop"

$InstallerDir = $PSScriptRoot
$Root = Split-Path -Parent $InstallerDir
$InitFile = Join-Path $Root "frython\__init__.py"
$NatifDir = Join-Path $Root "natif"
$DistDir = Join-Path $InstallerDir "build\dist"
$OutputDir = Join-Path $InstallerDir "output"

if (-not $Version) {
    $contenu = Get-Content $InitFile -Raw
    if ($contenu -match "__version__\s*=\s*'([^']+)'") {
        $Version = $Matches[1]
    } else {
        throw "Cannot find __version__ in $InitFile"
    }
}

Write-Host "=== Frython $Version : Windows build (natif Rust) ===" -ForegroundColor Cyan

$cargo = $null
$cmd = Get-Command "cargo.exe" -ErrorAction SilentlyContinue
if ($cmd) { $cargo = $cmd.Source }
if (-not $cargo -and $env:USERPROFILE) {
    $candidat = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
    if (Test-Path $candidat) { $cargo = $candidat }
}
if (-not $cargo) {
    throw "cargo.exe not found. Install Rust from https://rustup.rs first."
}

if (-not $SkipExe) {
    Write-Host "--- Étape 1/2 : compilation de frython.exe avec cargo ---" -ForegroundColor Cyan
    Push-Location $NatifDir
    try {
        & $cargo build --release
        if ($LASTEXITCODE -ne 0) { throw "cargo build --release a échoué." }
    } finally {
        Pop-Location
    }

    $built = Join-Path $NatifDir "target\release\frython.exe"
    if (-not (Test-Path $built)) { throw "frython.exe introuvable après la compilation." }
    $builtFryfri = Join-Path $NatifDir "target\release\fryfri.exe"
    if (-not (Test-Path $builtFryfri)) { throw "fryfri.exe introuvable après la compilation." }
    if (-not (Test-Path $DistDir)) { New-Item -ItemType Directory -Path $DistDir -Force | Out-Null }
    Copy-Item -Path $built -Destination (Join-Path $DistDir "frython.exe") -Force
    Copy-Item -Path $builtFryfri -Destination (Join-Path $DistDir "fryfri.exe") -Force
    Write-Host "OK : $(Join-Path $DistDir 'frython.exe')" -ForegroundColor Green
    Write-Host "OK : $(Join-Path $DistDir 'fryfri.exe')" -ForegroundColor Green
}

if ($SkipInstaller) {
    Write-Host "Installateur ignoré (-SkipInstaller)." -ForegroundColor Yellow
    exit 0
}

Write-Host "--- Étape 2/2 : construction de Frython-Setup-$Version.exe avec Inno Setup ---" -ForegroundColor Cyan

if (-not (Test-Path (Join-Path $DistDir "frython.exe"))) {
    throw "frython.exe not found in $DistDir. Build it first."
}
if (-not (Test-Path (Join-Path $DistDir "fryfri.exe"))) {
    throw "fryfri.exe not found in $DistDir. Build it first."
}

$Iscc = $null
$candidats = @()
if (${env:ProgramFiles(x86)}) {
    $candidats += (Join-Path ${env:ProgramFiles(x86)} "Inno Setup 6\ISCC.exe")
}
if ($env:ProgramFiles) {
    $candidats += (Join-Path $env:ProgramFiles "Inno Setup 6\ISCC.exe")
}
if ($env:LOCALAPPDATA) {
    $candidats += (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 6\ISCC.exe")
}
$commande = Get-Command "ISCC.exe" -ErrorAction SilentlyContinue
if ($commande) { $Iscc = $commande.Source }
foreach ($candidat in $candidats) {
    if (-not $Iscc -and (Test-Path $candidat)) { $Iscc = $candidat }
}

if (-not $Iscc) {
    throw "Inno Setup 6 (ISCC.exe) not found. Install it with: winget install -e --id JRSoftware.InnoSetup"
}

& $Iscc "/DAppVersion=$Version" (Join-Path $InstallerDir "frython.iss")
if ($LASTEXITCODE -ne 0) { throw "Inno Setup build failed." }

$setup = Join-Path $OutputDir "Frython-Setup-$Version.exe"
if (-not (Test-Path $setup)) { throw "Frython-Setup-$Version.exe was not created." }
Write-Host "OK : $setup" -ForegroundColor Green
