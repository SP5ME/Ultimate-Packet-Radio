# SPDX-License-Identifier: GPL-3.0-only
param([string] $RustToolchain)

$ErrorActionPreference = 'Stop'
$uprRepo = (Resolve-Path "$PSScriptRoot/../..").Path
$uprOutput = Join-Path $uprRepo 'target/uprtnc-native-windows'
$uprBuild = Join-Path $uprRepo 'target/uprtnc-native-build'
$uprManifest = Join-Path $PSScriptRoot 'tnc/Cargo.toml'
$uprTarget = 'x86_64-pc-windows-msvc'
$uprToolchainArgs = @()
if ($RustToolchain) { $uprToolchainArgs += "+$RustToolchain" }
$uprCargo = $uprToolchainArgs + @('build', '--manifest-path', $uprManifest, '--release', '--locked', '--offline',
    '--target', $uprTarget, '--target-dir', $uprBuild)

& cargo @uprCargo
if ($LASTEXITCODE -ne 0) { throw 'UPRtnc modem build failed.' }
& dotnet publish "$PSScriptRoot/UPRtnc.csproj" -c Release -o $uprOutput -p:NuGetAudit=false --ignore-failed-sources
if ($LASTEXITCODE -ne 0) { throw 'UPRtnc panel build failed.' }

Copy-Item -LiteralPath "$uprBuild/$uprTarget/release/uprtnc-modem.exe" -Destination $uprOutput
Copy-Item -LiteralPath "$uprRepo/LICENSE", "$PSScriptRoot/README.md" -Destination $uprOutput
$uprMetadataArgs = $uprToolchainArgs + @('metadata', '--manifest-path', $uprManifest,
    '--locked', '--offline', '--format-version', '1', '--filter-platform', $uprTarget)
$uprMetadata = & cargo @uprMetadataArgs
if ($LASTEXITCODE -ne 0) { throw 'Cannot locate Rust dependency notices.' }
foreach ($uprPackage in ($uprMetadata | ConvertFrom-Json).packages) {
    if ($uprPackage.name -notin @('windows-link', 'windows-sys')) { continue }
    $uprNotices = Join-Path $uprOutput "licenses/$($uprPackage.name)-$($uprPackage.version)"
    New-Item -ItemType Directory -Force $uprNotices | Out-Null
    foreach ($uprLicense in @('license-mit', 'license-apache-2.0')) {
        Copy-Item -LiteralPath (Join-Path (Split-Path $uprPackage.manifest_path) $uprLicense) -Destination $uprNotices
    }
}
Write-Output "$uprOutput/UPRtnc.exe"
