[CmdletBinding()]
param(
    [string]$TargetDir = "",
    [string]$Publisher = "CN=Talune",
    [string]$CertificatePath = "",
    [string]$CertificatePassword = "",
    [string]$Output = ""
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

if (-not $TargetDir) {
    $TargetDir = Get-TargetDir (Join-Path $root "src-tauri")
}
$release = Join-Path $TargetDir "release"
$bundle = Join-Path $release "bundle"

if (-not (Test-Path $release)) {
    throw "Build ausente em $release. Rode npx tauri build ou scripts/build-windows.ps1 antes."
}

$exe = Get-ChildItem $release -Filter "talune-client.exe" -File -ErrorAction SilentlyContinue | Select-Object -First 1
if (-not $exe) {
    $exe = Get-ChildItem $release -Filter "Talune.exe" -File -ErrorAction SilentlyContinue | Select-Object -First 1
}
if (-not $exe) {
    $exe = Get-ChildItem $release -Filter "*.exe" -File |
        Where-Object { $_.Name -ne "taluned-win.exe" -and $_.Name -notlike "*build-script*" } |
        Sort-Object LastWriteTime -Descending |
        Select-Object -First 1
}
if (-not $exe) {
    throw "Executavel do app nao encontrado em $release."
}

$sdkDirs = @(
    "C:\Program Files (x86)\Windows Kits\10\bin",
    "C:\Program Files\Windows Kits\10\bin"
)

function Find-SdkTool([string]$name) {
    foreach ($dir in $sdkDirs) {
        if (Test-Path $dir) {
            $found = Get-ChildItem $dir -Recurse -Filter $name -File -ErrorAction SilentlyContinue |
                Where-Object { $_.FullName -match "\\x64\\" } |
                Sort-Object FullName -Descending |
                Select-Object -First 1
            if ($found) {
                return $found
            }
        }
    }
    return $null
}

$makeappx = Find-SdkTool "MakeAppx.exe"
if (-not $makeappx) {
    throw "MakeAppx.exe nao encontrado. Instale o Windows SDK (Windows 10/11 SDK)."
}

$layout = Join-Path $root "dist\msix\layout"
if (Test-Path $layout) {
    Remove-Item $layout -Recurse -Force
}
New-Item -ItemType Directory -Path (Join-Path $layout "Assets") -Force | Out-Null

$msi = Get-ChildItem (Join-Path $bundle "msi") -Filter "*.msi" -File -ErrorAction SilentlyContinue | Select-Object -First 1
$exported = $false

if ($msi) {
    $extract = Join-Path $root "dist\msix\extract"
    if (Test-Path $extract) {
        Remove-Item $extract -Recurse -Force
    }
    New-Item -ItemType Directory -Path $extract -Force | Out-Null

    $msiexec = Join-Path $env:SystemRoot "System32\msiexec.exe"
    & $msiexec /a $msi.FullName /qn "TARGETDIR=$extract"
    if ($LASTEXITCODE -ne 0) {
        throw "msiexec /a falhou com codigo $LASTEXITCODE."
    }

    $found = Get-ChildItem $extract -Recurse -Filter $exe.Name -File -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($found) {
        Copy-Item (Join-Path $found.Directory.FullName "*") $layout -Recurse -Force
        $exported = $true
    }
}

if (-not $exported) {
    $sidecar = Get-ChildItem (Join-Path $root "src-tauri\binaries") -Filter "taluned-win-*.exe" -File -ErrorAction SilentlyContinue |
        Sort-Object LastWriteTime -Descending |
        Select-Object -First 1
    if (-not $sidecar) {
        throw "Sidecar ausente em src-tauri/binaries. Rode npm run build:sidecar."
    }
    Copy-Item $exe.FullName (Join-Path $layout $exe.Name)
    Copy-Item $sidecar.FullName (Join-Path $layout "taluned-win.exe")
    Get-ChildItem $release -Filter "*.dll" -File -ErrorAction SilentlyContinue | Copy-Item -Destination $layout
}

foreach ($asset in @("StoreLogo.png", "Square150x150Logo.png", "Square44x44Logo.png")) {
    $source = Join-Path $root "src-tauri\icons\$asset"
    if (-not (Test-Path $source)) {
        throw "Asset ausente: $source"
    }
    Copy-Item $source (Join-Path $layout "Assets\$asset")
}

$conf = Get-Content (Join-Path $root "src-tauri\tauri.conf.json") -Raw | ConvertFrom-Json
$version = [string]$conf.version
if ($version -match '^\d+\.\d+\.\d+$') {
    $msixVersion = "$version.0"
} else {
    $msixVersion = $version
}

$manifest = Get-Content (Join-Path $root "packaging\msix\AppxManifest.xml") -Raw
$manifest = $manifest.Replace("__PUBLISHER__", $Publisher)
$manifest = $manifest.Replace("__VERSION__", $msixVersion)
$manifest = $manifest.Replace("__EXECUTABLE__", $exe.Name)
$manifest = $manifest.Replace("__ARCH__", "x64")
[IO.File]::WriteAllText((Join-Path $layout "AppxManifest.xml"), $manifest, (New-Object System.Text.UTF8Encoding($false)))

if (-not $Output) {
    $Output = "dist\msix\Talune_${version}_x64.msix"
}
if (-not [IO.Path]::IsPathRooted($Output)) {
    $Output = Join-Path $root $Output
}
$outputDir = Split-Path -Parent $Output
if ($outputDir -and -not (Test-Path $outputDir)) {
    New-Item -ItemType Directory -Path $outputDir -Force | Out-Null
}

& $makeappx.FullName pack /d $layout /p $Output /o
if ($LASTEXITCODE -ne 0) {
    throw "MakeAppx falhou com codigo $LASTEXITCODE."
}

if ($CertificatePath) {
    $signtool = Find-SdkTool "signtool.exe"
    if (-not $signtool) {
        throw "signtool.exe nao encontrado. Instale o Windows SDK."
    }
    $signArgs = @("sign", "/fd", "SHA256", "/f", $CertificatePath)
    if ($CertificatePassword) {
        $signArgs += @("/p", $CertificatePassword)
    }
    $signArgs += $Output
    & $signtool.FullName @signArgs
    if ($LASTEXITCODE -ne 0) {
        throw "signtool falhou com codigo $LASTEXITCODE."
    }
}

Write-Host "MSIX: $Output"
if (-not $CertificatePath) {
    Write-Host "Sem assinatura: instale em developer mode com certificado confiavel, ou rode com -CertificatePath."
}
