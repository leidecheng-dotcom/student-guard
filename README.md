# StudentGuard · 学生模式管控

> 版本 **v0.1.0** · Windows 桌面应用 · Tauri 2 + Rust + React/TS + SQLite
> 程序内顶栏显示 `版本号 · 构建时间（到分钟）`，便于识别构建与升级比对。

借鉴「展翅鸟家长控制」的**功能设计**与 ActivityWatch 的数据模型，**完全自建实现**的 Windows 学生模式管控应用。复用成熟 crate，exe 体积小、性能好；OpenSpec 驱动设计/开发/测试验收。

> ⚖️ **合规声明**：仅用于监护人/管理者**自有或获授权**的设备，且被监控者**知情**。不复制任何商业软件的受保护代码，不复刻专有 AI 识别能力。本项目为独立原创实现。

---

## 一、功能清单（v0.1.0）

### 1. 双模式与门禁
- **家长模式 / 学生模式**：家长配置、学生受控；模式持久化，重启恢复。
- **进入家长模式需密码**：校验失败保持学生模式；切回学生立即上锁。
- **所有配置修改需密码**（`require_unlocked` 门禁）；首启引导设密码。
- **每次打开面板重新验证**：托盘/热键/单实例唤起面板均重置解锁会话须重输密码；面板隐藏即锁定。即使家长模式，重开面板也不免密，防他人趁已解锁面板改配置。
- **开机自启 + 开机默认模式**（`boot_mode`：学生/家长）。
- **防篡改**：学生模式阻断任务管理器/命令行/注册表/控制面板等管理工具；保护守护自身与系统关键进程；仅管控同会话进程。
- **禁退出/关窗绕过**：学生模式托盘退出转调面板、主窗关闭转隐藏。
- **全局热键** `Ctrl+Alt+B` 调出面板。

### 2. 应用管控
- **白名单模式**：学生模式仅允许列表内应用，非白名单宽限期后终止。
- **黑名单模式**：终止列表内应用。
- **黑名单优先**：黑白同时启用、同一应用冲突时**以黑名单为准**。
- **应用友好名 + 固定顺序**：约 200 个常见应用中文名 + 分类；按「分类→友好名」固定排序，刷新不跳动；显示友好名 + 原始进程名 + 分类。
- **名单网格化**：白/黑名单列表统一置于页面底部，一行多个卡片，每卡带**序号** + 友好名 + 进程名 + 分类 + 移除；支持**分类筛选**与**搜索**，显示过滤数/总数。
- **进程选择器**：搜索（匹配中文名/进程名）、**分类筛选**、加高列表便于一次查看、勾选同步、全选、清空确认、自动刷新；文件选择器添加 .exe；一键添加当前活动应用。

### 3. 时间管控
- **每日时长上限**：累计有效使用达上限锁屏（**不关机**）；按自然日重置。
- **允许时段**：7×48 半小时网格 + 时间窗，跨午夜判定；禁止时段锁屏。顶部小时刻度（0–23）与格子精确对齐（每小时标签横跨两个半小时格），每格悬停显示具体时刻。
- **视力保护**：每用 N 分钟强制休息 M 分钟，倒计时结束自动解锁。
- **单次使用（临时）**：家长一次性设定时长，到点锁屏；会话内独立覆盖每日/时段管控；结束时间戳持久化（重启不绕过）；可取消。
- **锁屏前缓冲倒计时**：到点先屏幕中央**超级大字**倒计时（默认 20 秒，可配置），点击穿透可继续操作，缓冲结束才锁屏。
- **禁止时段断网**（opt-in）。
- **手动暂停**：顶部 HUD「⏸ 停止」→ 全屏遮挡 + 停计时 + 静音；「▶ 继续」恢复；持久化防重启绕过。
- **锁屏/暂停静音**：正式锁屏或暂停任一生效即静音系统声音（COM 绝对设置 `SetMute`，非静音键翻转），均解除才恢复；缓冲倒计时期间不静音。
- **计时规则**：仅「学生模式 + 未锁屏 + 未暂停」累计；锁屏/家长模式/暂停均停止计时。**不剔除 AFK**（看电影等无键鼠输入仍计使用）。

