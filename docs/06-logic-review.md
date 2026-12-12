# 06 — 使用逻辑梳理与漏洞审查

> 目的：整体梳理使用逻辑，堵逻辑漏洞；明确防篡改设计与残留边界。

## 1. 使用逻辑总览

```
开机/启动
  └─ 读配置 → mode = boot_mode（student 默认 / parent 可选）
  └─ 应用 autostart（默认开）+ 托盘可见性
  └─ 守护线程 tick(2s)
       ├─ emit status(mode/used/remaining) → HUD + 面板
       ├─ parent 模式：隐藏 HUD+锁屏、重置关机标记、暂停管控与监控 → return
       └─ student 模式：
            ├─ 显示 HUD（顶部居中/透明/点击穿透）
            ├─ 断网(opt-in)：禁止时段 disable / 允许时段 enable（仅翻转时）
            ├─ 进程管控（仅同会话）：
            │    ├─ 受保护系统进程/自身 → 跳过
            │    ├─ 防篡改名单(taskmgr/resmon/regedit/cmd/powershell/control/settings…) → 终止+留痕
            │    └─ 白名单模式：非白名单宽限期后终止；黑名单模式：命中终止
            ├─ 调度：时段锁屏 / 每日上限→锁屏(不关机) / 视力休息遮罩
            ├─ 使用时长累计（未启用时段=全天；启用=仅允许时段；AFK 剔除）
            ├─ 截屏(opt-in,≥60s) / 网址采集(opt-in, 违禁标记)
            └─ 保留期清理
  └─ 面板：student=学生视图(剩余+进入家长需密码)；parent=密码门禁+配置 tabs
  └─ 退出：仅 parent 模式托盘可退出；student 托盘退出→转面板；主窗关闭→隐藏
```

## 2. 发现的逻辑漏洞与修复

| # | 漏洞 | 修复 |
|---|---|---|
| 1 | 未启用时段管控时夜间 usage 不累计→每日上限失效 | 累计条件改为 `!enforce_schedule \|\| in_sched` |
| 2 | 超限每 tick 重复发 shutdown | 超期改为**只锁屏不关机**（移除 shutdown 选项）；另设 shutdown_sent 防重 |
| 3 | 切家长模式锁屏遮罩不收起 | parent 分支 hide_lock |
| 4 | 托盘「回到学生模式」不锁会话→学生借已解锁会话改配置 | set_mode(student) 与托盘 student 均 set_unlocked(false) |
| 5 | 学生可托盘退出/关窗绕过 | student 托盘退出→转面板；主窗 CloseRequested→prevent_close+hide |
| 6 | 阻断 cmd/powershell 误杀自身/SSH 管理进程 | 管控仅限**同会话**进程；断网改用 netsh（不 spawn powershell） |
| 7 | 锁屏遮罩可被虚拟桌面绕过 | set_visible_on_all_workspaces(true) |
| 8 | autostart/隐藏托盘只存配置未生效 | set_config 与启动时调用 autolaunch().enable/disable + tray.set_visible |
| 9 | 开机模式不可选 | 新增 boot_mode，启动时 mode=boot_mode |
| 10 | 管理工具可结束守护/卸载 | 学生模式防篡改名单强制终止（不受白名单豁免） |
| 11 | **托盘切换模式崩溃/无响应** | 根因：守护线程跨线程创建/销毁 WebView2 窗口（HUD/锁屏）。修复：窗口操作经 `run_on_main_thread` marshalling 到主线程 |

## 3. 防篡改设计（学生模式）

- **禁结束/绕过**：taskmgr、resmon、procexp、processhacker、regedit、msconfig、cmd、powershell、pwsh、mmc、wmic、taskkill、tskill 等一律终止。
- **禁卸载入口**：control、systemsettings、computerdefaults、applicationframehost 终止；运行中 exe/db 被 Windows 文件锁保护，删除失败。
- **禁关闭守护**：主窗关闭转隐藏；student 托盘退出转面板；仅 parent 可退出。
- **会话隔离**：只管控与守护同会话进程，不误杀系统/会话0/远程管理。
- **锁屏遮罩**：全屏置顶、不可关、全工作区可见。

## 4. 残留边界（诚实声明）

- **首启密码 bootstrap**：无密码时允许设置（首启由家长完成）；若学生抢先设密码会反锁家长——属部署时序风险，建议安装时立即设密码。
- **无驱动/服务**：具管理员权限者仍可用安全模式/PE/外部工具绕过；本产品为应用层管控，非内核级。
- **explorer 不阻断**：阻断资源管理器外壳会破坏桌面；改以阻断任务管理器/注册表/命令行等真实绕过向量 + 文件锁保护。
- **网址实时阻断**：当前为记录+违禁标记；实时拦截网页内容需代理/WFP，列 roadmap。
- **HUD 透明**：Windows WebView2 透明生效；个别全屏应用可能遮挡 HUD（非驱动级置顶）。

## 5. 验收要点

- 学生模式：开 taskmgr/cmd → 被终止+留痕；托盘退出→转面板；关主窗→隐藏不退出。
- 超期→锁屏遮罩（不关机）；休息倒计时结束自动解锁。
- 家长模式：配置自由、不干预、无 HUD/锁屏；回学生立即上锁。
- 开机自启 + boot_mode 生效；重启后 mode=boot_mode。