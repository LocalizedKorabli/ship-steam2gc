[CmdletBinding()]
param(
    [string]$CertificateThumbprint = "43FF9AECC348A54ED61178EDA015832EC5B050FC",
    [string]$TimestampServer = "http://timestamp.digicert.com",
    [string]$NsisPath
)

$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$cargoToml = Join-Path $root "Cargo.toml"
$cargoContent = Get-Content -LiteralPath $cargoToml -Raw -Encoding UTF8
$versionMatch = [regex]::Match($cargoContent, '(?m)^version\s*=\s*"(\d+\.\d+\.\d+)"')
if (-not $versionMatch.Success) {
    throw "Could not read a three-part package version from Cargo.toml"
}
$version = $versionMatch.Groups[1].Value

if (-not $NsisPath) {
    $candidates = @(
        (Join-Path $env:LOCALAPPDATA "tauri\NSIS\makensis.exe"),
        (Join-Path ${env:ProgramFiles(x86)} "NSIS\makensis.exe")
    )
    $NsisPath = $candidates | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
}
if (-not $NsisPath -or -not (Test-Path -LiteralPath $NsisPath)) {
    throw "makensis.exe was not found. Install NSIS or pass -NsisPath."
}

$certificate = Get-ChildItem Cert:\CurrentUser\My |
    Where-Object { $_.Thumbprint -eq $CertificateThumbprint -and $_.HasPrivateKey } |
    Select-Object -First 1
if (-not $certificate) {
    throw "A signing certificate with private key was not found in Cert:\CurrentUser\My: $CertificateThumbprint"
}

function Sign-And-Verify {
    param([Parameter(Mandatory)][string]$Path)

    $signature = Set-AuthenticodeSignature `
        -LiteralPath $Path `
        -Certificate $certificate `
        -HashAlgorithm SHA256 `
        -TimestampServer $TimestampServer
    if ($signature.Status -ne [System.Management.Automation.SignatureStatus]::Valid) {
        throw "Signing failed for ${Path}: $($signature.StatusMessage)"
    }
}

Push-Location $root
try {
    & cargo build --release
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build --release failed"
    }

    $application = Join-Path $root "target\release\ship-steam2gc.exe"
    Sign-And-Verify -Path $application

    $bundleDir = Join-Path $root "bundle\nsis"
    New-Item -ItemType Directory -Path $bundleDir -Force | Out-Null
    $installer = Join-Path $bundleDir "ship-steam2gc_${version}_x64-setup.exe"
    $script = Join-Path $root "installer\ship-steam2gc.nsi"

    & $NsisPath `
        "/INPUTCHARSET" "UTF8" `
        "/DAPP_VERSION=$version" `
        "/DSOURCE_EXE=$application" `
        "/DOUT_FILE=$installer" `
        $script
    if ($LASTEXITCODE -ne 0) {
        throw "NSIS build failed"
    }

    Sign-And-Verify -Path $installer

    [pscustomobject]@{
        Version = $version
        Application = $application
        Installer = $installer
        Certificate = $certificate.Thumbprint
    } | Format-List
}
finally {
    Pop-Location
}
