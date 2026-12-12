# Proposal

## Why

家长/教师需要在自有或获授权设备上管控学生的电脑使用（允许哪些应用、能用多久、访问了哪些网址、屏幕留痕）。商业方案「展翅鸟家长控制」功能成熟但闭源、体积大、含专有 AI 反黄模块。本变更借鉴其功能设计与 ActivityWatch 数据模型，复用成熟 Rust crate，自建一个 Tauri 2 桌面应用：exe 体积小、性能好、代码自有且先进，OpenSpec 驱动设计/开发/测试验收。

## What Changes

- 新建 Tauri 2 + Rust workspace + React/TS + SQLite 桌面应用 `StudentGuard`，macOS 交叉编译 Windows exe。
- 新增应用进程管控：白名单模式（仅允许列表内应用）/黑名单模式（终止禁止进程），系统进程保护，宽限期，终止留痕。
- 新增使用时间管控：每日时长上限、允许时段、视力保护强制休息，超限锁屏遮罩/自动关机；活动窗口心跳 + AFK 剔除统计时长。
- 新增网址记录：周期采集 Chrome/Edge 历史网址，去重入库，密码保护查看，保留期清理，导出。
- 新增定时截屏：xcap 按间隔（≥60s）抓屏存 JPEG，索引入库，密码保护浏览，保留期清理。
- 新增监护人认证与外壳：密码哈希门禁、系统托盘、单实例、开机自启、隐藏运行 + 全局热键 Ctrl+Alt+B、本地持久化。
- 复用轮子：sysinfo（进程）、active-win-pos-rs（活动窗口）、xcap（截屏）、rusqlite（存储）、Tauri 插件、windows crate（关机/锁屏）。
- 建立质量门：`unsafe_code=forbid`、clippy deny、cargo test、ts-rs typed IPC 校验、`openspec validate --all --strict`。

## Capabilities

### New Capabilities

- `app-whitelist` — 应用进程允许/禁止管控与系统进程保护。
- `usage-time-control` — 使用时长/时段/视力保护管控与强制动作。
- `url-logging` — 网址采集、查看、保留与导出。
- `screen-recording` — 定时截屏、浏览与保留。
- `guardian-auth` — 监护人密码与面板/查看器门禁。
- `guard-shell` — 托盘/单实例/自启/热键/隐藏/持久化外壳与 IPC 契约。

### Modified Capabilities

（无——全新项目，无既有 spec。）

## Impact

- 新增代码：`apps/desktop/src-tauri`（Tauri 命令 + 守护引擎）、`crates/guard-core`（纯逻辑 + ts-rs 类型）、`crates/guard-store`（rusqlite）、`apps/desktop/src`（React UI）、`packages/ipc-contract`（生成 TS）。
- 依赖：tauri 2、sysinfo、active-win-pos-rs、xcap、rusqlite(bundled)、windows crate、tauri 插件（autostart/single-instance/global-shortcut/notification）、React/Vite/TS。
- 工具链：Rust 1.90、cargo-xwin/cargo-zigbuild + zig + makensis（Windows 交叉编译）。
- 数据：userData 下 SQLite（config/app_rule/usage_event/url_log/screenshot/enforce_event）+ 截屏 JPEG。
- 合规：仅监护人/管理者授权设备，被监控者知情；不复制展翅鸟受保护代码，不复刻专有 AI 反黄。