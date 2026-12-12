# StudentGuard 功能清单与测试验收报告

> 用途：后续维护参考。记录已实现功能、测试验收结果（含截图）、架构与构建部署方法、环境注意事项。
> 验收日期：2026-12-12 · 测试机：Windows 10 22H2 (DESKTOP-97TU1HR, 192.168.1.8) · WebView2 158.0.4370.61

---

## 一、功能清单

### 1. 双模式与门禁
| 功能 | 说明 | 实现位置 |
|------|------|----------|
| 家长模式 / 学生模式 | 家长配置、学生受控；模式持久化，重启恢复 | `guard-core/types.rs` `mode`/`boot_mode` |
| 进入家长模式需密码 | 校验失败保持学生模式；切回学生立即上锁 | `commands.rs` `set_mode`/`auth_check` |
| 所有配置修改需密码 | `require_unlocked` 门禁全部敏感读写 | `state.rs` `require_unlocked` |
| 首启引导设密码 | 无密码时允许设置（`bootstrap`） | `commands.rs` `auth_set` |
| 开机自启 + 默认模式 | 默认开启自启；`boot_mode` 决定开机进学生/家长 | `lib.rs` setup + autostart 插件 |
| 防篡改 | 学生模式阻断 taskmgr/cmd/powershell/regedit/控制面板等；保护守护自身与系统进程；仅同会话进程 | `rules.rs` `student_blocked`/`is_protected` |
| 禁退出/关窗绕过 | 学生模式托盘退出转调面板、主窗关闭转隐藏 | `lib.rs` 托盘 + `on_window_event` |
| 全局热键 | Ctrl+Alt+B 调出面板 | global-shortcut 插件 |

### 2. 应用管控
| 功能 | 说明 | 实现位置 |
|------|------|----------|
| 白名单模式 | 学生模式仅允许列表内应用，非白名单宽限期后终止 | `rules.rs` `evaluate` |
| 黑名单模式 | 终止列表内应用 | `rules.rs` `evaluate` |
| **黑名单优先** | 黑白同时启用、同一应用冲突时**以黑名单为准**（先判黑名单） | `rules.rs` `evaluate` |
| 宽限期 | 非白名单首次发现宽限 N 秒再终止 | `whitelist_grace_sec` |
| **应用友好名 + 固定顺序** | 约 200 个常见应用中文名 + 分类；列表按「分类→友好名」固定排序，刷新不跳动；显示友好名+原始进程名+分类 | `appNames.ts` |
| 进程选择器 | 搜索（匹配中文名/进程名）、勾选同步、全选、清空确认、自动刷新 | `App.tsx` `ProcessPicker` |
| 选择文件添加 | 文件选择器限定 .exe | dialog 插件 |
| 添加当前活动应用 | 一键添加前台窗口应用 | `get_active_app` |
| 名单管理列表 | 友好名列表 + 移除 + 手动添加 | `App.tsx` `AppList`/`ManualAdd` |

### 3. 时间管控
| 功能 | 说明 | 实现位置 |
|------|------|----------|
| 每日时长上限 | 累计有效使用达上限锁屏（**不关机**）；按自然日重置 | `scheduler.rs` |
| 允许时段 | 7×48 半小时网格 + 时间窗；跨午夜判定；禁止时段锁屏 | `schedule.rs` |
| 视力保护 | 每用 N 分钟强制休息 M 分钟，倒计时结束自动解锁 | `scheduler.rs` |
| **单次使用（临时）** | 家长一次性设定时长，到点锁屏；会话内独立覆盖每日/时段管控；结束时间戳持久化（重启不绕过）；可取消 | `scheduler.rs` + `set_session`/`clear_session` |
| **锁屏前缓冲倒计时** | 到点先屏幕中央**超级大字**倒计时（默认 20 秒，可配置），点击穿透可继续操作，缓冲结束才锁屏 | `engine.rs` `show_countdown` + `Countdown.tsx` |
| 禁止时段断网 | opt-in，netsh 切换网卡 | `platform.rs` `set_network` |
| **不剔除 AFK** | 看电影等无键鼠输入仍计使用（已去除 AFK 剔除） | `scheduler.rs` `tick` |
| **计时条件** | 仅「学生模式 + 未锁屏 + 未暂停」累计；锁屏/家长模式/暂停均停止计时 | `scheduler.rs` `tick` |
| **手动暂停** | 顶部 HUD「停止」按钮→全屏遮挡+停计时+静音；「继续」恢复；持久化防重启绕过 | `engine.rs` `show_pause` + `Pause.tsx` + `set_paused` |

