# 01 — 产品需求（StudentGuard 学生模式管控）

> 自建实现，借鉴展翅鸟家长控制功能设计与 ActivityWatch 数据模型，复用成熟 Rust crate。
> 合规前提：仅用于监护人/管理者自有或获授权设备，被监控者知情。不复刻专有 AI 反黄识别。

## 1. 产品定位

Windows 桌面管控应用（Tauri 2 + Rust + React/TS + SQLite），macOS 交叉编译 exe。家长/教师设定规则，后台守护进程执行管控，密码保护的管理面板配置与查看记录。exe 体积小、性能好（系统 WebView2）。

## 2. 范围与优先级

- **P0（MVP，用户四大目标 + 必需支撑）**：应用白名单、使用时间管控、网址记录、定时截屏、监护人密码、托盘后台。
- **P1（完善）**：7×48 时段网格 UI、隐藏运行+热键、日志保留期自动清理、记录导出、开机自启、单实例。
- **P2（增强，借鉴展翅鸟）**：网址白/黑名单过滤、禁止时段断网、游戏进程自动识别、违禁网址视图、幻灯片回放。
- **非目标**：AI 反黄图像识别、路由级过滤、Android/macOS 管控执行（仅 Windows 执行管控；macOS 仅开发预览）。

## 3. 功能需求

### FR-1 应用白名单（P0）
- FR-1.1 维护应用规则列表，每条含匹配键（进程名/路径，不区分大小写）与模式（allow/deny）。
- FR-1.2 支持「白名单模式」：仅允许列表内应用运行，非白名单进程在宽限期（默认 5s，可配）后终止。
- FR-1.3 支持「黑名单模式」：终止列表内禁止进程（对应展翅鸟游戏/聊天限制）。
- FR-1.4 **系统进程保护**：永不终止操作系统关键进程（csrss/winlogon/services/explorer 等），永不终止守护自身。
- FR-1.5 每条规则可绑定 7×48 时段网格（P1），仅在禁止时段执行终止。
- FR-1.6 终止动作记录事件（时间、进程名、pid、原因）供查看。
- 验收：白名单模式下启动非白名单应用→宽限期后被终止且事件留痕；系统进程不受影响。

### FR-2 使用时间管控（P0）
- FR-2.1 每日累计使用时长上限（分钟，0=不限），超限触发锁屏遮罩或自动关机（可配）。
- FR-2.2 允许上网/使用时段（P0 用每日时间窗；P1 升级 7×48 网格），禁止时段锁屏。
- FR-2.3 视力保护：每使用 N 分钟强制休息 M 分钟（遮罩倒计时）。
- FR-2.4 使用时长统计借鉴 ActivityWatch：活动窗口心跳合并 + AFK（空闲）剔除。
- FR-2.5 各子功能独立启用开关（对应展翅鸟「启动…功能」）。
- FR-2.6 跨午夜时段正确判定；按自然日重置累计。
- 验收：达上限→锁屏/关机；休息触发→遮罩倒计时结束自动解锁；空闲不计入使用时长。

### FR-3 网址记录（P0）
- FR-3.1 周期采集浏览器访问网址（Chrome/Edge History SQLite 为主），记录 url/title/访问时间/浏览器。
- FR-3.2 去重（同 url+访问批次），按时间倒序查看，支持按日期/关键词过滤。
- FR-3.3 保留天数可配，过期自动清理（P1）。
- FR-3.4 导出为文本/CSV（P1）。
- FR-3.5 密码保护查看。
- 验收：访问网页后→记录出现含 url/title/时间；过期记录被清理；导出文件含记录。

### FR-4 定时截屏（P0）
- FR-4.1 按间隔（**最小 60s**，对应展翅鸟）用 xcap 抓取全屏，存 JPEG。
- FR-4.2 保留天数可配，过期自动删除（P1）。
- FR-4.3 密码保护浏览器：缩略图网格 + 单张查看（P1 幻灯片回放/另存）。
- FR-4.4 启用开关；截屏索引入库（时间、文件路径、尺寸）。
- 验收：启用后按间隔生成 JPEG；浏览器可查看；过期文件被删。

### FR-5 监护人认证与外壳（P0/P1）
- FR-5.1 监护人密码（哈希存储），打开管理面板/查看器前校验（P0）。
- FR-5.2 系统托盘图标，单击调出面板；后台守护持续运行（P0）。
- FR-5.3 单实例（tauri-plugin-single-instance）（P1）。
- FR-5.4 开机自启（tauri-plugin-autostart）（P1）。
- FR-5.5 隐藏运行（隐藏托盘/提示/快捷方式）+ 全局热键 **Ctrl+Alt+B** 调出面板（P1，对应展翅鸟）。
- FR-5.6 配置/日志本地持久化（SQLite + userData），离线优先，无 CDN。
- 验收：无密码不能进面板；托盘调出；热键调出；重启后规则与记录保留。

## 4. 非功能需求

- NFR-1 体积：Windows exe 显著小于 Electron（Tauri 系统 WebView2，目标安装包 < 15MB）。
- NFR-2 性能：守护轮询低 CPU（活动窗口/进程轮询间隔可配，默认 2–5s）；截屏不阻塞 UI。
- NFR-3 安全：`unsafe_code=forbid`（Rust 层）；密码哈希；敏感记录不进普通诊断日志；本地优先。
- NFR-4 跨平台开发：macOS 可 `tauri dev` 预览 UI 与纯逻辑；管控执行仅 Windows 真实生效，macOS 模拟。
- NFR-5 可测试：纯逻辑（调度/规则/时段）Rust 单测；IPC 契约 ts-rs 生成+校验；OpenSpec strict 校验。
- NFR-6 先进性：Tauri 2 / Rust 2024 edition / React+TS / Vite；依赖版本固定（参考 hook）。

## 5. 数据模型（借鉴 ActivityWatch，简化）

- `config`：规则与开关（单行 JSON 或键值）。
- `app_rule`：id, match_key, mode(allow/deny), schedule(JSON 7×48), enabled。
- `usage_event`：id, ts, app, title, duration_sec, afk（心跳合并后）。
- `url_log`：id, ts, url, title, browser, blocked。
- `screenshot`：id, ts, path, width, height。
- `enforce_event`：id, ts, kind(kill/lock/shutdown/break), target, reason。

## 6. 复用映射（不重复造）

| 需求 | 复用轮子 |
|---|---|
| 进程枚举/终止 FR-1 | sysinfo |
| 活动窗口/使用时长 FR-2 | active-win-pos-rs + ActivityWatch 心跳/AFK 模型 |
| 截屏 FR-4 | xcap |
| 持久化 | rusqlite (bundled) |
| 网址采集 FR-3 | 浏览器 History SQLite + browser-url/UIA（辅） |
| 外壳 FR-5 | Tauri 2 + 插件 autostart/single-instance/global-shortcut/notification |
| 关机/锁屏/BlockInput | windows crate |
| 框架/打包 | Tauri 2 + cargo-xwin/cargo-zigbuild |