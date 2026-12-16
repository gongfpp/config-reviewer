# 基础便携编译环境（开发包）

这个包解压后直接能离线编译，不需要安装 Node、Rust、Visual Studio 或任何系统组件，也不需要管理员权限（修改系统级东西时除外）。所有工具都在包内 `tools/` 下，环境变量只在当前 PowerShell 进程生效。

## 包含内容

- `tools/node/` — Node.js 22.23.3（node、npm）
- `tools/rust/` — Rust 1.99.0 独立工具链（rustc、cargo、标准库，面向 `x86_64-pc-windows-msvc`）
- `tools/msvc/` — MSVC x64 编译器与 Windows SDK 10.0.19041.0（cl、link、lib、rc 及头文件/库），**便携目录，无需安装**
- `.offline/` — 离线依赖：Cargo vendored crates、npm 缓存
- 全部源码（React/TypeScript + Rust）

## 使用

1. 整个目录放到短路径，例如 `D:\Reviewer`（路径尽量别带中文或空格）。
2. 直接双击 `2-build-test-run.cmd`，或在根目录运行 PowerShell：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\build-and-run.ps1 -Test -Run
```

这会：
- 自动加载包内 Node/Rust/MSVC 环境（`scripts/enter-portable-env.ps1`），不装任何东西
- 执行前端类型检查、Rust 93 项回归测试
- 离线编译并启动应用
- 产物：`src-tauri\target\x86_64-pc-windows-msvc\debug\config-reviewer.exe`

3. 改了源码后，再跑一次上面的命令即可重新编译。
4. 优化版：加 `-Release`（编译更慢，体积更小）。

运行编译出的 EXE 需要系统有 WebView2 Runtime；没有的话用主交付包里的安装程序（`ConfigReviewer_1.0.0_x64-setup.exe`）装一下即可。

## 改代码入口

| 想改什么 | 看哪里 |
| --- | --- |
| 界面、交互、样式 | `src/App.tsx`、`src/App.css` |
| 类型与调用 | `src/types.ts`、`src/api.ts`、`src-tauri/src/model.rs`、`commands.rs` |
| 扫描与解析 | `src-tauri/src/scan.rs`、`parse.rs`、`chunk.rs` |
| 模型网关、鉴权、流式 | `src-tauri/src/gateway.rs` |
| 规则、模板、配置 | `src-tauri/src/rules.rs`、`config.rs` |
| 结果、历史、导出 | `src-tauri/src/results.rs`、`store.rs`、`export.rs` |
| 回归测试 | `src-tauri/src/tests.rs` |

改 Rust 结构体时同步改 TypeScript 类型；保留 serde 默认值，避免破坏已有配置。

## 说明

- 全部依赖已随包提供；修改现有代码/界面/规则/提示词不需要联网，也不要执行 `npm install` 去下载新版本。
- 若新增第三方依赖，需在能联网的准备机更新离线依赖（npm cache / Cargo vendor）后再带进来。
- 不需要 `1-install-environment.cmd`；那个入口属于需要安装 VS 的大开发包。
