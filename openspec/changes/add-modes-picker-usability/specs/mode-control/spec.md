# Spec Delta

## Purpose

定义家长/学生双模式契约：模式切换的门禁、按模式启停管控与监控、学生模式下剩余时间的常驻展示，使配置与受控两种角色清晰分离且学生状态透明。

## ADDED Requirements

### Requirement: 双模式定义
系统 SHALL 提供家长模式与学生模式。家长模式用于配置，学生模式用于受控使用。当前模式 SHALL 持久化并在重启后恢复，缺省为学生模式。

#### Scenario: 缺省学生模式
- **WHEN** 配置中无模式字段（旧配置）
- **THEN** 系统 MUST 以学生模式运行

#### Scenario: 模式重启保留
- **WHEN** 切换模式后重启应用
- **THEN** 系统 MUST 恢复此前模式

### Requirement: 进入家长模式需密码
系统 SHALL 在切换到家长模式前校验监护人密码；校验失败 MUST 保持学生模式。切换到学生模式无需密码。

#### Scenario: 正确密码进入家长模式
- **WHEN** 在学生模式触发进入家长模式且密码正确
- **THEN** 系统 MUST 切换到家长模式并展示配置面板

#### Scenario: 错误密码拒绝
- **WHEN** 进入家长模式时密码错误
- **THEN** 系统 MUST 保持学生模式

### Requirement: 按模式启停管控与监控
家长模式下系统 SHALL 暂停进程终止/锁屏/关机等强制动作与使用/截屏/网址监控；学生模式下 SHALL 启用配置的管控与监控。

#### Scenario: 家长模式不干预
- **WHEN** 处于家长模式
- **THEN** 系统 MUST NOT 终止进程或锁屏或记录学生使用/截屏/网址

#### Scenario: 学生模式生效
- **WHEN** 处于学生模式且配置启用某管控
- **THEN** 系统 MUST 执行该管控与监控

### Requirement: 学生剩余时间常驻展示
学生模式下系统 SHALL 在桌面**顶部居中**以半透明深色底、文字突出（高亮加粗）、置顶、点击穿透的小窗（HUD）显示剩余时间，醒目易读但不遮挡也不拦截该位置点击；面板头部 likewise 显示。剩余时间 SHALL 随使用实时递减；未设上限时显示「不限」；剩余≤5 分钟时 SHALL 以警示色突出。

#### Scenario: HUD 显示剩余
- **WHEN** 学生模式启用每日上限且已使用 M 分钟、上限 L 分钟
- **THEN** HUD MUST 显示剩余 L−M 分钟并随时间递减

#### Scenario: HUD 半透明且文字突出
- **WHEN** HUD 显示于桌面
- **THEN** 其背景 MUST 为部分不透明（非全透明），剩余数字 MUST 高亮加粗、清晰可读

#### Scenario: 临近超时警示
- **WHEN** 剩余时间≤5 分钟
- **THEN** HUD 数字 MUST 以警示色（红）显示

#### Scenario: 无上限显示不限
- **WHEN** 学生模式未启用每日上限
- **THEN** HUD MUST 显示「不限」而非数字

#### Scenario: HUD 不拦截点击
- **WHEN** 用户点击 HUD 覆盖区域的底层内容
- **THEN** 点击 MUST 穿透 HUD 作用于底层窗口（HUD 忽略光标事件）

#### Scenario: 家长模式隐藏 HUD
- **WHEN** 切换到家长模式
- **THEN** 系统 MUST 关闭学生 HUD 小窗

### Requirement: 学生模式防篡改
学生模式下系统 SHALL 强制终止能结束/绕过守护或卸载的管理工具（任务管理器、资源监视器、注册表、命令行、控制面板、设置等），不受白名单豁免；并保护守护自身与系统关键进程。管控 SHALL 仅作用于与守护同会话的进程。

#### Scenario: 阻断任务管理器
- **WHEN** 学生模式运行 taskmgr.exe
- **THEN** 系统 MUST 终止它并记录防篡改事件

#### Scenario: 不误杀远程管理
- **WHEN** 管理进程运行在与守护不同的会话（如 SSH/会话0）
- **THEN** 系统 MUST NOT 终止它

### Requirement: 学生模式禁止退出与关窗绕过
学生模式下系统 SHALL 禁止直接退出守护：托盘退出转调面板、主窗关闭转隐藏；仅家长模式可退出。

#### Scenario: 学生托盘退出不退出
- **WHEN** 学生模式点击托盘退出
- **THEN** 系统 MUST 转调管理面板而非退出守护

#### Scenario: 关主窗不退出
- **WHEN** 学生模式关闭主窗口
- **THEN** 系统 MUST 隐藏窗口且守护继续运行

### Requirement: 开机自启与默认模式
系统 SHALL 支持开机自启（默认开启），并提供开机默认模式（学生/家长）配置；启动时 SHALL 以 boot_mode 作为当前模式。

#### Scenario: 开机默认学生
- **WHEN** boot_mode=student 且开机自启启用
- **THEN** 开机后系统 MUST 以学生模式运行守护

#### Scenario: 开机默认家长
- **WHEN** boot_mode=parent
- **THEN** 开机后系统 MUST 以家长模式启动（配置仍需密码门禁）