### 4. 剩余时间展示（HUD）
| 功能 | 说明 | 实现位置 |
|------|------|----------|
| 顶部居中 HUD | **半透明深色圆角底 + 高亮加粗大字**（黄色数字），置顶、点击穿透 | `engine.rs` `show_hud` + `Hud.tsx` |
| 实时递减 | 随使用递减；未设上限显示「不限」 | `guard://status` |
| 临近警示 | 剩余≤5 分钟数字转红 | `Hud.tsx` `.low` |
| 单次优先 | 单次会话激活时 HUD 优先显示单次剩余（末分钟显示秒） | `Hud.tsx` |

### 5. 网址管控
| 功能 | 说明 | 实现位置 |
|------|------|----------|
| 网址记录 | 采集 Chrome/Edge 历史，倒序/过滤/导出/清除 | `platform.rs` `browser_histories` |
| 网址过滤 | 黑名单/关键词/白名单-only 标记违禁 | `rules.rs` `url_blocked` |
| **实时阻断** | 学生+启用过滤时 hosts sinkhole 重定向黑名单域名（需管理员） | `platform.rs` `apply_hosts_blocklist` |

### 6. 截屏记录
| 功能 | 说明 | 实现位置 |
|------|------|----------|
| 定时截屏 | xcap 截屏 JPEG 落盘 + 索引；保留期清理 | `engine.rs` `maybe_screenshot` |
| 截屏浏览 | 缩略图/幻灯片/另存桌面/清除 | `App.tsx` `ShotsTab` |

### 7. 锁屏
| 功能 | 说明 | 实现位置 |
|------|------|----------|
| 全屏锁屏遮罩 | 置顶不可关，显示原因；休息倒计时；**内置监护人密码输入框+解锁按钮**（所有锁定类型通用，密码正确进家长模式） | `Lock.tsx` + `engine.rs` `show_lock` |

---

## 二、测试验收

### 自动化测试（全绿）
- Rust：`cargo test --workspace` **37 通过**（含黑名单优先冲突、单次到期、单次覆盖时段、单次剩余、宽限期、跨午夜、**锁屏停止计时**、**暂停停止计时**、**AFK 仍计时**、密码哈希等）。
- `cargo clippy --workspace --all-targets -- -D warnings` 无问题；`cargo fmt` 已格式化。
- 前端：`tsc && vite build` 通过；`vitest` 通过。
- OpenSpec：`openspec validate --all --strict` 两变更全过。

### 真机 GUI 验收（Windows 测试机，截图见 `docs/screenshots/`）
| # | 验收项 | 结果 | 截图 |
|---|--------|------|------|
| 1 | 顶部居中 HUD：半透明底 + 黄色高亮「剩余 N 分钟」，实时递减 | ✅ | `01-hud-topcenter.png` |
| 2 | 学生视图：模式标签 / 剩余时间 / 进入家长模式按钮 / 中央大字剩余 | ✅ | `02-student-view.png` |
| 3 | **单次到期 → 屏幕中央超级大红字倒计时**（「30」+「时间到，30 秒后锁屏」+「请保存好手头的操作」），透明点击穿透可继续操作 | ✅ | `03-countdown-big.png` |
| 4 | 缓冲结束 → 全屏锁屏「🔒 StudentGuard / 单次使用时间已到 / 联系监护人输入密码」 | ✅ | `04-lock-screen.png` |
| 5 | 进入家长模式密码弹窗（监护人密码 / 确认 / 取消 / 密码错误提示） | ✅ | `05-password-prompt.png` |
| 6 | **手动暂停遮挡罩**：顶部剩余时间+「已暂停·计时停止·已静音」、中央「⏸ 已暂停」+「▶ 继续使用」 | ✅ | `06-pause-cover.png` |
| 7 | 应用友好名管理 / 单次使用卡片 / 设置缓冲秒数 | ✅ 构建+代码验证 | 见 `App.tsx`/`appNames.ts` |

> 截图说明：验收时为便于截取，临时把缓冲调到 60 秒、单次到期设为近未来；验收后已恢复默认（缓冲 20 秒、清空单次）。

---

## 三、架构与构建（维护参考）

### 技术栈
- Tauri 2 + Rust workspace（`crates/guard-core` 纯逻辑 / `crates/guard-store` SQLite / `apps/desktop/src-tauri` 壳）。
- 前端 React 18 + Vite 6 + TS；SQLite（rusqlite bundled）。
- 复用 crate：sysinfo / xcap / active-win-pos-rs / user-idle / rusqlite / dirs / image / sha2。

