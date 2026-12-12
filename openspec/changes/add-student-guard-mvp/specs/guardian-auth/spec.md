# Spec Delta

## Purpose

定义监护人认证契约：密码哈希存储、管理面板与记录查看器前的门禁校验，确保学生无法自行更改规则或查看/清除记录。

## ADDED Requirements

### Requirement: 密码哈希存储
系统 SHALL 以哈希形式存储监护人密码，MUST NOT 明文持久化密码。

#### Scenario: 设置密码
- **WHEN** 监护人设置或修改密码
- **THEN** 系统 MUST 仅持久化其哈希值

### Requirement: 面板门禁
系统 SHALL 在显示管理面板前校验监护人密码，校验失败 MUST NOT 展示面板。

#### Scenario: 错误密码拒绝
- **WHEN** 调出管理面板时输入错误密码
- **THEN** 系统 MUST 拒绝展示面板并提示重试

#### Scenario: 正确密码放行
- **WHEN** 调出管理面板时输入正确密码
- **THEN** 系统 MUST 展示管理面板

### Requirement: 每次打开面板重新验证
每次打开管理面板（托盘单击/热键/单实例唤起）SHALL 重置解锁会话并要求重新输入监护人密码；面板隐藏（关闭转隐藏）时 SHALL 锁定会话。即使当前处于家长模式，打开面板 MUST NOT 因先前已解锁而免密直接进入配置，防止他人趁已解锁面板随意修改。

#### Scenario: 家长模式重开仍需密码
- **WHEN** 已处于家长模式且面板曾解锁，隐藏后再次经托盘/热键打开
- **THEN** 系统 MUST 重新要求监护人密码，不得直接展示配置

#### Scenario: 隐藏即锁定
- **WHEN** 管理面板被关闭（转隐藏）
- **THEN** 系统 MUST 锁定解锁会话，下次打开须重新验证

### Requirement: 破坏性操作原生确认
清除/清空等破坏性操作 SHALL 使用原生确认对话框（dialog 插件）征得同意；MUST NOT 依赖 WebView 内被禁用的 `window.confirm`/`alert`（其在 WebView2 下不弹窗会导致未确认即执行）。未确认 MUST NOT 执行删除。

#### Scenario: 确认对话框弹窗
- **WHEN** 监护人点击清除/清空
- **THEN** 系统 MUST 弹出原生确认对话框，同意后才执行

#### Scenario: 取消不执行
- **WHEN** 监护人在确认对话框取消
- **THEN** 系统 MUST NOT 执行删除或清空

### Requirement: 查看器门禁
系统 SHALL 在打开网址记录与截屏浏览器前同样校验监护人密码。

#### Scenario: 查看记录需密码
- **WHEN** 尝试打开网址或截屏查看器
- **THEN** 系统 MUST 先要求密码校验通过