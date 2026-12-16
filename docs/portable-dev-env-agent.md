# 配置评审台 1.0.0 — 基础便携编译环境（AGENTS）

你在一个已解压的离线 Windows 开发目录里。目录已经包含全部源码、离线依赖和便携编译工具，**不需要安装任何东西**，直接用包内工具就能编译和二次开发。

## 直接编译

在源码根目录（本文件所在目录）执行：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\build-and-run.ps1 -Test -Run
```

`scripts/build-and-run.ps1` 会自动检测 `tools/msvc/bin/cl.exe` 并加载便携环境 `scripts/enter-portable-env.ps1`（设置 Node/Rust/MSVC/SDK 的 PATH 与 INCLUDE/LIB，仅在当前进程生效），然后执行前端类型检查、Rust 回归测试、离线编译并启动应用。

- 编译产物：`src-tauri\target\x86_64-pc-windows-msvc\debug\config-reviewer.exe`
- 优化构建：追加 `-Release`（更慢，体积更小）
- 不需要运行 `1-install-environment.cmd`（那是完整 VS 安装方案，这里不用）
- 不要调用全局 `rustup`、`cargo` 或 `npm install` 去联网下载

## 改代码后重新编译

改完源码再次执行上面的命令即可。也可以双击根目录 `2-build-test-run.cmd`。

修改入口：

| 想改什么 | 看哪里 |
| --- | --- |
| 界面、交互、样式 | `src/App.tsx`、`src/App.css` |
| 前后端类型与调用 | `src/types.ts`、`src/api.ts`、`src-tauri/src/model.rs`、`commands.rs` |
| 扫描与解析 | `src-tauri/src/scan.rs`、`parse.rs`、`chunk.rs` |
| 网关、鉴权、流式 | `src-tauri/src/gateway.rs` |
| 规则、模板、配置 | `src-tauri/src/rules.rs`、`config.rs` |
| 结果、历史、导出 | `src-tauri/src/results.rs`、`store.rs`、`export.rs` |
| 回归测试 | `src-tauri/src/tests.rs` |

改 Rust 结构体时同步改 TypeScript 类型；保留 serde 默认值，避免破坏旧配置。

## 包里有什么

- `tools/node/`：Node.js 22.23.3
- `tools/rust/`：Rust 1.99.0 独立工具链（x86_64-pc-windows-msvc）
- `tools/msvc/`：便携 MSVC x64 编译器 + Windows SDK 10.0.19041.0（cl/link/lib/rc、头文件和库）
- `.offline/`：离线依赖（Cargo vendor、npm 缓存）和 Cargo 源替换配置
- 完整源码

## 环境不满足时

- 运行应用需要 WebView2 Runtime；若目标机没有，用主交付包的 `ConfigReviewer_1.0.0_x64-setup.exe` 安装（内置离线安装器）。
- 新增第三方依赖（改 package.json/Cargo.toml）需要先在联网准备机更新离线依赖，不能在断网环境下载。
- 编译报错时先看是否使用了包内工具：执行 `.\scripts\enter-portable-env.ps1` 后 `where cl.exe`、`where cargo.exe`、`where node.exe` 应指向本目录的 `tools\`。

## 安全约束

- 不把源码、配置或报告上传到外部
- 不把 API Key 写入源码、日志或报告
- 不自动修改全局系统环境变量或系统 PATH；一切只在当前 PowerShell 进程生效
- 不修改已有用户数据目录 `%APPDATA%\com.gongfpp.configreviewer`

## 完成标准

`build-and-run.ps1` 成功退出且生成 `src-tauri\target\x86_64-pc-windows-msvc\debug\config-reviewer.exe`，应用可启动。完成后报告：检查结果、编译产物路径、遇到的错误（如有）。
