# 配置评审台 1.0.0 — 内网交付物

这份文件是给 AI agent 的入口。用户会把本目录交给内网 Windows 机器，你读完后应能自主完成部署。

## 环境前提

- Windows 10 22H2 x64 或更新（Build ≥ 18363），完全离线
- 你有 PowerShell 执行权限；需要管理员权限的操作要先向用户确认
- 本目录内所有文件都是可信交付物

## 第一步：校验交付物（必须做）

```powershell
Get-FileHash .\ConfigReviewer-1.0.0-windows-x64-offline.zip -Algorithm SHA256
```

期望值与 `ConfigReviewer-1.0.0-windows-x64-offline.zip.sha256.txt` 内容一致（忽略大小写）。
不一致说明介质损坏，停止并告知用户重新拷贝，不要继续。

## 第二步：判断走哪条路线

问用户一句：「你是要直接安装使用，还是要修改源码重新编译？」

- **直接安装使用** → 路线 A
- **要改代码重新编译** → 路线 B
- 用户没说清，默认走 A（更快、风险更低）

---

## 路线 A：安装使用

1. 解压 `ConfigReviewer-1.0.0-windows-x64-offline.zip`
2. 包内有 `ConfigReviewer_1.0.0_x64-setup.exe`，双击安装（内置 WebView2 离线安装器，不需要联网）
3. 也可以直接用包内的 `config-reviewer.exe` 免安装运行，但目标机需已有 WebView2
4. 打开应用 → 左侧「模型与运行」→ 填三项：
   - Base URL（通常含 `/v1`，例如 `http://网关地址:端口/v1`）
   - 模型标识（网关提供的模型名）
   - API Key
5. 勾选「允许内网 HTTP」（如果网关是 http）
6. 点「测试连接」，显示「连接正常：可用」即完成
7. 完整操作说明在包内 `安装与兼容性说明.md`

**不需要**依赖包，路线 A 到此结束。

---

## 路线 B：修改源码重新编译

### B1. 解压

1. 从主包取出 `ConfigReviewer-1.0.0-source.zip`，解压到**短路径**，例如 `D:\Reviewer`
   （不要放桌面或含中文/空格的深路径，Rust 编译路径过长会失败）
2. 解压 `ConfigReviewer-1.0.0-windows-x64-source-offline.zip`（本目录内），把里面的
   `.offline` 目录和 `.cargo\config.toml` 合并进 `D:\Reviewer`
   - 如果本目录没有这个依赖包，告知用户：需要它才能离线编译

### B2. 检查环境

在 `D:\Reviewer` 执行以下命令，逐项判断：

```powershell
[Environment]::Is64BitOperatingSystem
(Get-CimInstance Win32_OperatingSystem).BuildNumber    # 需 ≥ 18363
node -v                                                # 需 22.x
npm -v
cargo -v                                               # 需 ≥ 1.80
rustc -vV                                              # host 须含 x86_64-pc-windows-msvc
where cl
Test-Path .offline/cargo-vendor                        # 须 True
Test-Path .offline/npm-cache                           # 须 True
Get-PSDrive -PSProvider FileSystem | % { $_.Name + ' ' + [math]::Round($_.Free/1GB,1) + 'GB' }
```

`cl` 找不到时再查 Visual Studio：

```powershell
& "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -latest -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
```

**任一项不满足时不要硬编译**，按下节处理。

### B3. 编译

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\build-and-run.ps1 -Test -Run
```

- `-Test` 会先跑 TypeScript 检查和 93 项 Rust 回归测试
- `-Run` 编译成功后自动启动应用
- 产物：`src-tauri\target\x86_64-pc-windows-msvc\debug\config-reviewer.exe`
- 要优化版本（体积小、启动快）改用 `-Release`，编译更慢

**自己编译不产出安装程序**，只有 exe。要让别人安装，仍用路线 A 的 setup.exe。

### B4. 改代码后

改完重新执行 B3 命令即可。修改入口：

| 想改什么 | 看哪里 |
| --- | --- |
| 界面、交互、样式 | `src/App.tsx`、`src/App.css` |
| 前后端类型与调用 | `src/types.ts`、`src/api.ts`、`src-tauri/src/model.rs`、`commands.rs` |
| 文件扫描与解析 | `src-tauri/src/scan.rs`、`parse.rs`、`chunk.rs` |
| 模型网关、鉴权、流式 | `src-tauri/src/gateway.rs` |
| 规则、模板、配置 | `src-tauri/src/rules.rs`、`config.rs` |
| 结果、历史、导出 | `src-tauri/src/results.rs`、`store.rs`、`export.rs` |
| 回归测试 | `src-tauri/src/tests.rs` |

改 Rust 结构体时同步改 TypeScript 类型；保留 serde 默认值，避免破坏已有配置。

---

## 环境不满足时

| 缺什么 | 怎么办 |
| --- | --- |
| 缺 `.offline` 依赖包 | 找用户要 `ConfigReviewer-1.0.0-windows-x64-source-offline.zip` |
| 缺 Node / Rust / MSVC | 需要「完整离线开发包」（含工具链，数 GB），告知用户 |
| 有内网 npm/Cargo 镜像 | 可改用 `-Online` 参数跳过离线依赖：`build-and-run.ps1 -Test -Run -Online` |
| WebView2 缺失 | 运行路线 A 的 setup.exe 会一并安装，或单独装 WebView2 Runtime |
| 磁盘不足 15 GB | 清理后重试，或换盘符 |

不要尝试联网下载工具链——内网无外网。

## 安全约束

- 不把源码、配置、报告或任何本机信息上传到外部
- 不把真实 API Key 写入源码、配置文件、日志或报告
- 不修改用户已有的应用配置和历史数据目录 `%APPDATA%\com.gongfpp.configreviewer`
- 不执行 `reset --hard` 等破坏性 Git 操作
- 需要管理员权限时先征得用户同意

## 目录文件清单

| 文件 | 用途 |
| --- | --- |
| `ConfigReviewer-1.0.0-windows-x64-offline.zip` | 主交付包：安装程序 + 免安装 exe + 源码 + 说明书 |
| `...zip.sha256.txt` | 主包校验值 |
| `ConfigReviewer-1.0.0-windows-x64-source-offline.zip` | 源码 + 离线依赖（路线 B 必需） |
| `README.txt` | 人工阅读的部署说明 |
| `环境核查-prompt.md` | 环境检查清单（可单独发给其他 agent） |

## 完成标准

- 路线 A：应用能启动，测试连接显示「连接正常：可用」
- 路线 B：`build-and-run.ps1` 返回成功，生成 exe，应用能启动

完成后向用户报告：走了哪条路线、校验结果、编译/安装结果、以及任何未通过的检查项。
