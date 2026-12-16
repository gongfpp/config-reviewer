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
   以及 ConfigReviewer-1.0.0-windows-x64-dev-env-lite.zip.sha256.txt（dev-env-lite 校验值）。

3. 环境核查-prompt.md
   丢给内网 agent 或自己照做，检查本机能否编译。

4. ConfigReviewer-1.0.0-windows-x64-dev-env-lite.zip（598 MB）【推荐】
   基础便携编译环境：完整源码 + 离线依赖（.offline）+ 便携工具链
   （Node 22.23.3、Rust 1.99.0、MSVC x64 cl/link/lib + Windows SDK 10.0.19041.0）。
   解压即用，免安装、不需要管理员权限。已通过真实离线编译与测试验证。

5. ConfigReviewer-1.0.0-windows-x64-source-offline.zip（173 MB，旧）
   只有源码 + 离线依赖，不含工具链；需另配工具链或使用上面的 lite 包。


两条路线
--------
路线 A：直接安装使用（不编译）
  1. 把离线 ZIP 拷进内网
  2. 校验 SHA256 与 .sha256.txt 一致
  3. 解压，双击 ConfigReviewer_1.0.0_x64-setup.exe
  4. 启动后到「模型与运行」填网关地址、模型名、API Key
  WebView2 已内置在安装程序里，无需联网。

路线 B：内网自己编译（要改代码）——用 dev-env-lite 基础便携环境
  1. 把 ConfigReviewer-1.0.0-windows-x64-dev-env-lite.zip 拷进内网并校验 SHA256
  2. 直接解压到短路径，如 D:\Reviewer（无需安装 Node/Rust/VS，无需管理员权限，
     也不需要腾出 15GB 空间）
  3. 在 D:\Reviewer 运行：
       powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\build-and-run.ps1 -Test -Run
     或双击 2-build-test-run.cmd
     产物：src-tauri\target\x86_64-pc-windows-msvc\debug\config-reviewer.exe

  不需要先跑环境核查；包内工具链会由脚本自动加载。

  注意：自己编译只产出 exe，不产出安装程序。
       要让别人安装，仍用路线 A 的 setup.exe。


校验方法（Windows PowerShell）
------------------------------
  Get-FileHash .\ConfigReviewer-1.0.0-windows-x64-offline.zip -Algorithm SHA256
把结果与 .zip.sha256.txt 里的值对比，忽略大小写。

解压后还可用包内 SHA256SUMS.txt 逐个核对。


编译前需要什么
--------------
用 dev-env-lite 便携包，解压即编译，包内已带：
  Node.js 22.23.3
  Rust 1.99.0（x86_64-pc-windows-msvc，含 rustc/cargo/标准库）
  MSVC x64 编译器与 Windows SDK 10.0.19041.0（cl/link/lib、头文件和库）
  离线依赖（.offline/cargo-vendor、.offline/npm-cache）
不需要安装 Node、Rust 或 Visual Studio，也不需要管理员权限。
运行编译出的 exe 需要 WebView2 Runtime；目标机没有时用主包 setup.exe 安装即可。


已知限制
--------
- 安装程序未做代码签名，首次安装可能触发 SmartScreen，需按单位流程放行。
- 自己编译的 exe 依赖目标机已有 WebView2 Runtime。
- 目标单位真实内网网关、AppLocker/WDAC 策略、免交互 Git 凭据
  仍需在内网机器现场验证。
