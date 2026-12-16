# Dot-source this file to use the portable toolchain bundled under tools/.
# No installation, no admin, no global PATH changes; all changes are process-local.
$ErrorActionPreference = 'Stop'
$kitRoot = Split-Path -Parent $PSScriptRoot
$nodeDir = Join-Path $kitRoot 'tools/node'
$rustBin = Join-Path $kitRoot 'tools/rust/bin'
$msvcRoot = Join-Path $kitRoot 'tools/msvc'
$vcBin = Join-Path $msvcRoot 'bin'
$vcInclude = Join-Path $msvcRoot 'include'
$vcLib = Join-Path $msvcRoot 'lib'
$sdkRoot = Join-Path $kitRoot 'tools/msvc/sdk'
$sdkInclude = Join-Path $sdkRoot 'include'
$sdkLib = Join-Path $sdkRoot 'lib'
$sdkBin = Join-Path $sdkRoot 'bin/10.0.19041.0/x64'
$sdkVersion = '10.0.19041.0'
foreach ($required in @(
  (Join-Path $nodeDir 'node.exe'),
  (Join-Path $nodeDir 'npm.cmd'),
  (Join-Path $rustBin 'cargo.exe'),
  (Join-Path $rustBin 'rustc.exe'),
  (Join-Path $vcBin 'cl.exe'),
  (Join-Path $vcBin 'link.exe'),
  (Join-Path $vcBin 'lib.exe'),
  $vcInclude,
  $vcLib,
  (Join-Path $sdkInclude 'um'),
  (Join-Path $sdkInclude 'ucrt'),
  (Join-Path $sdkLib 'um/x64'),
  (Join-Path $sdkLib 'ucrt/x64'),
  (Join-Path $sdkBin 'rc.exe')
)) {
  if (-not (Test-Path -LiteralPath $required)) { throw "Portable toolchain file missing: $required. Extract the complete lite kit first." }
}
$env:PATH = "$nodeDir;$rustBin;$vcBin;$sdkBin;" + $env:PATH
$env:INCLUDE = "$vcInclude;$sdkInclude\ucrt;$sdkInclude\shared;$sdkInclude\um"
$env:LIB = "$vcLib;$sdkLib\ucrt\x64;$sdkLib\um\x64"
$env:WindowsSdkDir = $sdkRoot + '\'
$env:WindowsSDKVersion = $sdkVersion + '\'
$env:WindowsSdkBinPath = (Join-Path $sdkRoot 'bin') + '\'
$env:WindowsSdkVerBinPath = (Join-Path $sdkRoot 'bin/10.0.19041.0') + '\'
$env:CARGO_HOME = Join-Path $kitRoot '.offline/cargo-home'
$env:RUSTC = Join-Path $rustBin 'rustc.exe'
$env:RUSTDOC = Join-Path $rustBin 'rustdoc.exe'
$env:CARGO_NET_OFFLINE = 'true'
$env:npm_config_offline = 'true'
$env:npm_config_cache = Join-Path $kitRoot '.offline/npm-cache'
$env:CC = (Get-Command cl.exe -ErrorAction Stop).Source
$env:AR = (Get-Command lib.exe -ErrorAction Stop).Source
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER = (Get-Command link.exe -ErrorAction Stop).Source
$kitFull = [IO.Path]::GetFullPath($kitRoot)
if (-not ([IO.Path]::GetFullPath($env:CC)).StartsWith($kitFull, [StringComparison]::OrdinalIgnoreCase)) {
  throw 'Portable compiler was not selected.'
}
New-Item -ItemType Directory -Force $env:CARGO_HOME | Out-Null
