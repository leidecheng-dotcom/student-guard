# 03 — 实施、测试与验收计划

> 任务分解权威见 `openspec/changes/add-student-guard-mvp/tasks.md`（8 组，每项含验证方法）。本文定义测试分层与 Windows 手动验收清单。

## 实施顺序（依赖驱动）

1. 脚手架与工具链（workspace + Tauri + Vite/React + 依赖固定 + 质量门）
2. guard-core 纯逻辑 + 单测（类型/时段/调度/规则/心跳）
3. guard-store 持久化 + 单测（schema/CRUD/清理/密码）
4. 平台执行层 + 测试（trait + macOS 模拟 + Windows 实现编译验证）
5. Tauri 命令 + IPC 契约 + 守护集成
6. React 管理面板 UI
7. 外壳（托盘/单实例/自启/热键/隐藏/持久化）
8. 集成验收 + Windows 打包

## 测试分层

| 层 | 工具 | 覆盖 | 运行环境 |
|---|---|---|---|
| 纯逻辑单测 | cargo test | 时段/调度/规则匹配/系统保护/宽限/心跳合并/AFK | macOS/Linux |
| 持久化单测 | cargo test + rusqlite 内存库 | schema/CRUD/清理/密码哈希 | macOS/Linux |
| 平台契约测试 | cargo test + 模拟实现 | trait 行为契约 | macOS |
| IPC 契约校验 | ts-rs verify:ipc | Rust↔TS 类型同步 | macOS |
| 前端组件测试 | vitest + testing-library | 门禁/规则编辑/调度配置/列表过滤 | macOS |
| OpenSpec | openspec validate --all --strict | 行为契约一致性 | macOS |
| 静态质量 | cargo fmt/clippy -D warnings | 代码规范 | macOS |
| Windows 手动验收 | 真实 Windows 设备 | 管控执行/截屏/关机/锁屏/外壳 | Windows |

## 质量门（CI 等价）

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
pnpm verify:ipc
openspec validate --all --strict --no-interactive
pnpm --filter desktop test
```

## Windows 手动验收清单（交付前必测）

> 前提：监护人授权设备，被监控者知情。以管理员运行以启用关机/BlockInput。

### 应用白名单
- [ ] 白名单模式：启动非白名单应用（如 notepad）→ 宽限期后被终止，事件留痕
- [ ] 白名单应用（chrome）正常运行不被终止
- [ ] 系统进程（explorer/csrss）不受影响，桌面不崩
- [ ] 黑名单模式：禁止列表内应用被终止

### 使用时间
- [ ] 设每日上限 1 分钟 → 达上限锁屏遮罩（或配置关机→自动关机）
- [ ] 禁止时段 → 锁屏遮罩；允许时段 → 放行
- [ ] 视力保护：用 N 分钟 → 休息遮罩倒计时 → 结束自动解锁
- [ ] 空闲（无键鼠）不计入使用时长
- [ ] 跨午夜时段判定正确

### 网址记录
- [ ] 访问网页 → 记录含 url/标题/时间/浏览器
- [ ] 关键词过滤生效；导出文件含记录
- [ ] 过期记录按保留天数清理

### 定时截屏
- [ ] 启用后按间隔（≥60s）生成 JPEG
- [ ] 截屏浏览器缩略图/单张查看
- [ ] 过期截屏文件+索引被删

### 门禁与外壳
- [ ] 错误密码不能进面板/查看器；正确密码放行
- [ ] 托盘单击调出面板；重复启动聚焦单实例
- [ ] 开机自启生效；隐藏运行 + Ctrl+Alt+B 调出
- [ ] 重启后规则与记录保留

### 产物
- [ ] exe 为 PE32+ x86-64；安装包体积 < 15MB
- [ ] 离线运行无外部网络依赖

## 交付物

- Windows exe（NSIS 安装包 + portable）
- 完整源码（Rust workspace + React + OpenSpec + docs）
- 测试报告（cargo test / vitest / openspec validate 输出）
- 本验收清单的实测勾选记录

## 测试机环境（已确认 2026-12-12）

| 项 | 值 |
|---|---|
| 主机 | DESKTOP-97TU1HR，`Administrator@192.168.1.8`（Tailscale 备用 100.104.139.100） |
| 系统 | Windows 10 专业版 22H2（10.0.19045），AMD64 |
| Shell | PowerShell 5.1（SSH DefaultShell）；命令用 PowerShell cmdlet，`ver` 等 cmd 内部命令不可用 |
| WebView2 | 已安装（Tauri 运行时就绪） |
| SSH | Mac 别名 `windows-test`（~/.ssh/id_ed25519，免密已验证）；服务端公钥在 `C:\ProgramData\ssh\administrators_authorized_keys` |
| Orca | 远程运行时 `windows-test`（ws://192.168.1.8:6768），可派任务给 Windows agent 做 GUI 验证 |
| 部署目录 | `C:\StudentGuard-test`（scp 往返已验证） |
| 编码 | SSH 输出设 `[Console]::OutputEncoding=[System.Text.Encoding]::UTF8` 避免 GBK 乱码 |
| 提示 | 服务端 OpenSSH 有 post-quantum 警告（版本提示，非阻塞），脚本中过滤 |

### 部署/验收流水线

```bash
# macOS 交叉编译 → 部署 → 无头验收
scp dist/StudentGuard-*.exe windows-test:C:/StudentGuard-test/
ssh windows-test '[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; Start-Process ... -Wait'
# app 提供 CLI 测试模式：触发管控并输出 JSON，脚本断言进程终止/时长/截屏/网址
```

## 验收实测结果（2026-12-12，Windows 测试机 DESKTOP-97TU1HR）

| 项 | 结果 |
|---|---|
| exe 产物 | PE32+ executable (GUI) x86-64，25.7MB（GNU+zigbuild，`--features custom-protocol`） |
| 部署 | scp 到 `C:\StudentGuard-test`，随附 `WebView2Loader.dll`（GNU 动态链接需随附） |
| 进程枚举 | ✅ 317 进程（sysinfo） |
| 截屏 | ✅ 交互式会话 520,070 字节 JPEG（xcap） |
| 网址采集 | ✅ 1017 条真实 Chrome/Edge 历史 |
| 活动窗口 | ✅ 可读（交互式会话） |
| AFK | ✅ 交互式=0（user-idle） |
| GUI 面板 | ✅ 渲染正常（深色六页面板，截图确认）；进程 Responding=True |
| 质量门 | ✅ cargo test 27 / clippy / 前端 vitest 2 / openspec strict |

**关键坑与修复**：
1. SSH 非交互会话访问不到屏幕/前台窗口 → 截屏/活动窗口须在**交互式桌面会话**测（计划任务 LogonType=Interactive）。
2. 裸 `cargo zigbuild --release` 漏 `custom-protocol` → 面板连 devUrl 报 ERR_CONNECTION_REFUSED；加 `--features custom-protocol` 内嵌前端修复。
3. PowerShell 5.1 读无 BOM 的 .ps1 中文乱码 → 脚本加 UTF-8 BOM。
4. cargo-xwin 新版 Win11SDK 头文件缺失 → 改用 GNU+cargo-zigbuild+llvm-rc。

**待 GUI 手动验收**（在测试机桌面操作，见上方清单）：白名单终止 notepad、时长上限锁屏、视力休息倒计时、截屏/网址页数据、密码门禁、热键/托盘。应用当前已在测试机桌面运行，可直接操作。