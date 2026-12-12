# Spec Delta

## Purpose

定义守护外壳契约：系统托盘后台运行、单实例、开机自启、隐藏运行与全局热键调出、本地持久化与 typed IPC 契约，保证管控持续生效且配置记录重启不丢。

## ADDED Requirements

### Requirement: 托盘后台守护
系统 SHALL 以系统托盘图标后台持续运行守护，单击托盘图标调出管理面板（经密码门禁）。

#### Scenario: 托盘调出面板
- **WHEN** 用户单击托盘图标
- **THEN** 系统 MUST 触发密码门禁并在校验通过后展示面板

### Requirement: 单实例
系统 SHALL 保证同一时刻仅一个守护实例运行，重复启动 MUST 聚焦已有实例而非新建。

#### Scenario: 重复启动聚焦
- **WHEN** 守护已运行时再次启动应用
- **THEN** 系统 MUST 聚焦已有实例且不新建守护

### Requirement: 开机自启
系统 SHALL 提供可配置的开机自启开关，启用后登录即自动运行守护。

#### Scenario: 启用自启
- **WHEN** 监护人启用开机自启
- **THEN** 系统 MUST 注册登录自启项

### Requirement: 隐藏运行与热键
系统 SHALL 支持隐藏托盘/提示/快捷方式的隐藏运行模式，并提供全局热键 Ctrl+Alt+B 调出管理面板。

#### Scenario: 热键调出
- **WHEN** 处于隐藏运行模式且按下 Ctrl+Alt+B
- **THEN** 系统 MUST 触发密码门禁并调出面板

### Requirement: 本地持久化
系统 SHALL 将配置与各类记录本地持久化，重启后规则与记录 MUST 保留，且离线运行不依赖外部网络资源。

#### Scenario: 重启保留
- **WHEN** 应用重启
- **THEN** 系统 MUST 恢复此前保存的规则与历史记录

### Requirement: typed IPC 契约
系统 SHALL 以 Rust 类型生成前端 TypeScript IPC 契约，前后端命令与类型 MUST 保持同步校验。

#### Scenario: 契约同步校验
- **WHEN** 运行 IPC 契约校验
- **THEN** 生成的 TypeScript 类型 MUST 与 Rust 声明一致，否则校验失败