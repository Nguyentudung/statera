param(
    [Parameter(Mandatory = $true)][string]$Version,
    [Parameter(Mandatory = $true)][string]$Target
)
$ErrorActionPreference = 'Stop'
if ($Version -notmatch '^\d+\.\d+\.\d+$' -or $Target -ne 'x86_64-pc-windows-msvc') { throw 'Invalid version or Windows target' }
$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$binary = Join-Path $root "target/$Target/release/statera-desktop.exe"
if (-not (Test-Path $binary -PathType Leaf)) { throw "Missing executable: $binary" }
$expectedVersion = $Version
if ((& $binary --version).Trim() -ne "Statera $Version") { throw 'Executable version mismatch' }
$info = (Get-Item $binary).VersionInfo
if ($info.FileVersion -ne $expectedVersion -or $info.ProductVersion -ne $expectedVersion -or $info.ProductName -ne 'Statera') {
    throw "Windows executable version resource mismatch: $($info.FileVersion), $($info.ProductVersion), $($info.ProductName)"
}
$stage = Join-Path $env:RUNNER_TEMP "statera-package-$Version"
New-Item -ItemType Directory -Force -Path $stage, (Join-Path $root 'dist') | Out-Null
Copy-Item $binary (Join-Path $stage 'statera-desktop.exe')
Copy-Item (Join-Path $root 'LICENSE') (Join-Path $stage 'LICENSE')
@"
Statera $Version for Windows x86_64.
Extract this archive and double-click statera-desktop.exe.
No extra application assets or runtime DLLs are currently shipped.
Windows system DLLs are provided by Windows and are not bundled.
This build is unsigned; Windows SmartScreen may show a warning.
"@ | Set-Content -Encoding UTF8 (Join-Path $stage 'README.txt')
$archive = Join-Path $root "dist/statera-$Version-windows-x86_64.zip"
Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $archive -Force
if (-not (Test-Path $archive -PathType Leaf) -or (Get-Item $archive).Length -eq 0) { throw "Missing package: $archive" }
$verify = Join-Path $env:RUNNER_TEMP "statera-verify-$Version"
New-Item -ItemType Directory -Force -Path $verify | Out-Null
Expand-Archive -Path $archive -DestinationPath $verify -Force
$packedBinary = Join-Path $verify 'statera-desktop.exe'
if ((& $packedBinary --version).Trim() -ne "Statera $Version") { throw 'ZIP executable version mismatch' }
$packedInfo = (Get-Item $packedBinary).VersionInfo
if ($packedInfo.FileVersion -ne $expectedVersion -or $packedInfo.ProductVersion -ne $expectedVersion -or $packedInfo.ProductName -ne 'Statera') { throw 'ZIP version resource mismatch' }
