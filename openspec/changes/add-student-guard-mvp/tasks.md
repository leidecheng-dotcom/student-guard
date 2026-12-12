# Tasks

## 1. 脚手架与工具链

- [x] 1.1 建立 Rust workspace（Cargo.toml + crates/guard-core + crates/guard-store + apps/desktop/src-tauri）与 pnpm workspace（apps/desktop + packages/ipc-contract），验证 `cargo metadata` 与 `pnpm -r list` 成功
- [x] 1.2 初始化 Tauri 2 应用骨架（tauri.conf.json/build.rs/capabilities/main.rs/lib.rs）与 Vite+React+TS 前端，验证前端 `vite build` 与后端 `cargo build` 成功
- [x] 1.3 固定依赖版本（tauri/sysinfo/active-win-pos-rs/xcap/rusqlite/serde/chrono），验证 `cargo build --workspace` 与 `pnpm install` 成功
- [x] 1.4 配置质量门脚本（fmt/clippy/test/check:spec）与 rust-toolchain.toml（stable 1.100），验证 `cargo clippy` 通过

## 2. guard-core 纯逻辑 + 单测

- [ ] 2.1 定义配置与规则类型（Config/AppRule/Mode/Schedule 7×48）+ ts-rs 导出，验证类型序列化往返通过（类型与 serde 往返已完成；ts-rs 导出待 5.1 一并做）
- [x] 2.2 实现时段判定（parse_hm/within_schedule 跨午夜）+ 单测，验证边界（00:00/23:59/跨午夜/空时段）用例通过
- [x] 2.3 实现 Scheduler（每日累计/上限/视力休息倒计时/独立开关/注入时钟）+ 单测，验证达上限锁屏/关机、休息触发与解锁、未启用不干预、跨日重置用例通过
- [x] 2.4 实现白/黑名单匹配 + 系统进程保护 + 宽限期判定纯逻辑 + 单测，验证非白名单终止判定、系统进程豁免、宽限期内退出不再杀用例通过
- [x] 2.5 实现 ActivityWatch 式心跳合并 + AFK 剔除纯逻辑 + 单测，验证相邻同 app 合并、AFK 不计时长用例通过

## 3. guard-store 持久化 + 测试

- [x] 3.1 rusqlite schema 与迁移（config/app_rule/usage_event/url_log/screenshot/enforce_event），验证迁移幂等且 `cargo test -p guard-store` 建表通过
- [x] 3.2 各表 CRUD + 保留期清理 + 倒序/过滤查询 + 单测，验证增删查、过期清理、关键词过滤用例通过
- [x] 3.3 密码哈希存取（不明文）+ 单测，验证存储仅哈希、校验正确/错误用例通过

## 4. 平台执行层 + 测试

- [x] 4.1 定义平台 trait（ProcessLister/Killer/ScreenCapturer/SystemActions）+ macOS 真实实现，验证 `--selftest` 在 macOS 跑通（进程662/截屏313KB/网址1000）
- [x] 4.2 Windows 进程枚举/终止（sysinfo）+ 受保护集，验证 Windows 目标编译通过（GNU+zigbuild，交互自检 process=317）
- [x] 4.3 Windows 截屏（xcap）+ JPEG 落盘 + 索引，验证 Windows 交互会话截屏 520KB
- [x] 4.4 网址采集（复制 Chrome/Edge History 再 rusqlite 读 urls 表）+ 去重，验证 macOS 与 Windows 均读取真实浏览器历史（1017 条）且单测去重通过
- [x] 4.5 Windows 系统动作（shutdown/lock，Command），验证 Windows 目标编译通过

## 5. Tauri 命令 + IPC 契约 + 守护集成

- [ ] 5.1 注册 Tauri 命令（config/rules/usage/url/screenshot/auth/selftest）+ ts-rs 生成 packages/ipc-contract，验证命令注册编译通过（命令已注册；ts-rs 契约生成待补）
- [x] 5.2 守护引擎循环（进程管控+调度+截屏+网址采集 tick）接入 store 与平台层，验证引擎编译通过、headless 模式只记录不执行
- [x] 5.3 锁屏/休息遮罩窗口（全屏置顶不可关）+ 倒计时 IPC，验证遮罩窗口构建与 lock-info 事件接线

## 6. React 管理面板 UI

- [x] 6.1 面板骨架 + 密码门禁页 + 导航（状态/应用/时间/网址/截屏/设置），验证 `tsc && vite build` 通过、前端测试通过
- [x] 6.2 应用规则编辑（白/黑名单、宽限期、启用）+ 当前进程视图，验证组件构建通过
- [x] 6.3 时间管控 UI（每日上限/时段/视力保护开关）+ 使用时长展示，验证组件构建通过
- [x] 6.4 网址查看器（倒序/过滤/导出）+ 截屏浏览器（缩略图/单张），验证组件构建通过

## 7. 外壳

- [x] 7.1 托盘 + 单实例 + 开机自启插件接入，验证编译通过（运行时待 Windows 验收）
- [x] 7.2 隐藏运行 + 全局热键 Ctrl+Alt+B 调出面板，验证热键注册接线
- [x] 7.3 配置/记录重启保留（SQLite userData）+ 离线优先（无 CDN），验证持久化接线

## 8. 集成验收与 Windows 打包

- [x] 8.1 全质量门：`cargo test --workspace`(27) + `cargo clippy` + 前端 test(2) + `openspec validate --all --strict` 全绿
- [x] 8.2 macOS 交叉编译 Windows（GNU+cargo-zigbuild+llvm-rc，--features custom-protocol），产出 PE32+ x86-64 exe + **NSIS 安装包 StudentGuard_0.1.0_x64-setup.exe（9.2MB，含 WebView2Loader.dll）**
- [x] 8.3 部署到 Windows 测试机（便携 + NSIS 静默安装到 Program Files）跑平台自检全过 + GUI 渲染确认；网址实时阻断（hosts sinkhole）+ 托盘切换崩溃修复（主线程 marshalling）已部署

## 9. 锁屏缓冲倒计时 + 单次使用（本轮）

- [x] 9.1 Config 增 lock_warn_sec（默认 20）；引擎 Lock 分支先经缓冲倒计时（全屏透明点击穿透窗、屏幕中央 240px 大字）再锁屏；Allow/家长模式重置缓冲；Countdown.tsx + 路由 + 样式，验证编译/构建
- [x] 9.2 Config 增 session_end_ts（持久化）；Scheduler 单次到期锁定、会话内独立覆盖每日/时段管控放行；session_remaining_sec helper + 单测（到期/覆盖时段/剩余/取消）
- [x] 9.3 set_session/clear_session 门禁命令 + 注册；前端 TimeTab 单次使用卡片（设定时长/快捷/取消/剩余）、HUD/顶栏优先单次剩余、SettingsTab 缓冲秒数，验证 tsc+build
- [x] 9.4 usage-time-control 规格补「锁屏前缓冲倒计时」「单次使用临时管控」；质量门（cargo test 34/clippy/前端 build+test/openspec strict）全绿；重编 NSIS 部署 + 修正自启指向安装版 + 安装版自检