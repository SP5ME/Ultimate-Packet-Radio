# SPDX-License-Identifier: GPL-3.0-only
param(
    [Parameter(Mandatory)] [string] $MingwBin,
    [string] $CMake = 'cmake',
    [string] $Ninja = 'ninja'
)

$ErrorActionPreference = 'Stop'
$uprRepo = (Resolve-Path "$PSScriptRoot/../..").Path.Replace('\', '/')
$uprBuild = "$uprRepo/target/uprtnc-build"
$uprSource = "$uprBuild/direwolf"
$uprOutput = "$uprRepo/target/uprtnc-windows"
$uprMingw = (Resolve-Path $MingwBin).Path.Replace('\', '/')
$uprNinja = (Get-Command $Ninja).Source.Replace('\', '/')
$uprPin = 'a231971a652bfb574a4bae9a5d875fbce53d2267'
$uprPatch = "$PSScriptRoot/direwolf.patch"

function Invoke-UprBuildCommand([string] $Executable, [string[]] $Arguments) {
    & $Executable @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Executable exited with code $LASTEXITCODE" }
}

New-Item -ItemType Directory -Force $uprBuild, "$uprOutput/direwolf" | Out-Null
if (-not (Test-Path -LiteralPath "$uprSource/.git")) {
    Invoke-UprBuildCommand git @('clone', '--depth', '1', '--branch', '1.8.1',
        'https://github.com/wb2osz/direwolf.git', $uprSource)
}
$uprHead = git -C $uprSource rev-parse HEAD
if ($LASTEXITCODE -ne 0 -or $uprHead -ne $uprPin) { throw 'Unexpected Dire Wolf revision.' }

$uprDiff = "$uprBuild/current.patch"
Invoke-UprBuildCommand git @('-C', $uprSource, 'diff', 'HEAD', '--binary', "--output=$uprDiff")
if ((Get-Item -LiteralPath $uprDiff).Length -eq 0) {
    Invoke-UprBuildCommand git @('-C', $uprSource, 'apply', '--whitespace=nowarn', $uprPatch)
} else {
    $uprCurrent = [IO.File]::ReadAllText($uprDiff).Replace("`r`n", "`n")
    $uprExpected = [IO.File]::ReadAllText($uprPatch).Replace("`r`n", "`n")
    if ($uprCurrent -cne $uprExpected) { throw 'Unexpected changes in the Dire Wolf checkout.' }
}

$uprPreviousPath = $env:PATH
try {
    $env:PATH = "$uprMingw;$uprPreviousPath"
    Invoke-UprBuildCommand $CMake @('-S', $uprSource, '-B', "$uprBuild/mingw", '-G', 'Ninja',
        "-DCMAKE_MAKE_PROGRAM=$uprNinja",
        "-DCMAKE_C_COMPILER=$uprMingw/x86_64-w64-mingw32-clang.exe",
        "-DCMAKE_CXX_COMPILER=$uprMingw/x86_64-w64-mingw32-clang++.exe",
        "-DCMAKE_RC_COMPILER=$uprMingw/x86_64-w64-mingw32-windres.exe",
        '-DCMAKE_BUILD_TYPE=Release', '-DCMAKE_DISABLE_FIND_PACKAGE_hamlib=ON')
    Invoke-UprBuildCommand $CMake @('--build', "$uprBuild/mingw", '--target', 'direwolf', 'gen_packets', '-j', '6')
} finally {
    $env:PATH = $uprPreviousPath
}

Invoke-UprBuildCommand dotnet @('publish', "$PSScriptRoot/UPRtnc.csproj", '-c', 'Release',
    '-o', $uprOutput, '--ignore-failed-sources')
Copy-Item -LiteralPath "$uprBuild/mingw/src/direwolf.exe" -Destination "$uprOutput/direwolf/"
Copy-Item -LiteralPath "$uprSource/LICENSE" -Destination "$uprOutput/direwolf/LICENSE"
Copy-Item -LiteralPath "$uprSource/external/LICENSE" -Destination "$uprOutput/direwolf/EXTERNAL-LICENSE"
Copy-Item -LiteralPath "$uprSource/data/symbols-new.txt", "$uprSource/data/tocalls.yaml" -Destination "$uprOutput/direwolf/"
Copy-Item -LiteralPath "$uprRepo/LICENSE" -Destination "$uprOutput/LICENSE"
Copy-Item -LiteralPath "$PSScriptRoot/README.md" -Destination "$uprOutput/README.md"
Copy-Item -LiteralPath $uprPatch -Destination "$uprOutput/direwolf/"
Invoke-UprBuildCommand git @('-C', $uprSource, 'archive', '--format=zip',
    "--output=$uprOutput/direwolf/direwolf-1.8.1-source.zip", $uprPin)
Write-Output "$uprOutput/UPRtnc.exe"
