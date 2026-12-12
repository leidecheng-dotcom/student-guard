# Proposal

## Why

MVP 的白名单靠手敲进程名，易错且不直观；且缺少「家长配置 / 学生受控」的角色区分，学生看不到自己还剩多少时间。本变更引入双模式、进程选择器与学生剩余时间 HUD，并整体提升易用性，使家长配置省心、学生状态透明。

## What Changes

- 新增**家长模式 / 学生模式**切换：家长模式=配置面板（密码门禁、暂停管控与监控）；学生模式=管控+监控生效。
- 学生模式**右上角常驻 HUD** 显示剩余时间（桌面置顶小窗），面板头部 likewise。
- 白名单/黑名单支持**从当前运行进程勾选**添加/移除（可搜索、全选/清空），保留手动输入。
- 易用性：模式与剩余时间常驻可见、进程列表自动刷新、破坏性操作确认、首启引导设密码、托盘显示模式与切换、更清晰的文案与状态。

## Capabilities

### New Capabilities
- `mode-control` — 家长/学生双模式、切换门禁、按模式启停管控与监控、学生剩余时间 HUD。

### Modified Capabilities
- `app-whitelist` — 新增「从运行进程选择」要求（ADDED，不改动既有终止/保护行为）。

## Impact

- guard-core：Config 增加 mode 字段；剩余时间计算。
- src-tauri：set_mode/get_status 命令、引擎按模式启停、HUD 窗口、托盘模式项。
- renderer：模式切换头部、学生视图、进程选择器、HUD 组件、易用性细节。
- 兼容：旧配置无 mode 字段时默认 student（serde default）。