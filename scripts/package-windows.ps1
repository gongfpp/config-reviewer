# 在 Windows 构建成功后生成可导入内网的完整压缩包和哈希清单。
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$version = (Get-Content (Join-Path $root 'package.json') -Raw | ConvertFrom-Json).version
$stage = Join-Path $root 'artifacts/windows-offline'
# 清空上次残留（尤其旧版本源码 zip），否则会被一起打进本次压缩包。
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Path $stage -Force | Out-Null
$installers = @(Get-ChildItem (Join-Path $root 'src-tauri/target/release/bundle/nsis') -Filter '*-setup.exe')
if ($installers.Count -ne 1) { throw 'Expected exactly one NSIS installer.' }
if ($installers[0].Length -lt 50MB) { throw 'Installer is unexpectedly small: offline WebView2 may be missing.' }
Copy-Item $installers[0].FullName $stage
$executable = Join-Path $root 'src-tauri/target/x86_64-pc-windows-msvc/release/config-reviewer.exe'
if (-not (Test-Path $executable)) { throw 'Release executable not found.' }
Copy-Item $executable $stage
Copy-Item (Join-Path $root 'docs/third-party') (Join-Path $stage 'third-party') -Recurse -Force
Copy-Item (Join-Path $root 'docs/intranet-deployment.md') (Join-Path $stage '安装与兼容性说明.md')
Copy-Item (Join-Path $root 'scripts/check-intranet.ps1') $stage
Copy-Item (Join-Path $root 'docs/compatibility-audit.md') $stage
# 附带源码包：内网 agent 拿到一个压缩包即可二次开发，无需另找源码。
$sourceZip = Join-Path $stage "ConfigReviewer-$version-source.zip"
if (-not (Get-Command git -ErrorAction SilentlyContinue)) { throw 'Git is required to include the source archive.' }
git -C $root archive --format=zip -o $sourceZip HEAD
if ($LASTEXITCODE -ne 0 -or -not (Test-Path $sourceZip)) { throw 'Source archive generation failed.' }
# 校验源码包确实包含关键入口，避免打出空包。
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zipCheck = [System.IO.Compression.ZipFile]::OpenRead($sourceZip)
try {
  $names = $zipCheck.Entries | ForEach-Object FullName
  foreach ($required in @('src/App.tsx', 'src-tauri/src/lib.rs', 'package.json')) {
    if ($names -notcontains $required) { throw "Source archive is missing $required" }
  }
} finally { $zipCheck.Dispose() }
$metadata = if (Test-Path (Join-Path $root '.build-source.json')) { Get-Content (Join-Path $root '.build-source.json') -Raw | ConvertFrom-Json } else { @{ source_commit = 'unknown' } }
$buildInfo = @{ version = $version; source_commit = $metadata.source_commit; platform = 'Windows x64'; webview_install_mode = 'offlineInstaller'; msvc_crt = 'static'; code_signed = $false; source_archive = "ConfigReviewer-$version-source.zip" }
$buildInfo | ConvertTo-Json | Set-Content (Join-Path $stage 'build-info.json') -Encoding utf8
$hashes = Get-ChildItem $stage -File -Recurse | Where-Object Name -ne 'SHA256SUMS.txt' | Sort-Object FullName | ForEach-Object { "$((Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower())  $($_.FullName.Substring($stage.Length + 1).Replace('\', '/'))" }
$hashes | Set-Content (Join-Path $stage 'SHA256SUMS.txt') -Encoding utf8
$archive = Join-Path $root "artifacts/ConfigReviewer-$version-windows-x64-offline.zip"
Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $archive -Force
Write-Output $archive
