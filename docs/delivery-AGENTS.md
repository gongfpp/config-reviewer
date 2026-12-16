# 配置评审台 1.0.0 — 内网交付包（给内网 agent）

你在内网 Windows x64 机器上，本目录是离线交付文件夹。按本文件执行，不需要联网。

## 文件

- `ConfigReviewer-1.0.0-windows-x64-dev-env-lite.zip` — 基础便携开发包（598 MB）：源码 + 离线依赖 + 便携工具链（Node 22.23.3、Rust 1.99.0、MSVC x64 + Windows SDK 10.0.19041.0）。解压即用，**无需安装 Node/Rust/Visual Studio，无需管理员权限**。
- `ConfigReviewer-1.0.0-windows-x64-dev-env-lite.zip.sha256.txt` — 上述包的 SHA256。
- `ConfigReviewer-1.0.0-windows-x64-offline.zip` — 安装包（含安装 EXE、免安装 exe、WebView2 离线安装器、完整说明书）。仅在需要给别人安装或安装 WebView2 时使用。
- `ConfigReviewer-1.0.0-windows-x64-offline.zip.sha256.txt` — 上述包的 SHA256。

## 第一步：校验（必做）

```powershell
Get-FileHash .\ConfigReviewer-1.0.0-windows-x64-dev-env-lite.zip -Algorithm SHA256
```

结果应与 `ConfigReviewer-1.0.0-windows-x64-dev-env-lite.zip.sha256.txt` 一致（忽略大小写）。不一致则停止，告知用户介质损坏、重新拷贝。

## 第二步：编译与二次开发（默认任务）

1. 解压 `ConfigReviewer-1.0.0-windows-x64-dev-env-lite.zip` 到短路径，例如 `D:\Reviewer`（不要放在桌面、中文或含空格的深路径）。
2. 进入 `D:\Reviewer`，执行：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\build-and-run.ps1 -Test -Run
```

该脚本固定流程：
- 自动检测并加载便携环境 `scripts/enter-portable-env.ps1`（只在当前 PowerShell 进程设置 PATH/INCLUDE/LIB，指向包内 `tools\`，不修改系统环境，不联网）
- 运行前端类型检查与全部 Rust 回归测试
- 用包内 `.offline\npm-cache` 和 `.offline\cargo-vendor` 离线安装依赖、编译
- 启动应用

产物：`D:\Reviewer\src-tauri\target\x86_64-pc-windows-msvc\debug\config-reviewer.exe`

也可直接双击 `D:\Reviewer\2-build-test-run.cmd`。优化版追加 `-Release`：
```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\build-and-run.ps1 -Test -Release
```
自己编译只生成 exe，不生成安装程序。

包内还有 `AGENTS.md` 和 `使用说明.md`（在解压后的根目录），内容与编译、改代码入口一致。

## 第三步：改代码

修改源码后重复第二步命令即可重新编译。常见入口：

| 改动目标 | 文件 |
| --- | --- |
| 界面/交互/样式 | `src/App.tsx`、`src/App.css` |
| 前后端类型与调用 | `src/types.ts`、`src/api.ts`、`src-tauri/src/model.rs`、`commands.rs` |
| 文件扫描与解析 | `src-tauri/src/scan.rs`、`parse.rs`、`chunk.rs` |
| 网关/鉴权/流式 | `src-tauri/src/gateway.rs` |
| 规则/模板/配置 | `src-tauri/src/rules.rs`、`config.rs` |
| 结果/历史/导出 | `src-tauri/src/results.rs`、`store.rs`、`export.rs` |
| 回归测试 | `src-tauri/src/tests.rs` |

改 Rust 结构体同步改 TypeScript 类型；保留 serde 默认值。不要执行联网的 `npm install` 或下载新依赖；新增第三方依赖需先在能联网的机器更新离线依赖包。

## 路线 A（仅安装使用）

若用户明确只要安装使用、不编译：
1. 解压 `ConfigReviewer-1.0.0-windows-x64-offline.zip`
2. 运行 `ConfigReviewer_1.0.0_x64-setup.exe`（内置 WebView2 离线安装器，无需联网）
3. 打开应用 →「模型与运行」填 Base URL、模型名、API Key → 勾选允许内网 HTTP（若需要）→「测试连接」，显示「连接正常：可用」即完成
4. 详细操作见包内 `安装与兼容性说明.md`

运行编译出的 exe 需要目标机已安装 WebView2 Runtime；若缺失，用路线 A 的 setup.exe 安装即可。

## 完成后报告给用户

- 校验结果（通过/不通过）
- 是否编译成功，生成的 exe 路径
- 应用是否启动成功
- 若有失败，给出实际报错文本

## 约束

- 离线操作，不访问外网，不上传源码/配置/报告
- 不把 API Key 写入源码、日志或报告
- 不修改系统全局环境变量和已有用户数据 `%APPDATA%\com.gongfpp.configreviewer`
- 不执行 `reset --hard` 或删除用户文件
