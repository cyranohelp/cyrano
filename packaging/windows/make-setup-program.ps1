<#
.SYNOPSIS
Makes the desktop app's setup program for Windows, CyranoSetup-<version>.exe,
in the output directory, and prints its path.

.DESCRIPTION
Compiles cyrano.iss with Inno Setup 7, as install-inno-setup.ps1 installs
it, from the release build of the desktop app, with the setup program's icon
made from the desktop app's own. The setup program is not signed. Runs in
Windows PowerShell 5.1 (powershell.exe) and in PowerShell 7 (pwsh).

.EXAMPLE
packaging\windows\make-setup-program.ps1 0.0.0 target\release\cyrano.exe target\dist
#>
param(
    [Parameter(Mandatory = $true)][string]$Version,
    [Parameter(Mandatory = $true)][string]$Binary,
    [Parameter(Mandatory = $true)][string]$OutputDirectory
)
$ErrorActionPreference = 'Stop'

$packaging = $PSScriptRoot
$repository = Resolve-Path (Join-Path $packaging '..\..')
$compiler = Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 7\ISCC.exe'
if (-not (Test-Path $compiler)) {
    throw "No Inno Setup in $(Split-Path $compiler): run packaging\windows\install-inno-setup.ps1 first."
}
$binaryPath = (Resolve-Path $Binary).Path
New-Item -ItemType Directory -Force -Path $OutputDirectory | Out-Null
$outputPath = (Resolve-Path $OutputDirectory).Path

$workDirectory = Join-Path ([System.IO.Path]::GetTempPath()) ([System.IO.Path]::GetRandomFileName())
New-Item -ItemType Directory -Path $workDirectory | Out-Null
try {
    # The icon, as the executable's: one PNG per size, which Windows reads
    # since Vista, after the ICO header and one entry per image. A side of
    # 256 pixels is written 0, as one byte cannot hold it.
    $iconSizes = 16, 24, 32, 48, 64, 128, 256
    $images = foreach ($size in $iconSizes) {
        , [System.IO.File]::ReadAllBytes((Join-Path $repository "assets\icons\cyrano-icon-$size.png"))
    }
    $iconPath = Join-Path $workDirectory 'cyrano.ico'
    $icon = New-Object System.IO.BinaryWriter([System.IO.File]::Create($iconPath))
    try {
        $icon.Write([uint16]0)
        $icon.Write([uint16]1)
        $icon.Write([uint16]$iconSizes.Count)
        $imageOffset = 6 + 16 * $iconSizes.Count
        for ($index = 0; $index -lt $iconSizes.Count; $index++) {
            $side = if ($iconSizes[$index] -ge 256) { 0 } else { $iconSizes[$index] }
            $icon.Write([byte]$side)
            $icon.Write([byte]$side)
            $icon.Write([byte]0)
            $icon.Write([byte]0)
            $icon.Write([uint16]1)
            $icon.Write([uint16]32)
            $icon.Write([uint32]$images[$index].Length)
            $icon.Write([uint32]$imageOffset)
            $imageOffset += $images[$index].Length
        }
        foreach ($image in $images) {
            $icon.Write($image)
        }
    } finally {
        $icon.Close()
    }

    $compilerOutput = & $compiler /Q "/DVersion=$Version" "/DBinary=$binaryPath" "/DIcon=$iconPath" `
        "/DOutputDirectory=$outputPath" (Join-Path $packaging 'cyrano.iss') 2>&1
    if ($LASTEXITCODE -ne 0) {
        $compilerOutput | Write-Error -ErrorAction Continue
        throw "Inno Setup's compiler exited with $LASTEXITCODE."
    }
} finally {
    Remove-Item -Recurse -Force $workDirectory
}
Join-Path $outputPath "CyranoSetup-$Version.exe"