### 4. 剩余时间展示（HUD）
- 顶部居中**半透明深色圆角底 + 高亮加粗大字**（黄色数字），置顶。
- 实时递减；未设上限显示「不限」；剩余≤5 分钟转红警示。
- 单次会话激活时优先显示单次剩余（末分钟显示秒）。
- 含「⏸ 停止」按钮（可点击）。

### 5. 网址管控
- 采集 Chrome/Edge 历史，倒序/过滤/导出/清除，保留期清理。
- 黑名单/关键词/白名单-only 违禁标记。
- **实时阻断**：学生 + 启用过滤时 hosts sinkhole 重定向黑名单域名（需管理员）。

### 6. 截屏记录
- xcap 定时截屏（**≥10s** 可配）JPEG 落盘 + 索引；缩略图/单张/幻灯片回放/另存桌面/清除；保留期清理。
- 图片经授权 **asset 协议**加载（scope 限定截屏目录），预览/幻灯片正常显示。
- **清除须原生确认对话框**同意后才删除（修复 WebView2 下 `window.confirm` 失效导致未确认即删的问题）。

### 7. 锁屏
- 全屏置顶不可关遮罩，显示原因；休息倒计时。
- **内置监护人密码输入框 + 解锁按钮**（所有锁定类型通用）：密码正确进家长模式解锁，错误提示并保持锁定。

---

## 二、技术架构

```
crates/guard-core      纯逻辑核心（与平台无关，可单测）
  types.rs             配置/规则类型（serde）
  rules.rs             白/黑名单匹配、系统进程保护、防篡改、网址过滤、黑名单优先
  scheduler.rs         使用时长调度（每日累计/上限/休息/单次/暂停/计时条件）
  schedule.rs          时段判定（跨午夜/7×48 网格）
  heartbeat.rs         活动窗口心跳合并
  platform.rs          平台 trait（ProcessLister/Killer/ScreenCapturer/SystemActions）
crates/guard-store     rusqlite 持久化（config/规则/使用/网址/截屏/事件）+ 保留清理 + SHA-256 密码哈希
apps/desktop/src-tauri Tauri 壳
  lib.rs               构建/托盘/热键/模式落地/命令注册
  engine.rs            守护引擎 tick（进程管控/调度/截屏/网址/防篡改/HUD/锁屏/倒计时/暂停）
  commands.rs          IPC 命令（密码门禁）
  state.rs             共享状态
  platform.rs          Windows/macOS 平台执行层
  build.rs             嵌入构建时间 BUILD_TIMESTAMP
apps/desktop/src       React 管理面板
  App.tsx              面板（状态/应用/时间/网址/截屏/设置）+ 版本标签
  Hud.tsx              顶部剩余时间 HUD + 停止按钮
  Lock.tsx             锁屏遮罩 + 密码解锁
  Countdown.tsx        锁屏缓冲大字倒计时
  Pause.tsx            手动暂停遮挡罩
  appNames.ts          应用友好名 + 分类 + 固定排序
  api.ts               IPC 契约
openspec/              规格驱动（提案/能力 spec/design/tasks，strict 校验）
docs/                  调研/需求/设计/验收/操作/逻辑审查/验收报告（含截图）
scripts/               部署 + Windows 验收 + 截图/输入自动化
```

**复用 crate**：sysinfo（进程）· active-win-pos-rs（活动窗口）· xcap（截屏）· rusqlite（存储）· user-idle · dirs · image · sha2 · Tauri 插件（single-instance/autostart/global-shortcut/notification/dialog）。

---

## 三、构建

