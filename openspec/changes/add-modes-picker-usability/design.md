# Design

## Context

MVP 已交付（Tauri2+Rust+React）。本变更在其上加双模式、进程选择器、学生 HUD 与易用性。Config 需向后兼容（旧配置无 mode）。

## Goals / Non-Goals

**Goals:** 家长/学生角色分离；学生剩余时间透明（右上角 HUD）；白名单勾选式配置；整体易用性。
**Non-Goals:** 多用户账户体系；驱动级输入阻断；改动既有终止/保护逻辑。

## Decisions

- **D1 mode 字段**：Config 增 `mode: String`（"student"|"parent"），serde default="student" 兼容旧配置。
- **D2 模式门禁**：进入 parent 由前端先 `auth_check` 再 `set_mode("parent")`；set_mode("student") 自由。后端 set_mode 仅写配置。
- **D3 引擎按模式 gating**：tick 开头读 mode；parent 时跳过 enforce/usage/screenshot/url（家长隐私+自由配置）；student 时全启用。
- **D4 剩余时间**：`get_status` 返回 {mode, used_minutes, remaining_minutes: Option<u32>}。remaining = enforce_daily_limit&&limit>0 ? max(0,limit−used) : None。引擎每 tick emit `guard://status` 供 HUD/面板刷新。
- **D5 HUD 窗口**：label "hud"，小尺寸(约 200x64)、无边框、置顶、skip_taskbar、不可关、透明背景圆角；定位屏幕右上角（primary monitor width−w−16, 16）。student 模式创建/显示，parent 关闭。前端 Hud.tsx 监听 status。
- **D6 进程选择器**：AppsTab 内嵌可搜索复选列表（list_processes），勾选同步 whitelist/denylist；全选/清空（清空需 confirm）；显示已选数；定时自动刷新进程。
- **D7 易用性**：头部常驻模式切换+剩余时间；学生视图大字号剩余+状态+「进入家长模式」；首启无密码时引导设置；托盘菜单加模式显示/切换；破坏性操作 confirm；文案中文化清晰。

## Risks / Trade-offs

- HUD 置顶可能被全屏应用遮挡 → 接受（非驱动级）。
- 家长模式暂停监控 → 家长时段不留痕，符合隐私预期。
- 进程名匹配大小写/扩展名差异 → 复用 guard-core matches_key 归一化。