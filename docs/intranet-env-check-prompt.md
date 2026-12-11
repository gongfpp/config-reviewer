# 内网编译环境核查 Prompt

复制下面的内容给内网 agent。只读检查，不装软件、不联网、不改文件。

```
检查本机能否离线编译 ConfigReviewer（Tauri: Rust+React）。只读，不改配置、不装软件、不联网、不提权。在源码根目录执行：

1 系统：[Environment]::Is64BitOperatingSystem ; (Get-CimInstance Win32_OperatingSystem).BuildNumber
2 Node：node -v ; npm -v
3 Rust：cargo -v ; rustc -vV（host 须含 x86_64-pc-windows-msvc）
4 MSVC：where cl
  找不到则：& "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -latest -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
5 WebView2：(Get-ItemProperty 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\*','HKCU:\SOFTWARE\Microsoft\EdgeUpdate\Clients\*' -EA 0 | ? pv).pv
6 离线依赖：Test-Path .offline/cargo-vendor ; Test-Path .offline/npm-cache
7 磁盘：Get-PSDrive -PSProvider FileSystem | % { $_.Name + ' ' + [math]::Round($_.Free/1GB,1) + 'GB' }

输出一张表：检查项｜实际｜通过/缺失。末尾结论三选一：
A 全通过 → powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\build-and-run.ps1 -Test -Run
B 工具齐但缺 .offline → 需 1.0 离线依赖包
C 缺 Node/Rust/MSVC → 需完整离线开发包
最后列出必须补齐项，按影响排序。不要执行 npm install / cargo build / cargo fetch。
```

## 判定标准

| 项 | 通过 |
| --- | --- |
| 系统 | 64 位，Build ≥ 18363 |
| Node | major 22（≥18 可试） |
| Rust | ≥ 1.80，host 为 x86_64-pc-windows-msvc |
| MSVC | cl 可用，或 vswhere 返回含 C++ x64 工具的 VS |
| WebView2 | 有记录且 pv ≠ 0.0.0.0 |
| 离线依赖 | `.offline/cargo-vendor` 与 `.offline/npm-cache` 均存在 |
| 磁盘 | 源码盘可用 ≥ 15 GB |

## 需要告知 agent 的信息

- 源码解压后的绝对路径
- 是否已放好 `.offline` 依赖包
- 能否访问内网 npm/Cargo 镜像（能则可用 `-Online` 跳过离线依赖）
- 是否需要产出安装包（自己编译只出 exe，安装包用交付 zip）

## 相关文档

- [内网源码修改与直接运行](onsite-development.md)
- [完整 Windows 离线开发包](offline-development-kit.md)
- [内网安装与兼容性说明](intranet-deployment.md)