### 依赖工具链
- Rust stable（≥1.95，sysinfo 0.40 要求；见 `rust-toolchain.toml`）
- Node 22+ / pnpm
- 交叉编译：zig + llvm-rc（`brew install zig llvm`）

### 前端
```bash
pnpm install
pnpm --filter student-guard-ui build      # tsc + vite build → dist
```

### Windows exe（macOS 交叉编译）
```bash
RC_x86_64_pc_windows_gnu=$(brew --prefix llvm)/bin/llvm-rc \
  cargo zigbuild --release -p student-guard --features custom-protocol \
  --target x86_64-pc-windows-gnu
```
> ⚠️ **必须带 `--features custom-protocol`**，否则 release 会连 devUrl（localhost:5173）而非内嵌前端。
> 产物：`target/x86_64-pc-windows-gnu/release/student-guard.exe`，需随附 `WebView2Loader.dll`。

### NSIS 安装包
```bash
cd apps/desktop
RC_x86_64_pc_windows_gnu=$(brew --prefix llvm)/bin/llvm-rc \
  pnpm exec tauri build --target x86_64-pc-windows-gnu \
  --runner cargo-zigbuild --bundles nsis --no-sign
```
产物：`target/x86_64-pc-windows-gnu/release/bundle/nsis/StudentGuard_0.1.0_x64-setup.exe`（perMachine，内嵌 WebView2 引导）。

---

## 四、部署与验收（Windows 测试机）

```bash
bash scripts/deploy-windows.sh                 # scp exe + 验收脚本，跑平台自检
```
- 平台自检（进程/截屏/网址/活动窗口）需在**交互式桌面会话**运行（SSH 非交互会话访问不到屏幕/前台窗口）；用计划任务 `LogonType=Interactive -RunLevel Highest`。
- 远程 GUI 自动化要点见 `docs/07-acceptance-report.md` 第三节（内联 `-Command "& 无空格路径"` 可靠；`-File` 在此环境不执行）。
- 触发锁屏/倒计时验收：改 DB `session_end_ts`/`lock_warn_sec` 后重启进程，无需 GUI 导航。
- 配置 DB：`%APPDATA%/com.studentguard.app/studentguard.db`（config 表 id=1 存 JSON）。

---

## 五、质量门

```bash
cargo test --workspace                              # 37 单测
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
pnpm --filter student-guard-ui build                # tsc + vite
pnpm --filter student-guard-ui test                 # vitest
openspec validate --all --strict
```

---

## 六、版本与升级

- 版本号见 `apps/desktop/src-tauri/Cargo.toml` 与 `tauri.conf.json`（当前 **0.1.0**）。
- 构建时间（到分钟）由 `build.rs` 嵌入 `BUILD_TIMESTAMP`，程序顶栏显示 `v版本 · 构建时间`。
- 升级流程：改版本号 → 重编 NSIS → 测试机静默安装（`/S`）→ 顶栏核对构建时间。
- 变更日志见 [CHANGELOG.md](CHANGELOG.md)。

## 七、文档索引

| 文档 | 内容 |
|------|------|
| [docs/07-acceptance-report.md](docs/07-acceptance-report.md) | **功能清单 + 测试验收报告（含截图）+ 维护参考** |
| docs/00-research-findings.md | 参考软件调研 |
| docs/05-gap-analysis.md | 手册对照差距分析 |
| docs/06-logic-review.md | 使用逻辑审查与漏洞修复 |
| openspec/changes/ | 规格驱动变更（提案/spec/design/tasks） |

## 八、已知限制

- 应用层管控（非内核驱动），理论上可被 PE 工具绕过（学生模式已阻断常见管理工具）。
- 网址白名单-only/关键词为记录级标记；实时阻断仅黑名单域名（hosts）。
- 首启无密码窗口期存在设密码竞态（`bootstrap`）。
- explorer.exe 不阻断（系统必需）。

## 许可证

[MIT](LICENSE)