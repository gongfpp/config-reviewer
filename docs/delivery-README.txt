配置评审台 1.0.0 —— 内网部署说明
================================

本目录内容
----------
0. AGENTS.md
   给 AI agent 的入口。把本目录交给内网 agent 并说「读这个文件夹」，
   它会自行校验、判断路线、执行部署。人工也可以看。

1. ConfigReviewer-1.0.0-windows-x64-offline.zip
   完整交付包（297 MB），内含：
     - ConfigReviewer_1.0.0_x64-setup.exe  安装程序（已内置 WebView2 离线安装器）
     - config-reviewer.exe                免安装主程序
     - ConfigReviewer-1.0.0-source.zip    完整源码（102 个文件）
     - 安装与兼容性说明.md                 操作说明书
     - check-intranet.ps1                 环境预检脚本
     - SHA256SUMS.txt                     包内文件校验清单

2. ConfigReviewer-1.0.0-windows-x64-offline.zip.sha256.txt
   整包校验值，进内网后先核对。

3. 环境核查-prompt.md
   丢给内网 agent 或自己照做，检查本机能否编译。

4. ConfigReviewer-1.0.0-windows-x64-source-offline.zip（173 MB）
   源码 + 离线依赖包（.offline：npm 缓存 + Cargo vendor）。
   要在内网自己编译才需要；只安装使用则不需要。
   已在 CI 用空 Cargo 缓存验证过离线编译成功。


两条路线
--------
路线 A：直接安装使用（不编译）
  1. 把离线 ZIP 拷进内网
  2. 校验 SHA256 与 .sha256.txt 一致
  3. 解压，双击 ConfigReviewer_1.0.0_x64-setup.exe
  4. 启动后到「模型与运行」填网关地址、模型名、API Key
  WebView2 已内置在安装程序里，无需联网。

路线 B：内网自己编译（要改代码）
  1. 拷入离线 ZIP
  2. 校验 SHA256
  3. 解压后，从 ConfigReviewer-1.0.0-source.zip 取出源码，
     解压到短路径（如 D:\Reviewer）
  4. 把离线依赖包解压到同一目录（会生成 .offline 目录）
  5. 先跑环境核查（见 环境核查-prompt.md）
  6. 全部通过后，在源码根目录执行：
       powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\build-and-run.ps1 -Test -Run
     产物：src-tauri\target\x86_64-pc-windows-msvc\debug\config-reviewer.exe

  注意：自己编译只产出 exe，不产出安装程序。
       要让别人安装，仍用路线 A 的 setup.exe。


校验方法（Windows PowerShell）
------------------------------
  Get-FileHash .\ConfigReviewer-1.0.0-windows-x64-offline.zip -Algorithm SHA256
把结果与 .zip.sha256.txt 里的值对比，忽略大小写。

解压后还可用包内 SHA256SUMS.txt 逐个核对。


编译前需要什么
--------------
  系统      Windows 10 22H2 x64 或更新（Build ≥ 18363）
  Node.js   22.x
  Rust      1.80+，target 必须支持 x86_64-pc-windows-msvc
  MSVC      Visual Studio 2022 C++ Build Tools + Windows SDK
  WebView2  Runtime（运行 exe 需要，Win10 22H2 通常已预装）
  磁盘      源码盘可用 ≥ 15 GB
  依赖      .offline\cargo-vendor 和 .offline\npm-cache

缺工具链：需要完整离线开发包（含 Node/Rust/MSVC/WebView2，数 GB）。
缺 .offline：解压本目录的 ConfigReviewer-1.0.0-windows-x64-source-offline.zip 到源码根目录。


已知限制
--------
- 安装程序未做代码签名，首次安装可能触发 SmartScreen，需按单位流程放行。
- 自己编译的 exe 依赖目标机已有 WebView2 Runtime。
- 目标单位真实内网网关、AppLocker/WDAC 策略、免交互 Git 凭据
  仍需在内网机器现场验证。
