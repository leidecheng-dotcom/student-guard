# Design

## Context

全新项目，无既有代码约束。参考架构来自 `~/workspace/code/hook`（Tauri 2 + Rust workspace + React/TS + SQLite + ts-rs typed IPC + OpenSpec + 严格质量门 + macOS 交叉编译 Windows）。本地工具链已就绪：Rust 1.90、zig、makensis、cargo-xwin 0.22、windows-gnu/msvc target；缺 llvm-rc。逆向调研（docs/00）已确认展翅鸟功能行为与可复用轮子。管控执行仅 Windows 真实生效，macOS 仅开发预览。

## Goals / Non-Goals

**Goals:**
- exe 体积小、性能好（Tauri 系统 WebView2）。
- 最大化复用成熟 crate，最少自有代码；纯逻辑可单测。
- 前后端 typed IPC 契约同步校验。
- OpenSpec strict + clippy deny + cargo test 全绿。
- macOS 可开发预览，Windows 交叉编译产出 exe。

**Non-Goals:**
- AI 反黄图像识别、路由级过滤、Android 管控。
- 完整脱壳展翅鸟加密主引擎（独立课题，非复刻必需）。
- macOS/Linux 上的真实管控执行。

## Decisions

### D1 架构：Tauri 2 + Rust workspace + React/TS + Vite
镜像 hook。workspace 成员：`crates/guard-core`（纯逻辑 + ts-rs 类型）、`crates/guard-store`（rusqlite 持久化）、`apps/desktop/src-tauri`（Tauri 命令 + 守护引擎）、`packages/ipc-contract`（生成 TS）。理由：小体积、高性能、类型安全、与参考项目一致。备选 Electron 因体积/性能被否。

### D2 复用轮子映射
- 进程枚举/终止：`sysinfo`。
- 活动窗口/标题：`active-win-pos-rs`。
- 截屏：`xcap`（screenshots 继任者）。
- 持久化：`rusqlite`（bundled SQLite，免系统依赖）。
- 关机/锁屏/BlockInput：`windows` crate（Win32）。
- 外壳：Tauri 插件 autostart / single-instance / global-shortcut / notification。
- 网址采集：读 Chrome/Edge `History` SQLite（先复制再读，避免锁），`rusqlite` 解析；活 URL 辅以 UIA（P2）。
理由：均为高下载量成熟库，避免重复造。

### D3 使用时长模型借鉴 ActivityWatch
活动窗口轮询产生心跳事件，相邻同 app/title 心跳合并为一段；AFK（无键鼠输入超阈值）时段剔除。纯逻辑在 guard-core，Rust 单测覆盖合并/AFK/跨日/跨午夜。备选引入 aw-server-rust 会带入额外服务进程，否（保持单进程轻量）。

### D4 平台抽象层
`guard-core` 定义 trait（ProcessLister/Killer/ScreenCapturer/UrlSource/SystemActions），Windows 实现真实命令，macOS 实现模拟/开发版。纯调度与规则逻辑与平台无关，可在 macOS `cargo test`。理由：可测试 + 跨平台开发。

### D5 调度与规则纯逻辑
时段判定（7×48 网格 + 跨午夜）、每日累计、视力休息倒计时、白/黑名单匹配 + 系统进程保护 + 宽限期，全部为 guard-core 纯函数/结构体，注入时钟便于单测。

### D6 锁屏遮罩
全屏、无边框、置顶、不可关闭的 Tauri 窗口覆盖；Windows 可选 `BlockInput`（需管理员）增强。休息遮罩带倒计时。理由：无需驱动即可视觉阻断；真实输入阻断为 P2 增强。

### D7 安全与存储
密码 argon2/sha256 哈希；`unsafe_code=forbid`（Rust 层，Win32 调用经 windows crate 安全封装）；敏感记录不进诊断日志；SQLite + 截屏 JPEG 落 userData；离线优先无 CDN。

### D8 交叉编译
优先 `cargo-xwin`（x86_64-pc-windows-msvc），fallback `cargo-zigbuild`（x86_64-pc-windows-gnu）+ zig + llvm-rc + makensis（NSIS）。Tauri bundle nsis/portable。理由：参考 hook 已验证路径。

### D9 质量门
`cargo fmt --check`、`cargo clippy -D warnings`（pedantic warn）、`cargo test --workspace`、ts-rs `verify:ipc`、`openspec validate --all --strict`、前端 `tsc`/vitest。

## Risks / Trade-offs

- **R1 Windows 运行时不可在 macOS 实测**：进程终止/截屏/关机/锁屏的真实行为需 Windows 验收。缓解：纯逻辑单测 + 平台 trait 模拟 + 明确 Windows 手动验收清单（docs/03）。
- **R2 交叉编译复杂度**：WebView2/NSIS 资源编译可能踩坑（openssl/llvm-rc）。缓解：先 `dir`/`portable` 目标验证，再 NSIS；备 xwin 与 zigbuild 双路径。
- **R3 进程终止安全**：误杀系统进程会崩系统。缓解：硬编码受保护系统进程集 + 永不杀自身 + 单测覆盖。
- **R4 HTTPS 网址**：History 库含完整 URL（浏览器已解密记录），故网址日志可行；实时网络层过滤非本期目标。
- **R5 截屏权限**：macOS 需屏幕录制权限（开发预览）；Windows 无需特殊权限。
- **R6 体积目标**：Tauri + bundled SQLite + xcap 仍远小于 Electron；NSIS 安装包目标 < 15MB。