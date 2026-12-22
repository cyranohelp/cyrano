<#
.SYNOPSIS
Installs Inno Setup, which make-setup-program.ps1 compiles the setup program
with, for the current user, without administrator rights.

.DESCRIPTION
Downloads Inno Setup's installer at the version below from its official
release on GitHub (https://github.com/jrsoftware/issrc/releases), checks it
against the checksum that GitHub publishes for it and against its
Authenticode signature, and installs it silently where it installs for
one user, in Local AppData, which make-setup-program.ps1 takes it from,
replacing any other version of Inno Setup 7 there. Does nothing when that
version is there already. Runs in Windows PowerShell 5.1 (powershell.exe)
and in PowerShell 7 (pwsh).

To move to a later version: change its number and its installer's SHA-256,
as the release on GitHub lists it, and check that the setup program still
compiles and installs (scripts/windows-app-tests.sh).
#>
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$version = '7.1.1'
$installerUrl = "https://github.com/jrsoftware/issrc/releases/download/is-$($version -replace '\.', '_')/innosetup-$version-x64.exe"
$installerSha256 = '8a5a6711c3766a6e5fb74f280ba0e3551e719ce94538d901fdbd1f8f9920b3f0'
# The publisher in the certificate that signs Inno Setup's installers.
$signerOrganization = 'O=Pyrsys B.V.'
$innoSetupDirectory = Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 7'
$compiler = Join-Path $innoSetupDirectory 'ISCC.exe'
# Inno Setup's entry among the user's installed apps, which holds its
# version: its executables' version information has none.
$uninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Inno Setup 7_is1'

$installedVersion = (Get-ItemProperty -Path $uninstallKey -ErrorAction SilentlyContinue).DisplayVersion
if ((Test-Path $compiler) -and $installedVersion -eq $version) {
    Write-Output "Inno Setup $version is installed in $innoSetupDirectory."
    exit 0
}

$downloadDirectory = Join-Path ([System.IO.Path]::GetTempPath()) ([System.IO.Path]::GetRandomFileName())
New-Item -ItemType Directory -Path $downloadDirectory | Out-Null
try {
    $installer = Join-Path $downloadDirectory "innosetup-$version-x64.exe"
    # Windows PowerShell 5.1 offers TLS 1.2 only when asked.
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
    Invoke-WebRequest -Uri $installerUrl -OutFile $installer -UseBasicParsing
    $sha256 = (Get-FileHash -Algorithm SHA256 $installer).Hash.ToLowerInvariant()
    if ($sha256 -ne $installerSha256) {
        throw "Inno Setup's installer has the SHA-256 $sha256, not $installerSha256."
    }
    $signature = Get-AuthenticodeSignature $installer
    if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notlike "*$signerOrganization*") {
        throw "Inno Setup's installer is not signed by $signerOrganization`: $($signature.Status), $($signature.SignerCertificate.Subject)."
    }
    $arguments = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-', '/CURRENTUSER', '/NOICONS', "/DIR=`"$innoSetupDirectory`"")
    $process = Start-Process -FilePath $installer -ArgumentList $arguments -Wait -PassThru
    if ($process.ExitCode -ne 0) {
        throw "Inno Setup's installer exited with $($process.ExitCode)."
    }
} finally {
    Remove-Item -Recurse -Force $downloadDirectory
}
if (-not (Test-Path $compiler)) {
    throw "Inno Setup's installer left no compiler in $innoSetupDirectory."
}
Write-Output "Inno Setup $version is installed in $innoSetupDirectory."
