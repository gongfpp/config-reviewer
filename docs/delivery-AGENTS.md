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

本目录提供**基础便携编译环境** `ConfigReviewer-1.0.0-windows-x64-dev-env-lite.zip`（约 598 MB）：已包含源码、离线依赖（npm 缓存 + Cargo vendor）和完整便携工具链（Node 22.23.3、Rust 1.99.0、MSVC x64 cl/link/lib + Windows SDK 10.0.19041.0）。解压即用，**不需要安装 Node、Rust、Visual Studio，不需要管理员权限，也不需要腾出 15GB 空间或安装任何系统组件**。

### B1. 解压

把 `ConfigReviewer-1.0.0-windows-x64-dev-env-lite.zip` 解压到短路径，例如 `D:\Reviewer`（路径尽量别带中文/空格）。目录内已有完整源码、`tools/` 便携工具链、`.offline/` 离线依赖，以及 `使用说明.md` 和 `AGENTS.md`。

（如果目录里只有旧的 `ConfigReviewer-1.0.0-windows-x64-source-offline.zip`，那是没有工具链的源码包，需要上面这个 dev-env-lite 包才能离线编译。）

### B2. 直接编译

在 `D:\Reviewer` 执行：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\build-and-run.ps1 -Test -Run
```

脚本会自动检测并加载 `scripts/enter-portable-env.ps1`（只设置当前 PowerShell 进程的环境变量，把 PATH/INCLUDE/LIB 指向包内 `tools/`，不修改系统），然后：
- 运行前端类型检查与全部 Rust 回归测试
- 离线执行 `npm ci`（用 `.offline/npm-cache`）和 `cargo` 测试/编译（用 `.offline/cargo-vendor`）
- 编译并启动应用

- 产物：`src-tauri\target\x86_64-pc-windows-msvc\debug\config-reviewer.exe`
- 优化版：追加 `-Release`（编译更慢、体积更小）
- 也可双击根目录 `2-build-test-run.cmd`

### B3. 改代码后

改完重新执行上面的命令即可。修改入口：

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

**自己编译不产出安装程序**，只有 exe。要让别人安装，仍用路线 A 的 setup.exe。

---

## 环境不满足时

| 情况 | 怎么办 |
| --- | --- |
| 缺工具链（没有 Node/Rust/MSVC 或不想装） | 用本目录的 `ConfigReviewer-1.0.0-windows-x64-dev-env-lite.zip`，解压即编译 |
| 只拿到源码和 `.offline`、没有工具链 | 找用户要 dev-env-lite 便携工具链包（放在源码同一目录解压合并） |
| 缺 `.offline` 依赖 | 用 dev-env-lite 包（已含 `.offline`），或在有依赖的 `source-offline` 包中取 |
| WebView2 缺失 | 运行路线 A 的 setup.exe 会一并安装 WebView2，或单独装 WebView2 Runtime |
| 有内网 npm/Cargo 镜像 | 可用 `-Online` 参数跳过离线依赖：`build-and-run.ps1 -Test -Run -Online` |

不要在无外网环境尝试下载工具链；dev-env-lite 包已自带全部所需工具。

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
| `ConfigReviewer-1.0.0-windows-x64-dev-env-lite.zip` | **基础便携编译环境**（源码 + 离线依赖 + Node/Rust/MSVC 工具链，路线 B 推荐） |
| `ConfigReviewer-1.0.0-windows-x64-source-offline.zip` | 旧版源码 + 离线依赖（无工具链） |
| `README.txt` | 人工阅读的部署说明 |
| `环境核查-prompt.md` | 环境检查清单（可单独发给其他 agent） |

## 完成标准

- 路线 A：应用能启动，测试连接显示「连接正常：可用」
- 路线 B：`build-and-run.ps1` 返回成功，生成 exe，应用能启动

完成后向用户报告：走了哪条路线、校验结果、编译/安装结果、以及任何未通过的检查项。
