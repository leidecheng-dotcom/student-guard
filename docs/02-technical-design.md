# 02 — 技术设计

> 权威设计见 OpenSpec：`openspec/changes/add-student-guard-mvp/design.md`（D1–D9 决策）与 `specs/*/spec.md`（行为契约）。本文补充架构总览与模块边界。

## 架构总览

```
┌─────────────────────────── apps/desktop ───────────────────────────┐
│  React + TS + Vite (renderer)                                       │
│   管理面板：门禁 / 应用规则 / 时间 / 网址 / 截屏 / 设置               │
│        │ typed IPC (packages/ipc-contract, ts-rs 生成)               │
│  Tauri 2 (src-tauri)                                                │
│   commands ── 守护引擎 loop ── 锁屏/休息遮罩窗口                    │
│        │                                                            │
│   ┌────┴─────────────┐                                              │
│   │ crates/guard-core│  纯逻辑：调度/规则/时段/心跳合并/AFK + trait  │
│   │ crates/guard-store│ rusqlite：config/rule/usage/url/shot/event   │
│   └────┬─────────────┘                                              │
│   平台实现：Windows(sysinfo/xcap/windows crate) | macOS(模拟)        │
└────────────────────────────────────────────────────────────────────┘
   复用轮子：sysinfo · active-win-pos-rs · xcap · rusqlite · windows · tauri 插件
```

## 模块边界

| 模块 | 职责 | 平台相关性 |
|---|---|---|
| guard-core | Config/AppRule/Schedule 类型；Scheduler；白黑名单匹配+系统保护+宽限；心跳合并+AFK；平台 trait | 纯逻辑无关平台，可 macOS 单测 |
| guard-store | SQLite schema/迁移/CRUD/保留清理/密码哈希 | 无关平台 |
| src-tauri/platform | trait 的 Windows 真实实现 + macOS 模拟 | 平台相关 |
| src-tauri/engine | 守护 tick 循环，编排 core+store+platform | 编排无关，执行平台相关 |
| src-tauri/commands | Tauri IPC 命令 + ts-rs 类型 | 无关 |
| renderer | React 面板 + 遮罩 | 无关 |

## 关键数据流

- 管控 tick：engine 定时 → core 判定（调度/规则）→ platform 执行（kill/lock/shutdown）→ store 留痕。
- 使用时长：active-win 心跳 → core 合并+AFK 剔除 → store usage_event → 面板展示。
- 网址：复制浏览器 History → rusqlite 读 urls → 去重 → store url_log。
- 截屏：xcap 抓屏 → JPEG 落盘 → store screenshot 索引。

## 交叉编译

`cargo-xwin`（msvc）优先；fallback `cargo-zigbuild`（gnu）+ zig + llvm-rc + makensis。Tauri bundle：先 dir/portable 验证，再 NSIS。详见 design D8。

## 安全

`unsafe_code=forbid`；密码哈希；系统进程硬保护；敏感记录不进诊断日志；离线优先。