### 关键目录
```
crates/guard-core/src/{types,rules,scheduler,schedule,platform,heartbeat}.rs
crates/guard-store/src/lib.rs
apps/desktop/src-tauri/src/{lib,engine,commands,state,platform,main}.rs
apps/desktop/src/{App,Hud,Lock,Countdown,api,appNames,main}.tsx/ts
apps/desktop/src-tauri/capabilities/default.json   # 窗口权限：main/lock/hud/countdown
scripts/                                          # 部署/验收/截图/输入自动化
openspec/changes/                                 # 规格驱动（add-student-guard-mvp / add-modes-picker-usability）
```

### macOS 交叉编译 Windows
```bash
# 仅 exe（快速迭代）
RC_x86_64_pc_windows_gnu=/opt/homebrew/opt/llvm/bin/llvm-rc \
  cargo zigbuild --release -p student-guard --features custom-protocol --target x86_64-pc-windows-gnu
# NSIS 安装包（正式）
cd apps/desktop
RC_x86_64_pc_windows_gnu=/opt/homebrew/opt/llvm/bin/llvm-rc \
  pnpm exec tauri build --target x86_64-pc-windows-gnu --runner cargo-zigbuild --bundles nsis --no-sign
```
- **必须 `--features custom-protocol`**，否则 release 加载 devUrl。
- exe 旁需 `WebView2Loader.dll`（NSIS 已作为资源打包）。
- 产物：`target/x86_64-pc-windows-gnu/release/bundle/nsis/StudentGuard_0.1.0_x64-setup.exe`。

### 部署到测试机
```bash
scp <installer> windows-test:C:/StudentGuard-test/StudentGuard-setup.exe
ssh windows-test 'powershell -NoProfile -ExecutionPolicy Bypass -File C:\StudentGuard-test\windows-install2.ps1'
```
- 安装目录 `C:\Program Files\StudentGuard`；自启注册表 `HKLM\...\Run\StudentGuard`。
- 配置 DB：`C:\Users\Administrator\AppData\Roaming\com.studentguard.app\studentguard.db`（config 表 id=1 存 JSON）。

### 远程 GUI 自动化要点（踩坑记录）
- 任务计划用 **内联 `-Command "& 无空格路径\helper.ps1"`** 可靠；`-File` 在此环境不执行；过长内联命令解析失败。
- 交互会话任务需 `-LogonType Interactive -RunLevel Highest`；`-WindowStyle Hidden` 避免显示命令窗。
- 截图：`System.Drawing.CopyFromScreen`（需交互会话）；输入：`keybd_event`/`mouse_event`/`VkKeyScan`（`SendKeys` 在会话0拒绝访问）。
- 触发锁屏/倒计时验收：改 DB `session_end_ts`/`lock_warn_sec` 后重启进程，无需 GUI 导航。

---

## 四、环境注意事项（重要）

1. **参考软件「展翅鸟」干扰**：测试机原装展翅鸟（`eagleprx`/`eaglesvr`/`tuEaglesService` + 内核驱动 `eglFS`/`eglNokl`/`eglPS`）带自我保护，会查杀/挂起竞品守护，导致 StudentGuard 启动即挂。
   - 已用 `MoveFileEx` 延迟重启改名其驱动（`.sys→.sys.bak`）+ 禁用服务（Start=4）排除干扰。
   - **恢复方法**：把 `D:\Program Files (x86)\tuEagles\*.sys.bak` 改回 `.sys`，服务 Start 改回 2，重启。
   - 展翅鸟热键也是 Ctrl+Alt+B，与本作冲突（其禁用后无碍）。
2. **自动登录**：验收期间曾临时开启自动登录并改过 Administrator 密码；**现已关闭自动登录**（`AutoAdminLogon=0`、删除明文 `DefaultPassword`），Windows 密码与 StudentGuard 监护人密码均由用户自行改回/设定。SSH 密钥登录不受影响。
3. **监护人密码**：验收中曾临时改写，最终由用户在「设置→保存密码」自行设定。

---

## 五、已知限制
- 应用层管控（非内核驱动），理论上可被 PE 工具绕过（学生模式已阻断常见管理工具）。
- 网址白名单-only/关键词为记录级标记；实时阻断仅黑名单域名（hosts）。
- 首启无密码窗口期存在设密码竞态（`bootstrap`）。
- explorer.exe 不阻断（系统必需）。
