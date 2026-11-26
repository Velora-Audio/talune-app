[CmdletBinding()]
param(
    [switch]$Msix,
    [string]$Publisher = "CN=Talune",
    [string]$CertificatePath = "",
    [string]$CertificatePassword = ""
)

$ErrorActionPreference = "Stop"

$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
Set-Location $root

function Get-TargetDir([string]$ManifestDir) {
    try {
        $saida = & cargo metadata --format-version 1 --no-deps --manifest-path (Join-Path $ManifestDir "Cargo.toml") 2>$null
        $diretorio = ($saida | ConvertFrom-Json).target_directory
        if ($diretorio) {
            return $diretorio
        }
    } catch {
    }
    if ($env:CARGO_TARGET_DIR) {
        return $env:CARGO_TARGET_DIR
    }
    return (Join-Path $ManifestDir "target")
}

if (($root -match ' ') -and (-not $env:CARGO_TARGET_DIR)) {
    $env:CARGO_TARGET_DIR = "C:/tleng/tauri-build"
    Write-Host "CARGO_TARGET_DIR=$env:CARGO_TARGET_DIR (caminho do repo tem espaco)"
}

npm ci
if ($LASTEXITCODE -ne 0) {
    throw "npm ci falhou."
}

npm run check
if ($LASTEXITCODE -ne 0) {
    throw "npm run check falhou."
}

npm run test
if ($LASTEXITCODE -ne 0) {
    throw "npm run test falhou."
}

npm run build:sidecar
if ($LASTEXITCODE -ne 0) {
    throw "npm run build:sidecar falhou."
}

npx tauri build --bundles msi,nsis
if ($LASTEXITCODE -ne 0) {
    throw "tauri build falhou."
}

$target = Get-TargetDir (Join-Path $root "src-tauri")
$bundle = Join-Path $target "release\bundle"

$msi = Get-ChildItem (Join-Path $bundle "msi") -Filter "*.msi" -File -ErrorAction SilentlyContinue | Select-Object -First 1
$nsis = Get-ChildItem (Join-Path $bundle "nsis") -Filter "*.exe" -File -ErrorAction SilentlyContinue | Select-Object -First 1

if ($msi) {
    Write-Host "MSI:  $($msi.FullName)"
} else {
    Write-Host "MSI:  nao encontrado em $bundle\msi"
}
if ($nsis) {
    Write-Host "NSIS: $($nsis.FullName)"
} else {
    Write-Host "NSIS: nao encontrado em $bundle\nsis"
}

if ($Msix) {
    $params = @{ TargetDir = $target; Publisher = $Publisher }
    if ($CertificatePath) {
        $params.CertificatePath = $CertificatePath
    }
    if ($CertificatePassword) {
        $params.CertificatePassword = $CertificatePassword
    }
    & (Join-Path $PSScriptRoot "build-msix.ps1") @params
}
